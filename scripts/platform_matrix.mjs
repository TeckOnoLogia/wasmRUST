#!/usr/bin/env node
// J4/E3/E5: Plattformmatrix — freestanding Objektdateien, statische Archive,
// optional Cross-Shared-Libraries (zig). Fehlt zig, wird der Link-/Shared-Schritt
// als 'skip' dokumentiert (Objekte/Archive bleiben der Beleg).
import { execFileSync } from 'node:child_process';
import { writeFileSync, readFileSync, existsSync, mkdirSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { writeZipStore } from './selfhost_zip.mjs';

const TMP = join(tmpdir(), 'wasmrustwasm_j4');
rmSync(TMP, { recursive: true, force: true });
mkdirSync(TMP, { recursive: true });

const project = join(TMP, 'proj');
mkdirSync(join(project, 'src'), { recursive: true });
writeFileSync(
    join(project, 'Cargo.toml'),
    '[package]\nname = "matrix"\nversion = "0.1.0"\nedition = "2021"\n',
);
writeFileSync(
    join(project, 'src', 'lib.rs'),
    '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 {\n    n * 2 + 1\n}\n',
);

const zip = join(TMP, 'matrix.zip');
writeFileSync(zip, writeZipStore([
    { name: 'Cargo.toml', data: Buffer.from(readFileSync(join(project, 'Cargo.toml'), 'utf8'), 'utf8') },
    { name: 'src/lib.rs', data: Buffer.from(readFileSync(join(project, 'src', 'lib.rs'), 'utf8'), 'utf8') },
]));

const targetDir = process.env.CARGO_TARGET_DIR ?? 'target';
const cli = join(targetDir, 'debug', 'wasmrustwasm');
if (!existsSync(cli)) {
    console.error('J4: ' + cli + ' missing (cargo build --workspace)');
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
const zigSystem = (() => {
    try {
        execFileSync('zig', ['version'], { encoding: 'utf8' });
        return true;
    } catch {
        return false;
    }
})();
let managedToolchains = null;
try {
    const text = execFileSync(cli, ['toolchain', 'list', '--json'], {
        encoding: 'utf8',
        stdio: ['ignore', 'pipe', 'pipe'],
    });
    managedToolchains = JSON.parse(text);
} catch {
    managedToolchains = null;
}
const zigManaged = (managedToolchains?.installed ?? []).some((t) => t.kind === 'zig');
const zig = zigSystem || zigManaged;
const publicManifest = managedToolchains?.manifest
    ? {
          schema: managedToolchains.manifest.schema,
          kind: managedToolchains.manifest.kind,
          version: managedToolchains.manifest.version,
          license: managedToolchains.manifest.license,
          homepage: managedToolchains.manifest.homepage,
          source: managedToolchains.manifest.source,
          hosts: managedToolchains.manifest.hosts,
          targets: managedToolchains.manifest.targets,
          hostEntries: managedToolchains.manifest.hostEntries,
      }
    : null;
const publicInstalled = (managedToolchains?.installed ?? []).map((t) => ({
    kind: t.kind,
    version: t.version,
    host: t.host,
    binary: t.binary,
    license: t.license,
    sha256: t.sha256,
}));
const publicProvider = (managedToolchains?.providers ?? []).map((p) => ({
    provider: p.provider,
    kind: p.kind,
    version: p.version,
    host: p.host,
    source: p.source,
    license: p.license,
    managed: p.managed,
    targets: p.targets,
}));
const toolchains = {
    host: `${process.platform}-${process.arch}`,
    clang: has('clang'),
    ar: has('ar'),
    llvmAr: has('llvm-ar'),
    zig,
    zigSystem,
    zigManaged,
    manifest: publicManifest,
    installed: publicInstalled,
    provider: publicProvider,
};

const targets = [
    { triple: 'x86_64-unknown-linux-gnu', format: 'elf', machine: 62 },
    { triple: 'aarch64-unknown-linux-gnu', format: 'elf', machine: 183 },
    { triple: 'x86_64-unknown-linux-musl', format: 'elf', machine: 62 },
    { triple: 'aarch64-unknown-linux-musl', format: 'elf', machine: 183 },
    { triple: 'x86_64-pc-windows-msvc', format: 'coff', machine: 0x8664 },
    { triple: 'aarch64-pc-windows-msvc', format: 'coff', machine: 0xaa64 },
    { triple: 'x86_64-pc-windows-gnu', format: 'coff', machine: 0x8664 },
    { triple: 'aarch64-apple-darwin', format: 'macho', cputype: 0x0100000c },
    { triple: 'x86_64-apple-darwin', format: 'macho', cputype: 0x01000007 },
];

function safeName(triple) {
    return triple.replace(/[^a-z0-9\-_.]/gi, '_');
}

function objectCheck(t, b) {
    if (t.format === 'elf') {
        const isElf = b.length >= 20 && b[0] === 0x7f && b[1] === 0x45 && b[2] === 0x4c && b[3] === 0x46;
        const machine = b.length >= 20 ? b.readUInt16LE(18) : -1;
        return { ok: isElf && machine === t.machine, magic: isElf ? 'ELF' : 'unknown', machine };
    }
    if (t.format === 'coff') {
        const machine = b.length >= 2 ? b.readUInt16LE(0) : -1;
        return { ok: machine === t.machine, magic: 'COFF', machine };
    }
    const magic = b.length >= 8 ? b.readUInt32LE(0) : 0;
    const cputype = b.length >= 8 ? b.readUInt32LE(4) : -1;
    return {
        ok: magic === 0xfeedfacf && cputype === t.cputype,
        magic: magic === 0xfeedfacf ? 'Mach-O' : 'unknown',
        machine: cputype,
    };
}

const rows = [];
for (const t of targets) {
    const safe = safeName(t.triple);
    const outDir = join(TMP, safe);
    const row = {
        target: t.triple,
        format: t.format,
        status: 'fail',
        object: '',
        bytes: 0,
        static: '',
        staticBytes: 0,
        staticOk: false,
        manifest: '',
        manifestOk: false,
    };
    const isMsvc = t.triple.includes('msvc');
    const args = [
        'build-native',
        zip,
        '-o',
        outDir,
        '--target',
        t.triple,
        '--toolchain',
        zig ? 'zig' : 'auto',
    ];
    if (zig) args.push('--shared');
    if (zig && !isMsvc) args.push('--binary', 'run', '--link');
    try {
        execFileSync(cli, args, { encoding: 'utf8', stdio: 'pipe' });
        const obj = join(outDir, 'matrix_' + safe + '.o');
        if (!existsSync(obj)) {
            row.error = 'object missing: ' + obj;
        } else {
            const b = readFileSync(obj);
            row.object = obj.replace(TMP + '/', '');
            row.bytes = b.length;
            const chk = objectCheck(t, b);
            row.magic = chk.magic;
            row.machine = chk.machine;
            row.status = chk.ok ? 'ok' : 'fail';
            if (!chk.ok) row.error = 'magic/machine mismatch';
        }
        const arExt = t.triple.includes('windows') ? 'lib' : 'a';
        const stat = join(outDir, 'matrix_' + safe + '.' + arExt);
        if (existsSync(stat)) {
            const sb = readFileSync(stat);
            row.static = stat.replace(TMP + '/', '');
            row.staticBytes = sb.length;
            row.staticOk = sb.length >= 8 && sb.subarray(0, 8).toString('latin1') === '!<arch>\n';
        } else {
            row.staticOk = false;
            if (!row.error) row.error = 'static archive missing';
        }
        if (!row.staticOk) row.status = 'fail';
        const mf = join(outDir, 'matrix.native.json');
        if (existsSync(mf)) {
            const m = JSON.parse(readFileSync(mf, 'utf8'));
            row.manifest = mf.replace(TMP + '/', '');
            const kinds = new Set((m.artifacts ?? []).map((a) => a.kind));
            row.manifestOk =
                m.kind === 'native-package' && m.target === t.triple && kinds.has('object') && kinds.has('static');
            if (!row.manifestOk && !row.error) row.error = 'manifest incomplete';
        } else {
            if (!row.error) row.error = 'manifest missing';
        }
        if (!row.manifestOk) row.status = 'fail';
        const shExt = t.triple.includes('windows') ? 'dll' : t.triple.includes('darwin') ? 'dylib' : 'so';
        const shared = join(outDir, 'matrix_' + safe + '.' + shExt);
        if (zig && !isMsvc) {
            row.shared = existsSync(shared) ? shared.replace(TMP + '/', '') : '';
            row.sharedOk = row.shared !== '' && readFileSync(shared).length > 0;
            if (!row.sharedOk) row.status = 'fail';
        } else {
            row.sharedOk = false;
            row.shared = isMsvc && zig ? 'skip (msvc/Windows-SDK)' : 'skip (zig missing)';
        }
        const binExt = t.triple.includes('windows') ? '.exe' : '';
        const binary = join(outDir, 'matrix' + binExt);
        if (zig && !isMsvc) {
            row.binary = existsSync(binary) ? binary.replace(TMP + '/', '') : '';
            row.binaryBytes = row.binary ? readFileSync(binary).length : 0;
            let linkMagic = false;
            if (row.binary) {
                const bb = readFileSync(binary);
                if (t.format === 'elf') linkMagic = bb.length >= 4 && bb[0] === 0x7f && bb[1] === 0x45 && bb[2] === 0x4c && bb[3] === 0x46;
                else if (t.format === 'coff') linkMagic = bb.length >= 2 && bb[0] === 0x4d && bb[1] === 0x5a;
                else linkMagic = bb.length >= 4 && bb.readUInt32LE(0) === 0xfeedfacf;
            }
            row.linkOk = row.binary !== '' && linkMagic;
            row.link = row.linkOk ? 'ok' : 'MISSING';
            if (!row.linkOk) row.status = 'fail';
        } else {
            row.linkOk = false;
            row.link = isMsvc && zig ? 'skip (msvc/Windows-SDK)' : 'skip (zig missing)';
        }
    } catch (e) {
        const msg = String(e.stderr ?? e.message ?? e).slice(0, 500);
        row.error = msg;
        if (msg.includes('unknown target') || msg.includes('unsupported') || msg.includes('unable to create target')) {
            row.status = 'skip';
        }
        row.manifestOk = false;
        row.linkOk = false;
        row.sharedOk = false;
        const msvcSkip = t.triple.includes('msvc') && zig;
        row.shared = msvcSkip ? 'skip (msvc/Windows-SDK)' : zig ? '' : 'skip (zig missing)';
        row.link = msvcSkip ? 'skip (msvc/Windows-SDK)' : zig ? '' : 'skip (zig missing)';
        if (msvcSkip) row.status = 'skip';
    }
    if (row.status === 'ok' && (row.sharedOk === false || row.linkOk === false)) {
        row.status = isMsvc && zig ? 'skip' : row.status;
    }
    rows.push(row);
}

const ok = rows.filter((r) => r.status === 'ok').length;
const fail = rows.filter((r) => r.status === 'fail').length;
const skip = rows.filter((r) => r.status === 'skip').length;
const sharedOk = rows.filter((r) => r.sharedOk === true).length;
const sharedSkip = rows.filter((r) => typeof r.shared === 'string' && r.shared.startsWith('skip')).length;
const linkOk = rows.filter((r) => r.linkOk === true).length;
const linkSkip = rows.filter((r) => typeof r.link === 'string' && r.link.startsWith('skip')).length;
const report = {
    schema: 1,
    kind: 'j4-platform-matrix',
    generated: new Date().toISOString(),
    cli,
    toolchains,
    zig,
    targets: rows,
    coverage: {
        linuxGlibc: ['x86_64-unknown-linux-gnu', 'aarch64-unknown-linux-gnu'],
        linuxMusl: ['x86_64-unknown-linux-musl', 'aarch64-unknown-linux-musl'],
        windows: ['x86_64-pc-windows-msvc', 'aarch64-pc-windows-msvc', 'x86_64-pc-windows-gnu'],
        macos: ['aarch64-apple-darwin', 'x86_64-apple-darwin'],
    },
    counts: {
        targets: rows.length,
        ok,
        fail,
        skip,
        sharedOk,
        sharedSkip,
        linkOk,
        linkSkip,
    },
    link_note: zig
        ? 'zig available; cross-shared/link built; MSVC without Windows SDK skip'
        : 'cross-shared/link skipped: zig not installed (objects/archives/manifests are the evidence)',
};
writeFileSync('compat/j4-platform.json', JSON.stringify(report, null, 2) + '\n');
for (const r of rows) {
    const bits = [
        'J4 ' + r.target + ': ' + r.status,
        r.magic ? r.magic + ', machine ' + r.machine + ', ' + r.bytes + ' B' : '',
        r.staticOk ? 'static ' + r.staticBytes + ' B' : 'static MISSING',
        r.manifestOk ? 'manifest ok' : 'manifest MISSING',
        r.sharedOk ? 'shared ok' : 'shared ' + (r.shared || 'MISSING'),
        r.link,
        r.error ? '-- ' + r.error : '',
    ].filter(Boolean);
    console.log(bits.join(' | '));
}
console.log(
    'J4: ' + ok + '/' + rows.length + ' ok, ' + fail + ' fail, ' + skip + ' skip, ' +
    sharedOk + ' shared, ' + sharedSkip + ' shared-skip',
);
process.exit(fail > 0 ? 1 : 0);
