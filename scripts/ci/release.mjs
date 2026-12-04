#!/usr/bin/env node
// REL-5: Release-Orchestrierung. Ruft die Native-Skripte nur auf:
//   native_repro -> release.sh -> native_assets -> sbom -> sign -> verify.
// Schreibt RELEASE.json + CI-CHECKSUMS.txt (deterministisch, ohne Secrets).
import { execFileSync } from 'node:child_process';
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import {
    ROOT,
    ensureSourceDateEpoch,
    exists,
    fileInfo,
    isoFromEpoch,
    parseArgs,
    readJson,
    relPosix,
    resolveCli,
    sha256File,
    toolchainInfo,
    walkFiles,
    writeJson,
} from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const outDir = String(opts.out ?? 'release');
const version = String(opts.version ?? readFileSync('VERSION', 'utf8').trim());
const cli = resolveCli(String(opts.cli ?? ''));
const epoch = ensureSourceDateEpoch();
const problems = [];
const notes = [];

function step(name, cmd, args) {
    process.stdout.write(`[release] ${name}\n`);
    try {
        execFileSync(cmd, args, {
            cwd: ROOT,
            stdio: 'inherit',
            env: { ...process.env, SOURCE_DATE_EPOCH: String(epoch) },
        });
        return true;
    } catch (e) {
        problems.push(`${name}: ${String(e.message ?? e).slice(0, 300)}`);
        return false;
    }
}

// 1) native-Repro (nur aufrufen)
let nativeReproOk = false;
if (opts['skip-native'] !== true) {
    const relCli = relPosix(ROOT, cli);
    const cliArg = relCli.startsWith('..') ? cli : relCli;
    nativeReproOk = step('native_repro', 'node', ['scripts/native_repro.mjs', '--cli', cliArg]);
} else {
    notes.push('native_repro per --skip-native uebersprungen');
    if (exists('compat/n6-native-repro.json')) {
        nativeReproOk = readJson('compat/n6-native-repro.json').ok === true;
    }
}

// 2) Optional: compiler.wasm aus dem Selfhost-Test
if (opts['with-compiler'] === true) {
    if (!step('compiler_wasm', 'node', ['scripts/ci/compiler_wasm.mjs'])) {
        console.error('REL-5 release: compiler.wasm fehlgeschlagen');
        process.exit(1);
    }
} else {
    notes.push('compiler.wasm nicht neu gebaut (--with-compiler fuer Selfhost-Wasm)');
}

// 3) Release-Basis (Native-Workstream, unverändert)
if (!step('release.sh', 'bash', ['scripts/release.sh', version, outDir])) {
    console.error('REL-5 release: release.sh fehlgeschlagen');
    process.exit(1);
}

// 4) Native Demo-Assets (Host + Cross)
let nativeAssetsOk = false;
if (opts['skip-native-assets'] !== true) {
    const stepOk = step('native_assets', 'node', [
        'scripts/ci/native_assets.mjs',
        '--out',
        join(outDir, 'native'),
        '--cli',
        cli,
    ]);
    const idx = join(outDir, 'native', 'index.json');
    nativeAssetsOk = stepOk && exists(idx) && readJson(idx).ok === true;
} else {
    notes.push('native_assets per --skip-native-assets uebersprungen');
}

// 4b) Toolchain-Addon + Cross-Asset-Manifest
let assetsOk = opts['skip-assets'] === true;
if (opts['skip-assets'] !== true) {
    const assetArgs = ['scripts/ci/release_assets.mjs', '--release', outDir, '--write'];
    if (opts['allow-missing-assets'] === true) assetArgs.push('--allow-missing-native');
    assetsOk = step('assets', 'node', assetArgs);
} else {
    notes.push('assets per --skip-assets uebersprungen');
}

// 5) SBOM/Provenienz/Lizenzen
if (opts['skip-sbom'] !== true) {
    if (!step('sbom', 'node', ['scripts/ci/sbom.mjs', '--release', outDir, '--write'])) {
        console.error('REL-5 release: SBOM fehlgeschlagen');
        process.exit(1);
    }
} else {
    notes.push('sbom per --skip-sbom uebersprungen');
}

// 6) Signier-Preflight + Dry-Run-Scaffold
let preflightOk = false;
if (opts['skip-sign'] !== true) {
    preflightOk = step('sign_preflight', 'node', [
        'scripts/ci/sign_preflight.mjs',
        '--out',
        'compat/rel-signing-env.json',
        '--write-release',
        outDir,
    ]);
}
if (opts['skip-sign'] !== true) {
    if (!step('sign', 'node', ['scripts/ci/sign.mjs', '--release', outDir, '--write', '--dry-run'])) {
        console.error('REL-5 release: Signier-Scaffold fehlgeschlagen');
        process.exit(1);
    }
} else {
    notes.push('sign per --skip-sign uebersprungen');
}

// 7) RELEASE.json (ohne sich selbst/Checksums)
const manifest = exists(join(outDir, 'manifest.json')) ? readJson(join(outDir, 'manifest.json')) : null;
const provenance = exists(join(outDir, 'PROVENANCE.json')) ? readJson(join(outDir, 'PROVENANCE.json')) : null;
const sbomReport = exists('compat/rel-sbom.json') ? readJson('compat/rel-sbom.json') : null;
const signingReport = exists('compat/rel-signing.json') ? readJson('compat/rel-signing.json') : null;
const nativeIndex = exists(join(outDir, 'native', 'index.json'))
    ? readJson(join(outDir, 'native', 'index.json'))
    : null;
const assets = exists(join(outDir, 'ASSETS.json')) ? readJson(join(outDir, 'ASSETS.json')) : null;
const toolchainAddon = exists(join(outDir, 'TOOLCHAIN-ADDON.json'))
    ? readJson(join(outDir, 'TOOLCHAIN-ADDON.json'))
    : null;
const preflight = exists(join(outDir, 'SIGNING-PREFLIGHT.json'))
    ? readJson(join(outDir, 'SIGNING-PREFLIGHT.json'))
    : null;
const j4 = exists('compat/j4-platform.json') ? readJson('compat/j4-platform.json') : null;
const n6 = exists('compat/n6-native-repro.json') ? readJson('compat/n6-native-repro.json') : null;

const generated = new Set(['RELEASE.json', 'CI-CHECKSUMS.txt']);
const releaseFiles = walkFiles(outDir)
    .filter((p) => !generated.has(relPosix(outDir, p)))
    .map((p) => fileInfo(outDir, p));

const release = {
    schema: 1,
    kind: 'wasmrust-release',
    version,
    crateVersion: (() => {
        try {
            const text = readFileSync('Cargo.toml', 'utf8');
            const section = text.split('[workspace.package]')[1] ?? '';
            const m = section.match(/version\s*=\s*"([^"]+)"/);
            return m ? m[1] : '';
        } catch {
            return '';
        }
    })(),
    license: 'MIT OR Apache-2.0',
    sourceDateEpoch: epoch,
    created: isoFromEpoch(epoch),
    sourceDigest: provenance?.sourceDigest ?? '',
    toolchain: provenance?.toolchain ?? toolchainInfo(),
    releaseFiles,
    primaryArtifacts: manifest?.artifacts ?? [],
    nativeAssets: nativeIndex
        ? {
              ok: nativeIndex.ok === true,
              entries: (nativeIndex.entries ?? []).length,
              okEntries: (nativeIndex.entries ?? []).filter((e) => e.status === 'ok').length,
              skippedEntries: (nativeIndex.entries ?? []).filter((e) => e.status === 'skip').length,
              runValue: (nativeIndex.entries ?? []).find((e) => e.label === 'host')?.runValue ?? null,
          }
        : null,
    toolchainAddon: toolchainAddon
        ? {
              version: toolchainAddon.version ?? '',
              license: toolchainAddon.license ?? '',
              manifestSha256: toolchainAddon.manifestSha256 ?? '',
              validated: toolchainAddon.validated === true,
              hosts: (toolchainAddon.hosts ?? []).length,
              targets: (toolchainAddon.targets ?? []).length,
              binaryIncluded: toolchainAddon.binaryIncluded === true,
          }
        : null,
    assets: assets
        ? {
              ok: assets.ok === true,
              native: assets.native?.summary ?? null,
              cross: assets.cross ?? null,
              checks: assets.checks ?? {},
              problems: assets.problems ?? [],
          }
        : null,
    signingPreflight: preflight
        ? {
              ok: preflight.ok === true,
              simulated: preflight.simulated === true,
              ready: preflight.ready ?? null,
              invalid: preflight.invalid ?? [],
              missing: preflight.missing ?? [],
              secretsInReport: preflight.secretsInReport === true,
          }
        : null,
    checks: {
        nativeRepro: nativeReproOk && n6?.ok === true,
        nativeAssets: nativeAssetsOk,
        assets: assetsOk && assets?.ok === true,
        toolchainAddon: toolchainAddon?.validated === true,
        signingPreflight: preflightOk && preflight?.ok === true,
        sbom: sbomReport?.ok === true,
        signing: signingReport?.ok === true && signingReport?.signed === false,
        platformMatrix: j4
            ? {
                  targets: j4.counts?.targets ?? 0,
                  ok: j4.counts?.ok ?? 0,
                  fail: j4.counts?.fail ?? 0,
                  skip: j4.counts?.skip ?? 0,
                  sharedSkip: j4.counts?.sharedSkip ?? 0,
                  linkSkip: j4.counts?.linkSkip ?? 0,
              }
            : null,
    },
    notes: [
        'Release-Basis aus scripts/release.sh (Native-Workstream, unveraendert)',
        'native Demo-Assets unter native/ (Host + Cross-Objekte/Archive)',
        'SBOM.cdx.json/PROVENANCE.json/LICENSES.md aus scripts/ci/sbom.mjs',
        'SIGNING.json ist dry-run, signed:false (keine Zertifikate im Repo)',
        'dist/ wird zentral gebaut und hier nur referenziert/geprueft',
        ...notes,
    ],
};
writeJson(join(outDir, 'RELEASE.json'), release);

// 8) CI-CHECKSUMS über alle Dateien inkl. RELEASE.json
const allFiles = walkFiles(outDir)
    .filter((p) => relPosix(outDir, p) !== 'CI-CHECKSUMS.txt')
    .sort((a, b) => relPosix(outDir, a).localeCompare(relPosix(outDir, b)));
const lines = [
    `# wasmrustwasm release ${version} CI checksums (SOURCE_DATE_EPOCH=${epoch})`,
];
for (const f of allFiles) {
    lines.push(`${sha256File(f)}  ${relPosix(outDir, f)}`);
}
writeFileSync(join(outDir, 'CI-CHECKSUMS.txt'), lines.join('\n') + '\n');

// 9) Verifikation
let verifyOk = true;
if (opts['skip-verify'] !== true) {
    verifyOk = step('verify', 'node', [
        'scripts/ci/verify.mjs',
        '--release',
        outDir,
        '--platform',
        `local-${process.platform}-${process.arch}`,
    ]);
} else {
    notes.push('verify per --skip-verify uebersprungen');
}

// 9b) j6/i4-Konsistenzberichte (REL-14)
let reportsOk = true;
if (opts['skip-verify'] !== true && opts['skip-reports'] !== true) {
    const reportArgs = ['scripts/ci/release_reports.mjs', '--release', outDir];
    if (opts['allow-missing-assets'] === true) reportArgs.push('--allow-missing-assets');
    reportsOk = step('release_reports', 'node', reportArgs);
} else {
    notes.push('release_reports per --skip-verify/--skip-reports uebersprungen');
}

const totalBytes = releaseFiles.reduce((n, f) => n + f.bytes, 0);
console.log(
    `REL-5 release ${version}: ${releaseFiles.length} dateien (${totalBytes} B), ` +
    `native ${release.nativeAssets?.okEntries ?? 0}/${release.nativeAssets?.entries ?? 0}, ` +
    `toolchain ${release.toolchainAddon?.version ?? 'fehlt'}, ` +
    `source ${release.sourceDigest.slice(0, 12)}…, verify ${verifyOk ? 'ok' : 'FEHLER'}, ` +
    `reports ${reportsOk ? 'ok' : 'FEHLER'}`,
);
if (!verifyOk || !reportsOk || !assetsOk || problems.length > 0) {
    for (const p of problems) console.error('  ' + p);
    process.exit(1);
}
