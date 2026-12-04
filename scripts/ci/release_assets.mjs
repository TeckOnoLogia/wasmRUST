#!/usr/bin/env node
// REL-12: Release-Assets inkl. Toolchain-Addon und Cross-Artefakten.
// Schreibt release/TOOLCHAIN-ADDON.json + release/ASSETS.json und
// compat/rel-assets.json. Keine Binaerdateien, keine Secrets.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import {
    ensureSourceDateEpoch,
    exists,
    parseArgs,
    readJson,
    relPosix,
    sha256File,
    walkFiles,
    writeJson,
} from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const releaseDir = String(opts.release ?? 'release');
const reportPath = String(opts.out ?? 'compat/rel-assets.json');
const writeRelease = opts.write === true;
const allowMissingNative = opts['allow-missing-native'] === true;
const epoch = ensureSourceDateEpoch();
const version = String(opts.version ?? readFileSync('VERSION', 'utf8').trim());

function displayDir(p) {
    const t = tmpdir().replace(/\/+$/, '');
    if (p === t || p.startsWith(t + '/')) {
        return '<tmp>/' + p.split('/').filter(Boolean).pop();
    }
    return p;
}

const problems = [];
const skips = [];

function safePath(value) {
    if (typeof value !== 'string' || value === '') return false;
    if (value.startsWith('/') || value.startsWith('\\')) return false;
    if (value.includes('..') || value.includes('\\')) return false;
    return true;
}

export function validateToolchainManifest(manifest, source) {
    const checks = {};
    const localProblems = [];
    const fail = (name, message) => {
        checks[name] = false;
        localProblems.push(source + ': ' + message);
    };
    if (!manifest || typeof manifest !== 'object') {
        fail('schema', 'manifest fehlt/kein objekt');
        return { ok: false, checks, problems: localProblems, hosts: [], targets: [] };
    }
    checks.schema = manifest.schema === 1;
    if (!checks.schema) fail('schema', 'schema != 1');
    checks.kind = manifest.kind === 'zig';
    if (!checks.kind) fail('kind', 'kind != zig');
    checks.version = typeof manifest.version === 'string' && manifest.version !== '';
    if (!checks.version) fail('version', 'version fehlt');
    checks.license = typeof manifest.license === 'string' && manifest.license !== '';
    if (!checks.license) fail('license', 'license fehlt');
    const urls = manifest.urls && typeof manifest.urls === 'object' ? manifest.urls : {};
    const hosts = Object.keys(urls).sort();
    checks.hosts = hosts.length > 0;
    if (!checks.hosts) fail('hosts', 'keine host-eintraege');
    let bad = 0;
    for (const host of hosts) {
        const e = urls[host] ?? {};
        const before = localProblems.length;
        if (!/^https:\/\/|^file:\/\//.test(String(e.url ?? ''))) {
            fail('url:' + host, 'url muss https:// oder file:// sein');
        }
        if (!/^[0-9a-f]{64}$/i.test(String(e.sha256 ?? ''))) {
            fail('sha256:' + host, 'sha256 ungueltig');
        }
        if (!Number.isInteger(e.bytes) || e.bytes <= 0 || e.bytes > 512 * 1024 * 1024) {
            fail('bytes:' + host, 'bytes ungueltig/zu gross');
        }
        if (!['zip', 'tar.xz'].includes(String(e.archive ?? ''))) {
            fail('archive:' + host, 'archive nur zip/tar.xz');
        }
        if (!safePath(String(e.root ?? ''))) fail('root:' + host, 'root nicht sicher');
        if (!safePath(String(e.binary ?? ''))) fail('binary:' + host, 'binary nicht sicher');
        if (localProblems.length > before) bad += 1;
    }
    checks.entries = bad === 0;
    const targets = Array.isArray(manifest.targets) ? manifest.targets : [];
    checks.targets = targets.length > 0;
    if (!checks.targets) fail('targets', 'targets fehlt/leer');
    const ok = localProblems.length === 0;
    return { ok, checks, problems: localProblems, hosts, targets };
}

function formatForTarget(entry) {
    const t = String(entry.target ?? '');
    if (t === 'host') return 'host';
    if (t.includes('linux')) return 'elf';
    if (t.includes('windows')) return 'coff';
    if (t.includes('apple')) return 'macho';
    return 'unknown';
}

const manifestPath = 'toolchains/zig.json';
let toolchain = null;
if (!exists(manifestPath)) {
    skips.push('toolchains/zig.json fehlt (Toolchain-Addon nicht geprueft)');
} else {
    const manifest = readJson(manifestPath);
    const validation = validateToolchainManifest(manifest, manifestPath);
    problems.push(...validation.problems);
    const manifestSha256 = sha256File(manifestPath);
    const archives = {};
    for (const host of validation.hosts) {
        const e = manifest.urls[host];
        archives[host] = {
            url: e.url,
            bytes: e.bytes,
            sha256: e.sha256,
            archive: e.archive,
        };
    }
    toolchain = {
        schema: 1,
        kind: 'wasmrust-toolchain-addon',
        source: manifestPath,
        manifestSha256,
        version: manifest.version,
        license: manifest.license,
        homepage: manifest.homepage ?? '',
        validated: validation.ok,
        checks: validation.checks,
        hosts: validation.hosts,
        targets: validation.targets,
        archives,
        binaryIncluded: false,
        cacheHint: '~/.cache/wasmrustwasm/toolchains (SHA256-geprueft, nicht im Repo)',
        notes: [
            'Nur Manifest + Pruefsummen; Zig-Binaerdateien werden bei Bedarf geladen.',
            'Cross-Shared/-Link nutzt das Addon; ohne Addon bleibt der Schritt skip.',
        ],
    };
}

const nativeIndexPath = join(releaseDir, 'native', 'index.json');
const nativeIndex = exists(nativeIndexPath) ? readJson(nativeIndexPath) : null;
if (!nativeIndex) {
    if (allowMissingNative) skips.push('native-assets per --allow-missing-native uebersprungen');
    else problems.push('release/native/index.json fehlt');
} else if (nativeIndex.skipped === true) {
    skips.push('native-assets skip: ' + (nativeIndex.reason ?? 'unbekannt'));
}

const nativeTargets = [];
let nativeArtifacts = 0;
let nativeBytes = 0;
let crossTargets = 0;
let crossArtifacts = 0;
for (const entry of nativeIndex?.entries ?? []) {
    const list = Array.isArray(entry.artifacts) ? entry.artifacts : [];
    const bytes = list.reduce((n, a) => n + (Number(a.bytes) || 0), 0);
    nativeArtifacts += list.length;
    nativeBytes += bytes;
    const isCross = entry.label !== 'host';
    if (isCross) {
        crossTargets += 1;
        crossArtifacts += list.length;
    }
    nativeTargets.push({
        label: entry.label,
        target: entry.target,
        format: formatForTarget(entry),
        status: entry.status,
        artifacts: list.length,
        bytes,
        runValue: entry.runValue ?? null,
        manifest: entry.manifest ?? '',
        error: entry.error ? String(entry.error).slice(0, 200) : '',
    });
}
nativeTargets.sort((a, b) => a.label.localeCompare(b.label));

const nativeSummary = nativeIndex
    ? {
          ok: nativeIndex.ok === true,
          skipped: nativeIndex.skipped === true,
          reason: nativeIndex.reason ?? '',
          targets: nativeTargets.length,
          okTargets: nativeTargets.filter((t) => t.status === 'ok').length,
          skippedTargets: nativeTargets.filter((t) => t.status === 'skip').length,
          failedTargets: nativeTargets.filter((t) => t.status === 'fail').length,
          artifacts: nativeArtifacts,
          bytes: nativeBytes,
          hostRunValue:
              nativeTargets.find((t) => t.label === 'host')?.runValue ?? null,
      }
    : null;

const crossSummary = nativeIndex
    ? {
          targets: crossTargets,
          okTargets: nativeTargets.filter((t) => t.label !== 'host' && t.status === 'ok').length,
          skippedTargets: nativeTargets.filter((t) => t.label !== 'host' && t.status === 'skip').length,
          artifacts: crossArtifacts,
      }
    : null;

const assets = {
    schema: 1,
    kind: 'wasmrust-release-assets',
    version,
    sourceDateEpoch: epoch,
    toolchainAddon: toolchain
        ? {
              version: toolchain.version,
              license: toolchain.license,
              manifestSha256: toolchain.manifestSha256,
              validated: toolchain.validated,
              hosts: toolchain.hosts,
              targets: toolchain.targets,
              binaryIncluded: false,
          }
        : null,
    native: nativeIndex
        ? {
              summary: nativeSummary,
              targets: nativeTargets,
          }
        : null,
    cross: crossSummary,
    checks: {
        toolchainManifest: toolchain?.validated === true,
        nativeIndex: Boolean(nativeIndex),
        nativeAssets: nativeIndex?.ok === true,
        nativeSkipped: nativeIndex?.skipped === true,
        crossTargets: crossTargets > 0,
        nativeFilesInRelease: nativeIndex
            ? walkFiles(join(releaseDir, 'native')).length > 0
            : false,
    },
    problems,
    skips,
    ok:
        problems.length === 0 &&
        (toolchain?.validated === true || toolchain === null) &&
        (Boolean(nativeIndex) || allowMissingNative) &&
        (nativeIndex?.ok === true || nativeIndex?.skipped === true || !nativeIndex),
    notes: [
        'Toolchain-Addon nur als Manifest/Pruefsummen, keine Binaerdateien im Repo',
        'Cross-Artefakte unter native/<triple>/; Host separat unter native/host/',
        'ASSETS.json ist plattformabhaengig (Host-Hashes) und bleibt aus dem portable-Vergleich',
    ],
};

if (writeRelease) {
    if (!exists(releaseDir)) {
        console.error('REL-12 assets: release-verzeichnis fehlt: ' + releaseDir);
        process.exit(1);
    }
    if (toolchain) writeJson(join(releaseDir, 'TOOLCHAIN-ADDON.json'), toolchain);
    writeJson(join(releaseDir, 'ASSETS.json'), assets);
}

writeJson(reportPath, {
    schema: 1,
    kind: 'rel-assets',
    version,
    releaseDir: displayDir(releaseDir),
    sourceDateEpoch: epoch,
    toolchainAddon: toolchain
        ? {
              validated: toolchain.validated,
              version: toolchain.version,
              manifestSha256: toolchain.manifestSha256,
              hosts: toolchain.hosts.length,
              targets: toolchain.targets.length,
          }
        : null,
    native: nativeSummary,
    cross: crossSummary,
    checks: assets.checks,
    problems,
    skips,
    ok: assets.ok,
});

console.log(
    'REL-12 assets: ' + (assets.ok ? 'ok' : 'FEHLER (' + problems.length + ')') +
    ' — toolchain ' + (toolchain?.version ?? 'fehlt') +
    ', native ' + (nativeSummary?.okTargets ?? 0) + '/' + (nativeSummary?.targets ?? 0) +
    ', cross ' + (crossSummary?.okTargets ?? 0) + '/' + (crossSummary?.targets ?? 0) +
    ', ' + nativeArtifacts + ' artefakte -> ' + reportPath,
);
for (const p of problems) console.error('  ' + p);
process.exit(assets.ok ? 0 : 1);
