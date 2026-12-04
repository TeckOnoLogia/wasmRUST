#!/usr/bin/env node
// REL-10: plattformuebergreifender Reproduzierbarkeitsvergleich.
//   node scripts/ci/repro_platform.mjs --from release --label host --out compat/rel-platform-host.json
//   node scripts/ci/repro_platform.mjs --compare a.json b.json --out compat/rel-repro-platform.json
// Vergleicht Quell-Digest, compiler.wasm, Toolchain-Addon und portable
// Release-Dateien (Cross-Objekte, Lizenzen, Reports).
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import {
    ensureSourceDateEpoch,
    exists,
    isoFromEpoch,
    parseArgs,
    portableReleaseSummary,
    readJson,
    relPosix,
    sha256File,
    toolchainInfo,
    walkFiles,
    writeJson,
} from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const epoch = ensureSourceDateEpoch();
const outPath = String(opts.out ?? 'compat/rel-repro-platform.json');

function toolchainAddonSnapshot() {
    if (!exists('toolchains/zig.json')) return null;
    const manifest = readJson('toolchains/zig.json');
    const hostKey =
        process.platform === 'darwin'
            ? `darwin-${process.arch === 'arm64' ? 'aarch64' : 'x86_64'}`
            : process.platform === 'win32'
              ? `windows-${process.arch === 'arm64' ? 'aarch64' : 'x86_64'}`
              : `linux-${process.arch === 'arm64' ? 'aarch64' : 'x86_64'}`;
    const entry = manifest.urls?.[hostKey] ?? null;
    return {
        version: manifest.version,
        license: manifest.license,
        manifestSha256: sha256File('toolchains/zig.json'),
        host: hostKey,
        hostArchive: entry
            ? { sha256: entry.sha256, bytes: entry.bytes, archive: entry.archive }
            : null,
        installed: (() => {
            try {
                execFileSync('zig', ['version'], { stdio: 'ignore' });
                return true;
            } catch {
                return false;
            }
        })(),
        targets: manifest.targets?.length ?? 0,
    };
}

function snapshot(from, label) {
    const dir = from;
    if (!exists(dir)) {
        console.error('REL-10 repro-platform: release-verzeichnis fehlt: ' + dir);
        process.exit(1);
    }
    const provenance = exists(join(dir, 'PROVENANCE.json'))
        ? readJson(join(dir, 'PROVENANCE.json'))
        : null;
    const manifest = exists(join(dir, 'manifest.json')) ? readJson(join(dir, 'manifest.json')) : null;
    const releaseManifest = exists(join(dir, 'RELEASE.json'))
        ? readJson(join(dir, 'RELEASE.json'))
        : null;
    const portable = portableReleaseSummary(dir);
    const compilerWasm = exists(join(dir, 'compiler.wasm'))
        ? {
              path: 'compiler.wasm',
              bytes: readFileSync(join(dir, 'compiler.wasm')).length,
              sha256: sha256File(join(dir, 'compiler.wasm')),
          }
        : null;
    const files = walkFiles(dir).map((p) => relPosix(dir, p));
    return {
        schema: 1,
        kind: 'rel-platform-snapshot',
        label,
        generated: isoFromEpoch(epoch),
        sourceDateEpoch: epoch,
        version: manifest?.version ?? releaseManifest?.version ?? '',
        platform: {
            label,
            os: process.platform,
            arch: process.arch,
            ci: Boolean(process.env.CI || process.env.GITHUB_ACTIONS),
            node: process.version,
        },
        toolchain: toolchainInfo(),
        toolchainAddon: toolchainAddonSnapshot(),
        sourceDigest: provenance?.sourceDigest ?? '',
        compilerWasm,
        release: {
            files: files.length,
            bytes: files.reduce((n, rel) => n + readFileSync(join(dir, rel)).length, 0),
            primaryArtifacts: manifest?.artifacts?.length ?? 0,
            nativeTargets: releaseManifest?.nativeAssets?.entries ?? null,
        },
        portable,
        notes: [
            'portable = compiler.wasm + Cross-native + Lizenzen + Reports (ohne native/host/**, manifest/attestation/checksums)',
            'Host-/Tagesdatum-Dateien bleiben aussen vor',
        ],
    };
}

if (opts.from !== undefined) {
    const from = String(opts.from);
    const label = String(opts.label ?? `${process.platform}-${process.arch}`);
    const snap = snapshot(from, label);
    writeJson(outPath, snap);
    console.log(
        'REL-10 snapshot [' + label + ']: ' + snap.portable.files.length +
        ' portable dateien, hash ' + snap.portable.hash.slice(0, 16) + '… -> ' + outPath,
    );
    process.exit(0);
}

const aPath = String(opts.compare ?? '');
const bPath = String(opts.a ?? '');
const cPath = String(opts.b ?? '');
let left = '';
let right = '';
if (aPath !== '') {
    const parts = aPath.split(',');
    if (parts.length !== 2) {
        console.error('REL-10 compare: --compare <a.json>,<b.json> erwartet');
        process.exit(2);
    }
    left = parts[0];
    right = parts[1];
} else if (bPath !== '' && cPath !== '') {
    left = bPath;
    right = cPath;
}
if (left === '' || right === '') {
    console.error(
        'gebrauch: node scripts/ci/repro_platform.mjs --from <release> --label <host> [--out ...]\n' +
        '         node scripts/ci/repro_platform.mjs --compare <a.json>,<b.json> [--out ...]',
    );
    process.exit(2);
}

const a = readJson(left);
const b = readJson(right);
const differences = [];
const onlyA = [];
const onlyB = [];
const byB = new Map((b.portable?.files ?? []).map((f) => [f.path, f]));
const byA = new Map((a.portable?.files ?? []).map((f) => [f.path, f]));
let compared = 0;
for (const fa of a.portable?.files ?? []) {
    const fb = byB.get(fa.path);
    if (!fb) {
        onlyA.push(fa.path);
        continue;
    }
    compared += 1;
    if (fa.sha256 !== fb.sha256 || fa.bytes !== fb.bytes) {
        differences.push({ path: fa.path, a: fa.sha256, b: fb.sha256 });
    }
}
for (const fb of b.portable?.files ?? []) {
    if (!byA.has(fb.path)) onlyB.push(fb.path);
}
const isCross = (p) => String(p).startsWith('native/');
const coreDifferences = differences.filter((d) => !isCross(d.path));
const crossDifferences = differences.filter((d) => isCross(d.path));
const coreOnlyA = onlyA.filter((p) => !isCross(p));
const coreOnlyB = onlyB.filter((p) => !isCross(p));
const crossOnlyA = onlyA.filter((p) => isCross(p));
const crossOnlyB = onlyB.filter((p) => isCross(p));
const coreHashA =
    a.portable?.coreHash ??
    (a.portable?.hash !== undefined ? '(alt: kein coreHash)' : '');
const coreHashB =
    b.portable?.coreHash ??
    (b.portable?.hash !== undefined ? '(alt: kein coreHash)' : '');

const checks = {
    version: a.version === b.version && a.version !== '',
    sourceDigest: a.sourceDigest === b.sourceDigest && a.sourceDigest !== '',
    compilerWasm:
        JSON.stringify(a.compilerWasm) === JSON.stringify(b.compilerWasm) &&
        Boolean(a.compilerWasm),
    toolchainAddon:
        a.toolchainAddon?.manifestSha256 === b.toolchainAddon?.manifestSha256 &&
        a.toolchainAddon?.manifestSha256 !== undefined &&
        a.toolchainAddon?.version === b.toolchainAddon?.version,
    coreHash: coreHashA === coreHashB && coreHashA !== '' && !coreHashA.startsWith('('),
    coreFiles:
        coreDifferences.length === 0 &&
        coreOnlyA.length === 0 &&
        coreOnlyB.length === 0,
    crossNative: a.portable?.crossHash === b.portable?.crossHash && crossDiffFree(crossDifferences, crossOnlyA, crossOnlyB),
};
function crossDiffFree(diff, onlyLeft, onlyRight) {
    return diff.length === 0 && onlyLeft.length === 0 && onlyRight.length === 0;
}
const warnings = [];
const problems = [];
for (const [name, ok] of Object.entries(checks)) {
    if (!ok && name !== 'crossNative') problems.push('check: ' + name);
}
if (coreDifferences.length > 0) {
    problems.push(coreDifferences.length + ' core-datei-abweichungen');
}
if (coreOnlyA.length > 0) {
    problems.push(coreOnlyA.length + ' core nur in A: ' + coreOnlyA.slice(0, 5).join(', '));
}
if (coreOnlyB.length > 0) {
    problems.push(coreOnlyB.length + ' core nur in B: ' + coreOnlyB.slice(0, 5).join(', '));
}
if (!checks.crossNative) {
    warnings.push(
        'Cross-Native weicht ab (Host-Clang/Toolchain): ' +
        (crossDifferences.length + crossOnlyA.length + crossOnlyB.length) +
        ' Dateien; Core bleibt verbindlich',
    );
}

const report = {
    schema: 1,
    kind: 'rel-repro-platform',
    mode: 'portable-release',
    runs: 2,
    generated: isoFromEpoch(epoch),
    sourceDateEpoch: epoch,
    version: a.version,
    platforms: [
        { label: a.label, os: a.platform?.os, arch: a.platform?.arch, toolchain: a.toolchain },
        { label: b.label, os: b.platform?.os, arch: b.platform?.arch, toolchain: b.toolchain },
    ],
    sourceDigest: { a: a.sourceDigest, b: b.sourceDigest, equal: checks.sourceDigest },
    compilerWasm: {
        a: a.compilerWasm,
        b: b.compilerWasm,
        equal: checks.compilerWasm,
    },
    toolchainAddon: {
        a: a.toolchainAddon,
        b: b.toolchainAddon,
        equal: checks.toolchainAddon,
    },
    portable: {
        a: {
            files: a.portable?.files?.length ?? 0,
            bytes: a.portable?.bytes ?? 0,
            hash: a.portable?.hash ?? '',
            coreHash: a.portable?.coreHash ?? '',
            crossHash: a.portable?.crossHash ?? '',
            coreFiles: a.portable?.coreFiles ?? 0,
            crossFiles: a.portable?.crossFiles ?? 0,
        },
        b: {
            files: b.portable?.files?.length ?? 0,
            bytes: b.portable?.bytes ?? 0,
            hash: b.portable?.hash ?? '',
            coreHash: b.portable?.coreHash ?? '',
            crossHash: b.portable?.crossHash ?? '',
            coreFiles: b.portable?.coreFiles ?? 0,
            crossFiles: b.portable?.crossFiles ?? 0,
        },
        compared,
        onlyA,
        onlyB,
        differences,
        coreDifferences,
        crossDifferences,
        coreOnlyA,
        coreOnlyB,
        crossOnlyA,
        crossOnlyB,
    },
    checks,
    problems,
    warnings,
    ok: problems.length === 0,
    notes: [
        'Core (compiler.wasm, Lizenzen, Addon-Manifest, Reports) muss identisch sein',
        'Cross-Native (native/<triple>/**) kann bei unterschiedlichem Host-Clang abweichen und wird als Warnung gefuehrt',
        'platforms unterschiedlich ist erwartet; native/host/** und Tagesdatum-Dateien sind ausgenommen',
        'Toolchain-Addon: Manifest-SHA256 und Version muessen identisch sein',
    ],
};

writeJson(outPath, report);
console.log(
    'REL-10 repro-platform: ' + (report.ok ? 'identisch' : 'ABWEICHUNG') +
    ' — ' + compared + ' portable dateien, ' +
    (a.label ?? '?') + ' vs ' + (b.label ?? '?') +
    ' -> ' + outPath,
);
for (const p of problems) console.error('  ' + p);
process.exit(report.ok ? 0 : 1);
