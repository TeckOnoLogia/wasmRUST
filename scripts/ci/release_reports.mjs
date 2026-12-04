#!/usr/bin/env node
// REL-14: j6-release.json aus dem gebauten Release erzeugen und mit
// i4-release.json/rel-verify.json/RELEASE.json konsistent halten.
// Keine Secrets, keine absoluten Pfade; Zeitstempel aus SOURCE_DATE_EPOCH.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import {
    ensureSourceDateEpoch,
    exists,
    fileInfo,
    isoFromEpoch,
    parseArgs,
    readJson,
    relPosix,
    sha256File,
    walkFiles,
    writeJson,
} from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const releaseDir = String(opts.release ?? 'release');
const outPath = String(opts.out ?? 'compat/j6-release.json');
const consistencyPath = String(opts.consistency ?? 'compat/rel-consistency.json');
const allowMissingAssets = opts['allow-missing-assets'] === true;
const epoch = ensureSourceDateEpoch();
const version = String(opts.version ?? readFileSync('VERSION', 'utf8').trim());

const problems = [];
const checks = {};
const notes = [];
const skips = [];

function check(name, ok, message, required = true) {
    checks[name] = ok;
    if (!ok && required) problems.push(message);
}

function readMaybe(path) {
    try {
        return readJson(path);
    } catch {
        return null;
    }
}

if (!exists(releaseDir)) {
    console.error('REL-14 reports: release-verzeichnis fehlt: ' + releaseDir);
    process.exit(1);
}

const manifest = readMaybe(join(releaseDir, 'manifest.json'));
const sbom = readMaybe(join(releaseDir, 'SBOM.json'));
const attestation = readMaybe(join(releaseDir, 'ATTESTATION.json'));
const releaseManifest = readMaybe(join(releaseDir, 'RELEASE.json'));
const signing = readMaybe(join(releaseDir, 'SIGNING.json'));
const signingPreflight = readMaybe(join(releaseDir, 'SIGNING-PREFLIGHT.json'));
const assets = readMaybe(join(releaseDir, 'ASSETS.json'));
const toolchainAddon = readMaybe(join(releaseDir, 'TOOLCHAIN-ADDON.json'));
const i4 = readMaybe('compat/i4-release.json');
const verify = readMaybe('compat/rel-verify.json');
const n6 = readMaybe('compat/n6-native-repro.json');

check('manifest', Boolean(manifest), 'manifest.json fehlt');
check('sbom', Boolean(sbom), 'SBOM.json fehlt');
check('attestation', Boolean(attestation), 'ATTESTATION.json fehlt');
check(
    'version',
    Boolean(manifest) &&
        manifest.version === version &&
        sbom?.version === version &&
        attestation?.version === version,
    'versionen in manifest/SBOM/attestation != VERSION ' + version,
);
check(
    'i4_release',
    i4?.ok === true && i4?.checks?.version_stimmig === true,
    'compat/i4-release.json nicht ok/version',
);
if (!i4) skips.push('compat/i4-release.json fehlt (release_verify noch nicht gelaufen)');
check(
    'rel_verify',
    verify?.ok === true && verify?.version === version,
    'compat/rel-verify.json nicht ok/version',
);
if (!verify) skips.push('compat/rel-verify.json fehlt (verify noch nicht gelaufen)');
check(
    'release_manifest',
    releaseManifest?.version === version,
    'RELEASE.json version != VERSION',
);
check(
    'artifacts',
    Array.isArray(manifest?.artifacts) &&
        manifest.artifacts.length > 0 &&
        Array.isArray(attestation?.artifacts) &&
        attestation.artifacts.length === manifest.artifacts.length,
    'manifest/attestation artefaktlisten ungleich/leer',
);
check(
    'sbom_packages',
    Array.isArray(sbom?.packages) && sbom.packages.length > 0,
    'SBOM.json ohne pakete',
);
check(
    'attestation_checksums',
    attestation?.checksums_file?.sha256 === sha256File(join(releaseDir, 'SHA256SUMS')),
    'attestation bindet SHA256SUMS nicht',
);
check('signed_false', attestation?.signed === false, 'attestation.signed != false');
check(
    'signing',
    signing?.signed === false && signing?.dryRun === true,
    'SIGNING.json: kein dry-run/signed:false',
);
if (signingPreflight) {
    check('signing_preflight', signingPreflight.secretsInReport === false, 'SIGNING-PREFLIGHT enthaelt secrets');
    check(
        'signing_preflight_ready',
        signingPreflight.simulated === true ||
            (signingPreflight.ready?.macos === false &&
                signingPreflight.ready?.notary === false &&
                signingPreflight.ready?.windows === false),
        'Signier-Preflight meldet unerwartete Bereitschaft',
        false,
    );
} else {
    skips.push('SIGNING-PREFLIGHT.json fehlt');
}
check('toolchain_addon', Boolean(toolchainAddon) && toolchainAddon.validated === true, 'TOOLCHAIN-ADDON.json fehlt/ungueltig', !allowMissingAssets);
check('assets', Boolean(assets?.ok), 'ASSETS.json fehlt/nicht ok', !allowMissingAssets);
if (!toolchainAddon) skips.push('TOOLCHAIN-ADDON.json fehlt');
if (!assets) skips.push('ASSETS.json fehlt');

const artifactCount = manifest?.artifacts?.length ?? 0;
const releaseFiles = releaseManifest?.releaseFiles ?? [];
const ciChecksums = exists(join(releaseDir, 'CI-CHECKSUMS.txt'))
    ? readFileSync(join(releaseDir, 'CI-CHECKSUMS.txt'), 'utf8')
          .split('\n')
          .filter((l) => l.trim() !== '' && !l.trim().startsWith('#'))
          .map((l) => l.match(/^([0-9a-f]{64})\s{2}(.+)$/))
          .filter(Boolean)
          .map((m) => ({ path: m[2], sha256: m[1] }))
    : [];
check(
    'ci_checksums',
    ciChecksums.length === walkFiles(releaseDir).length - 1,
    `CI-CHECKSUMS deckt ${ciChecksums.length} dateien, release hat ${walkFiles(releaseDir).length - 1} (ohne sich selbst)`,
);

const artifacts = (manifest?.artifacts ?? []).map((a) => ({
    name: a.name,
    bytes: a.bytes,
    sha256: a.sha256,
}));
const nativeEntries = assets?.native?.targets ?? [];
const ok = problems.length === 0;

const report = {
    schema: 1,
    kind: 'j6-release',
    generated: isoFromEpoch(epoch),
    version,
    releaseDir,
    artifacts,
    artifactCount,
    releaseFileCount: releaseFiles.length,
    sbomPackages: sbom?.packages?.length ?? 0,
    attestation: attestation
        ? {
              signed: attestation.signed === true,
              reason: attestation.reason ?? '',
              checksumsSha256: attestation.checksums_file?.sha256 ?? '',
          }
        : null,
    releaseVerify: i4
        ? { ok: i4.ok === true, checks: i4.checks ?? {}, problems: i4.problems ?? [] }
        : null,
    verification: verify
        ? {
              ok: verify.ok === true,
              platform: verify.platform,
              checks: verify.checks ?? {},
              problems: verify.problems ?? [],
              skips: verify.skips ?? [],
          }
        : null,
    assets: assets
        ? {
              ok: assets.ok === true,
              toolchainAddon: assets.toolchainAddon
                  ? {
                        version: assets.toolchainAddon.version,
                        validated: assets.toolchainAddon.validated === true,
                        hosts: assets.toolchainAddon.hosts?.length ?? 0,
                        targets: assets.toolchainAddon.targets?.length ?? 0,
                    }
                  : null,
              native: assets.native?.summary ?? null,
              cross: assets.cross?.summary ?? null,
          }
        : null,
    toolchainAddon: toolchainAddon
        ? {
              version: toolchainAddon.version ?? '',
              license: toolchainAddon.license ?? '',
              manifestSha256: toolchainAddon.manifestSha256 ?? '',
              binaryIncluded: toolchainAddon.binaryIncluded === true,
          }
        : null,
    signing: signing
        ? {
              signed: signing.signed === true,
              notarized: signing.notarized === true,
              dryRun: signing.dryRun === true,
              artifacts: (signing.artifacts ?? []).length,
              ready: signingPreflight?.ready ?? null,
          }
        : null,
    compilerWasmPresent: exists(join(releaseDir, 'compiler.wasm')),
    compilerWasm: exists(join(releaseDir, 'compiler.wasm'))
        ? fileInfo(releaseDir, join(releaseDir, 'compiler.wasm'))
        : null,
    distPresent: exists('dist'),
    nativeRepro: n6
        ? { ok: n6.ok === true, runs: n6.runs, targets: (n6.targets ?? []).length }
        : null,
    checks,
    problems,
    skips,
    ok,
    notes: [
        'release.sh + release_verify ohne Aenderung',
        'compiler.wasm aus selfhost_project_zip (falls --with-compiler)',
        'Signierung/Notarisierung offen (Owner-Secrets, dry-run)',
        'native Cross-Assets unter native/<triple>/ (Host separat)',
        ...notes,
    ],
};

const consistency = {
    schema: 1,
    kind: 'rel-consistency',
    generated: isoFromEpoch(epoch),
    version,
    ok,
    checks,
    problems,
    skips,
    reports: {
        i4: 'compat/i4-release.json',
        j6: outPath,
        verify: 'compat/rel-verify.json',
        sbom: 'compat/rel-sbom.json',
        signing: 'compat/rel-signing-env.json',
    },
};

writeJson(outPath, report);
writeJson(consistencyPath, consistency);
console.log(
    'REL-14 reports: ' + (ok ? 'ok' : 'FEHLER (' + problems.length + ')') +
    ' — j6 ' + artifactCount + ' artefakte, sbom ' + report.sbomPackages +
    ', i4 ' + (i4?.ok === true) + ', verify ' + (verify?.ok === true) +
    ' -> ' + outPath,
);
for (const p of problems) console.error('  ' + p);
process.exit(ok ? 0 : 1);
