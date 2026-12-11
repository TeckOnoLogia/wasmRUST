#!/usr/bin/env node
// REL-6: Release-Verifikation je Plattform. Ruft release_verify.mjs auf und
// prüft zusätzlich SBOM/Provenienz/Signier-Report/CI-Checksums/Matrix/Repro.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { basename, join, relative, resolve } from 'node:path';
import {
    ROOT,
    ensureSourceDateEpoch,
    exists,
    fileInfo,
    isoFromEpoch,
    parseArgs,
    readJson,
    relPosix,
    sha256File,
    toolchainInfo,
    walkFiles,
    writeJson,
} from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const releaseDir = String(opts.release ?? 'release');
const outPath = String(opts.out ?? 'compat/rel-verify.json');
const platform = String(opts.platform ?? `${process.platform}-${process.arch}`);
const skipReleaseVerify = opts['skip-release-verify'] === true;
const allowBasic = opts['allow-basic'] === true;
const epoch = ensureSourceDateEpoch();

const checks = {};
const problems = [];
const skips = [];
const version = readFileSync('VERSION', 'utf8').trim();

function check(name, ok, message) {
    checks[name] = ok;
    if (!ok && message) problems.push(message);
    return ok;
}

function readMaybe(path) {
    try {
        return readJson(path);
    } catch {
        return null;
    }
}

if (!exists(releaseDir)) {
    console.error('REL-6 verify: release directory missing: ' + releaseDir);
    process.exit(1);
}

// 1) Bestehende Native-Verifikation (unverändert aufrufen)
let i4 = readMaybe('compat/i4-release.json');
if (!skipReleaseVerify) {
    try {
        execFileSync('node', ['scripts/release_verify.mjs', releaseDir], {
            cwd: ROOT,
            encoding: 'utf8',
            stdio: ['ignore', 'pipe', 'pipe'],
        });
        i4 = readMaybe('compat/i4-release.json');
        check('release_verify', i4?.ok === true, 'release_verify not ok');
        check('i4_cross_assets', i4?.checks?.cross_assets === true, 'i4: cross assets missing');
        check('i4_cross_artifacts', i4?.checks?.cross_artifacts === true, 'i4: cross artifacts missing');
        check('i4_ci_workflows', i4?.checks?.ci_workflows === true, 'i4: CI workflows missing');
    } catch (e) {
        const msg = String(e.stderr ?? e.message ?? e).slice(0, 400);
        check('release_verify', false, 'release_verify failed: ' + msg);
    }
} else {
    skips.push('release_verify skipped via --skip-release-verify');
}

// 2) Version + Manifest
if (exists(join(releaseDir, 'manifest.json'))) {
    const m = readJson(join(releaseDir, 'manifest.json'));
    check('manifest_version', m.version === version, 'manifest.version != VERSION');
    check(
        'manifest_artifacts',
        Array.isArray(m.artifacts) && m.artifacts.length > 0,
        'manifest without artifacts',
    );
} else {
    check('manifest_version', false, 'manifest.json missing');
}

// 3) CI-Checksums decken alle Dateien ab
const sumsPath = join(releaseDir, 'CI-CHECKSUMS.txt');
if (exists(sumsPath)) {
    const lines = readFileSync(sumsPath, 'utf8')
        .split('\n')
        .map((l) => l.trim())
        .filter((l) => l !== '' && !l.startsWith('#'));
    const listed = new Map();
    let bad = 0;
    for (const line of lines) {
        const m = line.match(/^([0-9a-f]{64})\s{2}(.+)$/);
        if (!m) {
            bad += 1;
            continue;
        }
        listed.set(m[2], m[1]);
    }
    const files = walkFiles(releaseDir).filter((p) => relPosix(releaseDir, p) !== 'CI-CHECKSUMS.txt');
    let mismatch = 0;
    for (const f of files) {
        const rel = relPosix(releaseDir, f);
        const want = listed.get(rel);
        if (!want) {
            mismatch += 1;
            continue;
        }
        if (sha256File(f) !== want) mismatch += 1;
    }
    check(
        'ci_checksums',
        bad === 0 && mismatch === 0 && listed.size === files.length,
        `CI-CHECKSUMS: ${bad} invalid, ${mismatch} mismatched, ${listed.size} listed / ${files.length} files`,
    );
} else {
    check('ci_checksums', false, 'CI-CHECKSUMS.txt missing');
}

// 4) SBOM + Provenienz + Lizenzen
const cdx = readMaybe(join(releaseDir, 'SBOM.cdx.json'));
if (cdx) {
    check(
        'sbom_format',
        cdx.bomFormat === 'CycloneDX' && cdx.specVersion === '1.5',
        'SBOM.cdx.json: wrong format/version',
    );
    check(
        'sbom_components',
        Array.isArray(cdx.components) && cdx.components.length > 0,
        'SBOM without components',
    );
    const noLicense = (cdx.components ?? []).filter(
        (c) => !Array.isArray(c.licenses) || c.licenses.length === 0,
    );
    check('sbom_licenses', noLicense.length === 0, `${noLicense.length} components without a license`);
} else if (!allowBasic) {
    check('sbom_format', false, 'SBOM.cdx.json missing');
}

const prov = readMaybe(join(releaseDir, 'PROVENANCE.json'));
if (prov) {
    check(
        'provenance_digest',
        typeof prov.sourceDigest === 'string' && /^[0-9a-f]{64}$/.test(prov.sourceDigest),
        'PROVENANCE sourceDigest missing/invalid',
    );
    check('provenance_version', prov.version === version, 'PROVENANCE version != VERSION');
    const cdxDigest = cdx?.metadata?.component?.properties?.find(
        (p) => p.name === 'wasmrust:source-digest',
    )?.value;
    check(
        'provenance_bindet_sbom',
        cdxDigest === prov.sourceDigest,
        'SBOM/provenance digests differ',
    );
    check(
        'provenance_repro',
        prov.reproducibility?.ok === true && prov.reproducibility?.runs === 2,
        'PROVENANCE: native-repro not ok/runs!=2',
    );
} else if (!allowBasic) {
    check('provenance_digest', false, 'PROVENANCE.json missing');
}

const licensesPath = join(releaseDir, 'LICENSES.md');
if (exists(licensesPath)) {
    const text = readFileSync(licensesPath, 'utf8');
    check(
        'licenses_md',
        text.includes('MIT') && text.includes('Apache-2.0'),
        'LICENSES.md without MIT/Apache-2.0',
    );
} else if (!allowBasic) {
    check('licenses_md', false, 'LICENSES.md missing');
}

// 4b) Toolchain-Addon + Cross-Assets (REL-12)
const addon = readMaybe(join(releaseDir, 'TOOLCHAIN-ADDON.json'));
if (addon) {
    check(
        'toolchain_addon',
        addon.validated === true &&
            addon.binaryIncluded === false &&
            /^[0-9a-f]{64}$/.test(String(addon.manifestSha256 ?? '')) &&
            Array.isArray(addon.hosts) &&
            addon.hosts.length > 0 &&
            Array.isArray(addon.targets) &&
            addon.targets.length > 0,
        'TOOLCHAIN-ADDON.json: validated/hosts/targets/binaryIncluded missing',
    );
} else if (!allowBasic) {
    check('toolchain_addon', false, 'TOOLCHAIN-ADDON.json missing');
}
const assets = readMaybe(join(releaseDir, 'ASSETS.json'));
if (assets) {
    const nativeOk =
        (assets.native?.summary?.targets ?? 0) > 0 &&
        (assets.native?.summary?.okTargets ?? 0) > 0 &&
        (assets.cross?.targets ?? 0) > 0;
    const nativeSkipped = assets.native?.summary?.skipped === true;
    check(
        'release_assets',
        assets.ok === true &&
            assets.toolchainAddon?.validated === true &&
            (nativeOk || nativeSkipped),
        'ASSETS.json: ok/toolchain/native/cross incomplete',
    );
} else if (!allowBasic) {
    check('release_assets', false, 'ASSETS.json missing');
}

// 5) Signier-Report: unsigniert mit Begruendung, keine Secrets
const signingPreflight = readMaybe(join(releaseDir, 'SIGNING-PREFLIGHT.json'));
if (signingPreflight) {
    check(
        'signing_preflight',
        signingPreflight.secretsInReport === false &&
            signingPreflight.ready !== undefined &&
            signingPreflight.ok === true,
        'SIGNING-PREFLIGHT.json: secrets/ready/ok missing',
    );
} else {
    skips.push('SIGNING-PREFLIGHT.json missing');
}
const signing = readMaybe(join(releaseDir, 'SIGNING.json'));
if (signing) {
    const unsignedOk =
        signing.signed === true ||
        (signing.signed === false && typeof signing.reason === 'string' && signing.reason.length > 10);
    check('signing_status', unsignedOk, 'SIGNING.json: signed/reason missing');
    const text = JSON.stringify(signing);
    check(
        'signing_keine_secrets',
        !/BEGIN [A-Z ]*PRIVATE KEY|PRIVATE KEY-----|password\s*[:=]\s*[^<\s]/.test(text),
        'SIGNING.json contains possible secrets',
    );
} else if (!allowBasic) {
    check('signing_status', false, 'SIGNING.json missing');
}

// 6) Release-Manifest (CI)
const rel = readMaybe(join(releaseDir, 'RELEASE.json'));
if (rel) {
    check('release_version', rel.version === version, 'RELEASE.json version != VERSION');
    check(
        'release_files',
        Array.isArray(rel.releaseFiles) && rel.releaseFiles.length > 0,
        'RELEASE.json without releaseFiles',
    );
    check(
        'release_source_digest',
        typeof rel.sourceDigest === 'string' && /^[0-9a-f]{64}$/.test(rel.sourceDigest),
        'RELEASE.json sourceDigest missing',
    );
    if (rel.nativeAssets?.ok === true) {
        check(
            'native_assets',
            rel.nativeAssets.runValue === 6,
            'native-assets: host run(5)!=6',
        );
    } else {
        skips.push('native-assets skip/missing (toolchain or platform)');
    }
    check(
        'release_toolchain_addon',
        rel.toolchainAddon?.validated === true &&
            rel.toolchainAddon?.binaryIncluded === false,
        'RELEASE.json toolchainAddon missing/not validated',
    );
    check(
        'release_assets',
        rel.assets?.ok === true &&
            ((rel.assets?.cross?.targets ?? 0) > 0 ||
                rel.assets?.native?.skipped === true),
        'RELEASE.json assets missing/cross empty',
    );
    check(
        'release_signing_preflight',
        rel.signingPreflight?.secretsInReport === false && rel.signingPreflight?.ok === true,
        'RELEASE.json signingPreflight missing/secrets',
    );
} else if (!allowBasic) {
    check('release_version', false, 'RELEASE.json missing');
}

// 7) Plattformmatrix + native Repro
const j4 = readMaybe('compat/j4-platform.json');
if (j4) {
    const c = j4.counts ?? {};
    check(
        'j4_matrix',
        c.targets === 9 && c.fail === 0 && (c.ok ?? 0) + (c.skip ?? 0) === 9,
        `j4: targets=${c.targets} ok=${c.ok} fail=${c.fail} skip=${c.skip}`,
    );
    const rows = Array.isArray(j4.targets) ? j4.targets : [];
    const sharedDocumented =
        rows.length === 9 &&
        rows.every(
            (r) =>
                r.sharedOk === true ||
                String(r.shared ?? '').startsWith('skip') ||
                r.status === 'skip',
        );
    const documented =
        sharedDocumented &&
        (c.linkSkip ?? 0) + (c.linkOk ?? 0) === 9;
    check('j4_shared_link_dokumentiert', documented, 'j4: shared/link status incomplete');
} else {
    skips.push('compat/j4-platform.json missing');
}

const n6 = readMaybe('compat/n6-native-repro.json');
if (n6) {
    check(
        'n6_repro',
        n6.ok === true && n6.runs === 2 && (n6.targets ?? []).every((t) => t.ok === true),
        'n6-native-repro: not ok',
    );
    const host = (n6.targets ?? []).find((t) => t.target === 'host');
    check('n6_host_run', host?.runValue === 6, 'n6: host run(5)!=6');
} else {
    skips.push('compat/n6-native-repro.json missing');
}

// 8) dist/ optional (wird zentral gebaut)
if (exists('dist')) {
    const distVersion = exists('dist/VERSION') ? readFileSync('dist/VERSION', 'utf8').trim() : '';
    check('dist_version', distVersion === version, 'dist/VERSION != VERSION');
    if (exists('dist/SHA256SUMS')) {
        const lines = readFileSync('dist/SHA256SUMS', 'utf8')
            .split('\n')
            .map((l) => l.trim())
            .filter(Boolean);
        let bad = 0;
        for (const line of lines) {
            const m = line.match(/^([0-9a-f]{64})\s{2}(.+)$/);
            if (!m) {
                bad += 1;
                continue;
            }
            const p = join('dist', m[2]);
            if (!exists(p) || sha256File(p) !== m[1]) bad += 1;
        }
        check('dist_checksums', bad === 0, `dist/SHA256SUMS: ${bad} mismatched`);
    } else {
        skips.push('dist/SHA256SUMS missing');
    }
} else {
    skips.push('dist/ not present (central build)');
}

// 9) Release-Dateien im Report (ohne generierte Metadaten)
const generated = new Set([
    'CI-CHECKSUMS.txt',
    'RELEASE.json',
    'SBOM.cdx.json',
    'PROVENANCE.json',
    'LICENSES.md',
    'SIGNING.json',
]);
const releaseFiles = walkFiles(releaseDir)
    .filter((p) => !generated.has(relPosix(releaseDir, p)))
    .map((p) => fileInfo(releaseDir, p));

const releaseAbs = resolve(releaseDir);
let releaseLabel = relative(ROOT, releaseAbs).split('\\').join('/');
if (releaseLabel.startsWith('..')) releaseLabel = basename(releaseAbs);

const report = {
    schema: 1,
    kind: 'rel-verify',
    platform,
    host: toolchainInfo(),
    version,
    releaseDir: releaseLabel,
    sourceDateEpoch: epoch,
    generated: isoFromEpoch(epoch),
    checks,
    releaseFiles,
    problems,
    skips,
    ok: problems.length === 0,
};
writeJson(outPath, report);
console.log(
    'REL-6 verify [' + platform + ']: ' + (report.ok ? 'ok' : 'ERROR (' + problems.length + ')') +
    ' — ' + Object.keys(checks).length + ' checks, ' + releaseFiles.length + ' release files -> ' + outPath,
);
for (const p of problems) console.error('  ' + p);
process.exit(report.ok ? 0 : 1);
