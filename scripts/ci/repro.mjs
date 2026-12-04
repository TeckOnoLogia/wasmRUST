#!/usr/bin/env node
// REL-2: Reproduzierbarkeit des Release-Baums. Zwei vollständige Läufe
// (release.sh + SBOM + Signier-Dry-Run + RELEASE/Checksums) müssen
// byte-identisch sein. Schreibt compat/rel-repro.json.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import {
    ROOT,
    ensureSourceDateEpoch,
    exists,
    fileInfo,
    hasTool,
    parseArgs,
    portableReleaseSummary,
    readJson,
    relPosix,
    resolveCli,
    sha256File,
    toolchainInfo,
    walkFiles,
    writeJson,
} from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const outPath = String(opts.out ?? 'compat/rel-repro.json');
const version = String(opts.version ?? readFileSync('VERSION', 'utf8').trim());
const keep = opts.keep === true;
const epoch = ensureSourceDateEpoch();
const problems = [];
const skips = [];

const cli = resolveCli();
const relCli = relPosix(ROOT, cli);
const cliArg = relCli.startsWith('..') ? cli : relCli;
if (!exists(cli)) {
    console.error('REL-2 repro: cli fehlt: ' + cli + ' (cargo build --workspace)');
    process.exit(1);
}

function toolchainAddonStatus() {
    if (!exists('toolchains/zig.json')) return null;
    const manifest = readJson('toolchains/zig.json');
    const host =
        process.platform === 'darwin'
            ? `darwin-${process.arch === 'arm64' ? 'aarch64' : 'x86_64'}`
            : process.platform === 'win32'
              ? `windows-${process.arch === 'arm64' ? 'aarch64' : 'x86_64'}`
              : `linux-${process.arch === 'arm64' ? 'aarch64' : 'x86_64'}`;
    const entry = manifest.urls?.[host] ?? null;
    return {
        version: manifest.version,
        license: manifest.license,
        manifestSha256: sha256File('toolchains/zig.json'),
        host,
        hostArchive: entry
            ? { sha256: entry.sha256, bytes: entry.bytes, archive: entry.archive }
            : null,
        installed: hasTool('zig'),
        targets: manifest.targets?.length ?? 0,
        hosts: Object.keys(manifest.urls ?? {}).length,
    };
}

function platformSnapshot() {
    return {
        label: String(opts['platform-label'] ?? `${process.platform}-${process.arch}`),
        os: process.platform,
        arch: process.arch,
        node: process.version,
        toolchain: toolchainInfo(),
    };
}

function run(name, args) {
    process.stdout.write(`[repro] ${name}\n`);
    execFileSync('node', args, {
        cwd: ROOT,
        stdio: 'inherit',
        env: { ...process.env, SOURCE_DATE_EPOCH: String(epoch) },
    });
}

// Native-Repro einmal; beide Release-Läufe nutzen denselben Report.
const nativeRequired = opts['skip-native'] !== true;
let nativeOk = false;
if (nativeRequired) {
    try {
        run('native_repro', ['scripts/native_repro.mjs', '--cli', cliArg]);
        nativeOk = readJson('compat/n6-native-repro.json').ok === true;
    } catch (e) {
        problems.push('native_repro: ' + String(e.message ?? e).slice(0, 300));
    }
} else {
    skips.push('native_repro per --skip-native uebersprungen');
}

const root = mkdtempSync(join(tmpdir(), 'wasmrust-rel-repro-'));
const dirs = [join(root, 'a'), join(root, 'b')];
try {
    const extra = opts['with-compiler'] === true ? ['--with-compiler'] : [];
    for (const dir of dirs) {
        run('release', [
            'scripts/ci/release.mjs',
            '--out',
            dir,
            '--version',
            version,
            '--skip-native',
            '--skip-verify',
            ...extra,
        ]);
    }

    function tree(dir) {
        const files = walkFiles(dir).map((p) => fileInfo(dir, p));
        files.sort((a, b) => a.path.localeCompare(b.path));
        const h = createHash('sha256');
        for (const f of files) h.update(`${f.path}\u0000${f.sha256}\n`);
        return { files, treeHash: h.digest('hex') };
    }

    const a = tree(dirs[0]);
    const b = tree(dirs[1]);
    const byPath = new Map(b.files.map((f) => [f.path, f]));
    const artifacts = [];
    for (const fa of a.files) {
        const fb = byPath.get(fa.path);
        const equal = Boolean(fb) && fb.sha256 === fa.sha256 && fb.bytes === fa.bytes;
        if (!equal) problems.push('abweichung: ' + fa.path);
        artifacts.push({
            path: fa.path,
            bytes: fa.bytes,
            sha256: fa.sha256,
            equal,
        });
    }
    for (const fb of b.files) {
        if (!a.files.some((f) => f.path === fb.path)) {
            problems.push('nur in lauf b: ' + fb.path);
        }
    }
    if (a.treeHash !== b.treeHash) problems.push('tree-hash weicht ab');

    // Pipeline-Verifikation auf Lauf A (unabhängig von der Byte-Gleichheit)
    try {
        run('verify', [
            'scripts/ci/verify.mjs',
            '--release',
            dirs[0],
            '--platform',
            `repro-${process.platform}-${process.arch}`,
        ]);
    } catch (e) {
        problems.push('verify: ' + String(e.message ?? e).slice(0, 300));
    }

    let sourceDigest = '';
    try {
        sourceDigest = readJson(join(dirs[0], 'PROVENANCE.json')).sourceDigest;
    } catch {
        problems.push('PROVENANCE.json fehlt in lauf A');
    }

    const portable = portableReleaseSummary(dirs[0]);
    const toolchainAddon = toolchainAddonStatus();
    const platform = platformSnapshot();
    let crossPlatform = null;
    if (exists('compat/rel-repro-platform.json')) {
        const cross = readJson('compat/rel-repro-platform.json');
        crossPlatform = {
            report: 'compat/rel-repro-platform.json',
            ok: cross.ok === true,
            platforms: (cross.platforms ?? []).map((p) => p.label),
            portableHash: cross.portable?.a?.hash ?? '',
            problems: cross.problems ?? [],
        };
    }

    const ok = problems.length === 0 && a.treeHash === b.treeHash && (!nativeRequired || nativeOk);
    const report = {
        schema: 1,
        kind: 'rel-repro',
        mode: 'release-tree',
        runs: 2,
        version,
        platform,
        toolchainAddon,
        sourceDateEpoch: epoch,
        sourceDigest,
        ok,
        treeHash: a.treeHash,
        treeHashA: a.treeHash,
        treeHashB: b.treeHash,
        files: a.files.length,
        bytes: a.files.reduce((n, f) => n + f.bytes, 0),
        portable: {
            files: portable.files.length,
            bytes: portable.bytes,
            hash: portable.hash,
            coreHash: portable.coreHash,
            crossHash: portable.crossHash,
            coreFiles: portable.coreFiles,
            crossFiles: portable.crossFiles,
            exact: [
                'compiler.wasm',
                'Cross-native unter native/<triple>/**',
                'LICENSE/LICENSES.md/TOOLCHAIN-ADDON.json',
                'j1/j2/j5/corpus/i3/h5-Reports',
            ],
        },
        crossPlatform,
        artifacts,
        nativeReproOk: nativeOk,
        problems,
        skips,
        notes: [
            'vergleich: kompletter Release-Baum (release.sh + native-assets + SBOM + Signier-Dry-Run + RELEASE/CI-CHECKSUMS)',
            'SOURCE_DATE_EPOCH=' + epoch,
            'release.sh nutzt das Tagesdatum; beide Läufe müssen am selben Tag stattfinden',
            'portable-Hash ist plattformuebergreifend vergleichbar (ohne native/host/**)',
            'keine echten Signaturen, keine Netzwerkaufrufe',
        ],
        workDir: keep ? root : '(entfernt)',
    };
    writeJson(outPath, report);
    console.log(
        'REL-2 repro: ' + (ok ? 'identisch' : 'ABWEICHUNG') + ' — ' +
        a.files.length + ' dateien, tree ' + a.treeHash.slice(0, 16) + '… -> ' + outPath,
    );
    for (const p of problems) console.error('  ' + p);
    if (!ok) process.exitCode = 1;
} finally {
    if (!keep) rmSync(root, { recursive: true, force: true });
}
