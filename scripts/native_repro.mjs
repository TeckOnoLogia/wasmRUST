#!/usr/bin/env node
// N6: Reproduzierbarkeit der nativen Artefakte. Baut ein Beispielprojekt
// zweimal (Host + Cross) und vergleicht SHA-256/Bytes je Artefakt. Schreibt
// compat/n6-native-repro.json. Exit 1 bei Abweichung.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import {
    existsSync,
    mkdirSync,
    mkdtempSync,
    readFileSync,
    rmSync,
    writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { writeZipStore } from './selfhost_zip.mjs';

const args = process.argv.slice(2);
let cli = join(process.env.CARGO_TARGET_DIR ?? 'target', 'debug', 'wasmrustwasm');
let keep = false;
let outReport = 'compat/n6-native-repro.json';
for (let i = 0; i < args.length; i++) {
    if (args[i] === '--cli') cli = args[++i];
    else if (args[i] === '--keep') keep = true;
    else if (args[i] === '--out') outReport = args[++i];
    else {
        console.error('unknown option: ' + args[i]);
        process.exit(2);
    }
}
if (!existsSync(cli)) {
    console.error('N6: cli missing: ' + cli + ' (cargo build --workspace)');
    process.exit(1);
}

const has = (cmd) => {
    try {
        execFileSync('sh', ['-c', 'command -v ' + cmd], { stdio: 'ignore' });
        return true;
    } catch {
        return false;
    }
};
const zig = has('zig');
const clang = has('clang');

const root = mkdtempSync(join(tmpdir(), 'wasmrustwasm_n6-'));
const zip = join(root, 'demo.zip');
writeFileSync(
    zip,
    writeZipStore([
        {
            name: 'Cargo.toml',
            data: Buffer.from('[package]\nname = "demo"\nversion = "0.1.0"\nedition = "2021"\n'),
        },
        {
            name: 'src/lib.rs',
            data: Buffer.from('#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n'),
        },
    ]),
);

function sha256(buf) {
    return createHash('sha256').update(buf).digest('hex');
}

function build(outDir, target, withBinary) {
    const argv = ['build-native', zip, '-o', outDir];
    if (target !== '') argv.push('--target', target);
    if (withBinary) argv.push('--binary', 'run', '--run', '5');
    if (withBinary && process.platform === 'darwin') argv.push('--app');
    execFileSync(cli, argv, { encoding: 'utf8', stdio: 'pipe' });
}

function collect(outDir) {
    const manifestPath = join(outDir, 'demo.native.json');
    if (!existsSync(manifestPath)) throw new Error('manifest missing: ' + manifestPath);
    const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));
    const rows = [];
    for (const a of manifest.artifacts ?? []) {
        const p = join(outDir, a.path);
        if (!existsSync(p)) throw new Error('artifact missing: ' + a.path);
        const data = readFileSync(p);
        rows.push({
            kind: a.kind,
            path: a.path,
            bytes: data.length,
            sha256: sha256(data),
            declared: a.sha256,
            data,
        });
    }
    rows.sort((x, y) => x.path.localeCompare(y.path));
    return { manifest, rows };
}

const targets = [
    { name: 'host', triple: '', binary: true },
    { name: 'linux-x86_64-gnu', triple: 'x86_64-unknown-linux-gnu', binary: false },
    { name: 'linux-aarch64-musl', triple: 'aarch64-unknown-linux-musl', binary: false },
    { name: 'windows-aarch64', triple: 'aarch64-pc-windows-msvc', binary: false },
];
if (process.platform === 'darwin') {
    targets.push({ name: 'macos-x86_64', triple: 'x86_64-apple-darwin', binary: false });
}
const skipped = [];
if (!clang) {
    skipped.push('clang missing: native builds skipped');
}

const results = [];
const problems = [];
if (clang) {
    for (const t of targets) {
        const aDir = join(root, t.name + '-a');
        const bDir = join(root, t.name + '-b');
        let a;
        let b;
        try {
            build(aDir, t.triple, t.binary);
            build(bDir, t.triple, t.binary);
            a = collect(aDir);
            b = collect(bDir);
        } catch (e) {
            problems.push(t.name + ': build/collect: ' + String(e.message ?? e).slice(0, 300));
            results.push({ target: t.triple || 'host', ok: false, error: String(e.message ?? e).slice(0, 300) });
            continue;
        }
        const byPath = new Map(b.rows.map((r) => [r.path, r]));
        const artifacts = [];
        let mismatches = 0;
        for (const ra of a.rows) {
            const rb = byPath.get(ra.path);
            if (!rb) {
                mismatches += 1;
                artifacts.push({ path: ra.path, kind: ra.kind, equal: false, error: 'missing in run b' });
                continue;
            }
            const actual = sha256(rb.data);
            const bytesEqual = Buffer.compare(ra.data, rb.data) === 0;
            const equal = bytesEqual && ra.sha256 === actual && ra.declared === ra.sha256;
            if (!equal) mismatches += 1;
            artifacts.push({
                path: ra.path,
                kind: ra.kind,
                bytes: ra.bytes,
                sha256: ra.sha256,
                equal,
            });
        }
        const claimed = new Set(a.rows.map((r) => r.path));
        for (const rb of b.rows) {
            if (!claimed.has(rb.path)) {
                mismatches += 1;
                artifacts.push({ path: rb.path, kind: rb.kind, equal: false, error: 'only in run b' });
            }
        }
        const kinds = [...new Set(a.rows.map((r) => r.kind))].sort();
        let runValue = null;
        if (t.binary) {
            try {
                const exe = process.platform === 'darwin'
                    ? join(aDir, 'demo.app', 'Contents', 'MacOS', 'demo')
                    : join(aDir, 'demo');
                runValue = Number(
                    execFileSync(exe, ['5'], { encoding: 'utf8' }).trim(),
                );
                if (runValue !== 6) {
                    mismatches += 1;
                    problems.push(t.name + ': run(5)=' + runValue + ' instead of 6');
                }
            } catch (e) {
                mismatches += 1;
                problems.push(t.name + ': binary start: ' + String(e.message ?? e).slice(0, 200));
            }
        }
        const ok = mismatches === 0;
        if (!ok) problems.push(t.name + ': ' + mismatches + ' artifact mismatch(es)');
        results.push({
            target: t.triple || 'host',
            ok,
            artifacts: artifacts.length,
            kinds,
            mismatches,
            runValue,
            hashes: artifacts,
        });
    }
}

const ok = problems.length === 0 && results.length > 0 && results.every((r) => r.ok);
const report = {
    schema: 1,
    kind: 'n6-native-repro',
    runs: 2,
    cli,
    toolchain: {
        host: `${process.platform}-${process.arch}`,
        clang,
        zig,
        archive: has('ar') ? 'ar' : has('llvm-ar') ? 'llvm-ar' : '',
    },
    ok,
    targets: results,
    problems,
    skips: skipped,
    notes: [
        'comparison: SHA-256 + byte equality per manifest artifact',
        zig
            ? 'zig available: cross-shared/link separately in the platform matrix'
            : 'zig missing: cross-shared/link documented as skip (objects/archives/manifests checked)',
        'determinism: ZERO_AR_DATE=1, SOURCE_DATE_EPOCH=0 (default), COFF-TimeDateStamp=0, macOS install_name=@rpath',
    ],
    workDir: keep ? root : '(removed)',
};
mkdirSync('compat', { recursive: true });
writeFileSync(outReport, JSON.stringify(report, null, 2) + '\n');
console.log(
    'N6: ' + (ok ? 'reproducible' : 'MISMATCH') + ' — ' +
    results.filter((r) => r.ok).length + '/' + results.length + ' targets, ' +
    results.reduce((n, r) => n + (r.artifacts ?? 0), 0) + ' artifacts -> ' + outReport,
);
for (const p of problems) console.error('  ' + p);
if (!keep) rmSync(root, { recursive: true, force: true });
process.exit(ok ? 0 : 1);
