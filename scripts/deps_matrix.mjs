#!/usr/bin/env node
// F2/F7: Feature-Dependencies (`dep:`), target-spezifische Dependencies und
// Vendor-Fallback — End-to-End ueber die CLI, Ergebnis compat/f2-f7.json
import { execFileSync } from 'node:child_process';
import { writeFileSync, readFileSync, mkdirSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { writeZipStore } from './selfhost_zip.mjs';
import { createHash } from 'node:crypto';

const TMP = join(tmpdir(), 'wasmrustwasm_f2f7');
rmSync(TMP, { recursive: true, force: true });
mkdirSync(join(TMP, 'proj'), { recursive: true });

const files = {
    'Cargo.toml': `[package]
name = "deps"
version = "0.1.0"
edition = "2021"

[features]
default = []
bonus = ["dep:liba"]

[dependencies]
liba = { path = "liba", optional = true }
libv = "0.2"

[target.'cfg(target_arch = "wasm32")'.dependencies]
libw = { path = "libw" }

[target.'cfg(unix)'.dependencies]
libu = { path = "libu" }
`,
    'src/lib.rs': `#[cfg(feature = "bonus")]
fn extra() -> i32 {
    liba::liba_value() + libw::wasm_value()
}

#[cfg(not(feature = "bonus"))]
fn extra() -> i32 {
    libw::wasm_value()
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    n + extra() + libv::libv_value()
}
`,
    'liba/Cargo.toml': '[package]\nname = "liba"\nversion = "0.1.0"\nedition = "2021"\n',
    'liba/src/lib.rs': 'pub fn liba_value() -> i32 {\n    7\n}\n',
    'libw/Cargo.toml': '[package]\nname = "libw"\nversion = "0.1.0"\nedition = "2021"\n',
    'libw/src/lib.rs': 'pub fn wasm_value() -> i32 {\n    3\n}\n',
    'libu/Cargo.toml': '[package]\nname = "libu"\nversion = "0.1.0"\nedition = "2021"\n',
    'libu/src/lib.rs': 'pub fn unix_value() -> i32 {\n    99\n}\n',
    'vendor/libv/Cargo.toml': '[package]\nname = "libv"\nversion = "0.2.0"\nedition = "2021"\n',
    'vendor/libv/src/lib.rs': 'pub fn libv_value() -> i32 {\n    11\n}\n',
};

const sha256 = (s) => createHash('sha256').update(s).digest('hex');
files['vendor/libv/.cargo-checksum.json'] = JSON.stringify({
    files: {
        'Cargo.toml': sha256(files['vendor/libv/Cargo.toml']),
        'src/lib.rs': sha256(files['vendor/libv/src/lib.rs']),
    },
    package: '0'.repeat(64),
});

const zip = join(TMP, 'deps.zip');
writeFileSync(
    zip,
    writeZipStore(
        Object.entries(files).map(([name, text]) => ({ name, data: Buffer.from(text, 'utf8') })),
    ),
);

function build(tag, extraArgs) {
    const outDir = join(TMP, 'out_' + tag);
    mkdirSync(outDir, { recursive: true });
    const outZip = join(outDir, 'deps.zip');
    execFileSync('target/debug/wasmrustwasm', ['build', zip, '-o', outZip, ...extraArgs], {
        stdio: 'pipe',
    });
    const dir = join(TMP, 'x_' + tag);
    mkdirSync(dir, { recursive: true });
    execFileSync('python3', ['-c', `import zipfile;zipfile.ZipFile('${outZip}').extractall('${dir}')`]);
    const wasm = readFileSync(join(dir, 'deps.wasm'));
    return { wasm, dir };
}

async function runValue(wasm, n) {
    const { instance } = await WebAssembly.instantiate(wasm, {});
    return instance.exports.run(n);
}

const unixFiles = {
    ...files,
    'src/lib.rs': files['src/lib.rs'] +
        '\n#[no_mangle]\npub extern "C" fn run_unix(n: i32) -> i32 {\n    n + libu::unix_value()\n}\n',
};
const zipUnix = join(TMP, 'deps_unix.zip');
writeFileSync(
    zipUnix,
    writeZipStore(
        Object.entries(unixFiles).map(([name, text]) => ({ name, data: Buffer.from(text, 'utf8') })),
    ),
);
let unixErr = '';
try {
    execFileSync('target/debug/wasmrustwasm', ['build', zipUnix, '-o', join(TMP, 'unix.zip')], {
        stdio: 'pipe',
    });
} catch (e) {
    unixErr = String(e.stderr ?? '');
}

const badFiles = {
    ...files,
    'vendor/libv/.cargo-checksum.json': JSON.stringify({
        files: {
            'Cargo.toml': sha256(files['vendor/libv/Cargo.toml']),
            'src/lib.rs': '0'.repeat(64),
        },
        package: '0'.repeat(64),
    }),
};
const badZip = join(TMP, 'deps_bad.zip');
writeFileSync(
    badZip,
    writeZipStore(
        Object.entries(badFiles).map(([name, text]) => ({ name, data: Buffer.from(text, 'utf8') })),
    ),
);
let checksumErr = '';
try {
    execFileSync('target/debug/wasmrustwasm', ['build', badZip, '-o', join(TMP, 'bad_out.zip')], {
        stdio: 'pipe',
    });
} catch (e) {
    checksumErr = String(e.stderr ?? '');
}

const off = build('off', []);
const on = build('on', ['--features', 'bonus']);
const valueOff = await runValue(off.wasm, 10);
const valueOn = await runValue(on.wasm, 10);

const checks = {
    default_ohne_feature: valueOff === 24,
    mit_feature_dep: valueOn === 31,
    target_wasm32_dep_aktiv: valueOff === 24,
    unix_dep_inaktiv: unixErr.includes('unix_value'),
    vendor_fallback: valueOff === 24,
    checksum_ok: valueOff === 24,
    checksum_mismatch_rejected: checksumErr.includes('vendor-checksum'),
};
const report = {
    schema: 1,
    kind: 'f2-f7-deps',
    generated: new Date().toISOString(),
    project: files,
    checks,
    values: {
        ohne_features: valueOff,
        mit_bonus: valueOn,
        unix_dep_fehlermeldung: unixErr.trim().slice(0, 200),
        checksum_fehlermeldung: checksumErr.trim().slice(0, 200),
    },
    expected: { ohne_features: 24, mit_bonus: 31 },
    ok: Object.values(checks).every(Boolean),
};
writeFileSync('compat/f2-f7.json', JSON.stringify(report, null, 2) + '\n');
console.log(
    'F2/F7: without features=' + valueOff + ', with bonus=' + valueOn +
    ' (expected 24/31), target/vendor/dep: ' +
    (report.ok ? 'ok' : 'FAIL') + ' -> compat/f2-f7.json',
);
process.exit(report.ok ? 0 : 1);
