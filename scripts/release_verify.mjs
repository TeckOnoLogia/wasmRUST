#!/usr/bin/env node
// I4/E6: Release-Verifikation — prueft SHA256SUMS/CHECKSUMS.txt gegen die
// Artefakte, Manifest/SBOM-Konsistenz und die Attestation (signed:false mit
// Begruendung). Ergebnis: compat/i4-release.json
import { readFileSync, existsSync, statSync, writeFileSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { basename, join } from 'node:path';

const OUT = process.argv[2] ?? 'release';
const problems = [];
const checks = {};

function sha256(path) {
    return createHash('sha256').update(readFileSync(path)).digest('hex');
}

function parseSums(path) {
    const map = new Map();
    for (const line of readFileSync(path, 'utf8').split('\n')) {
        const t = line.trim();
        if (!t || t.startsWith('#')) continue;
        const m = t.match(/^([0-9a-f]{64})\s+(.+)$/);
        if (!m) {
            problems.push('checksum line invalid: ' + t);
            continue;
        }
        map.set(m[2].trim(), m[1]);
    }
    return map;
}

const need = ['manifest.json', 'SBOM.json', 'SHA256SUMS', 'CHECKSUMS.txt', 'ATTESTATION.json', 'LICENSE'];
for (const n of need) {
    checks['datei_' + n] = existsSync(join(OUT, n));
    if (!checks['datei_' + n]) problems.push('file missing: ' + n);
}
if (problems.length === 0) {
    const sums = parseSums(join(OUT, 'SHA256SUMS'));
    let hashesOk = sums.size > 0;
    for (const [name, want] of sums) {
        const p = join(OUT, name);
        if (!existsSync(p)) {
            problems.push('artifact missing: ' + name);
            hashesOk = false;
            continue;
        }
        const got = sha256(p);
        if (got !== want) {
            problems.push('sha256 wrong: ' + name);
            hashesOk = false;
        }
    }
    checks.sha256sums = hashesOk;

    const manifest = JSON.parse(readFileSync(join(OUT, 'manifest.json'), 'utf8'));
    const sbom = JSON.parse(readFileSync(join(OUT, 'SBOM.json'), 'utf8'));
    const att = JSON.parse(readFileSync(join(OUT, 'ATTESTATION.json'), 'utf8'));
    const version = readFileSync('VERSION', 'utf8').trim();
    checks.version_stimmig = manifest.version === version && sbom.version === version && att.version === version;
    if (!checks.version_stimmig) problems.push('versions differ from VERSION');
    checks.sbom_pakete = Array.isArray(sbom.packages) && sbom.packages.length > 0;
    if (!checks.sbom_pakete) problems.push('SBOM without packages');
    checks.attestation_unsigniert = att.signed === false && typeof att.reason === 'string' && att.reason.length > 10;
    if (!checks.attestation_unsigniert) problems.push('attestation: signed/reason missing');
    const sumsSha = att.checksums_file?.sha256;
    checks.attestation_bindet_checksums = sumsSha === sha256(join(OUT, 'SHA256SUMS'));
    if (!checks.attestation_bindet_checksums) problems.push('attestation does not bind SHA256SUMS');
    checks.attestation_artefakte = Array.isArray(att.artifacts) && att.artifacts.length === manifest.artifacts.length;
    if (!checks.attestation_artefakte) problems.push('attestation artifacts != manifest');
    checks.license = readFileSync(join(OUT, 'LICENSE'), 'utf8').includes('MIT License');
    if (!checks.license) problems.push('LICENSE is not MIT');
    checks.manifest_groessen = manifest.artifacts.every((a) => statSync(join(OUT, a.name)).size === a.bytes);
    if (!checks.manifest_groessen) problems.push('manifest sizes differ');

    const n6Path = join(OUT, 'n6-native-repro.json');
    if (existsSync(n6Path)) {
        const n6 = JSON.parse(readFileSync(n6Path, 'utf8'));
        checks.n6_native_repro = n6.ok === true && n6.runs === 2 &&
            Array.isArray(n6.targets) && n6.targets.length > 0 &&
            n6.targets.every((t) => t.ok === true);
        if (!checks.n6_native_repro) problems.push('n6-native-repro: not ok');
        checks.n6_native_artefakte = Array.isArray(n6.targets) &&
            n6.targets.every((t) => Array.isArray(t.hashes) && t.hashes.every((h) => h.equal === true));
        if (!checks.n6_native_artefakte) problems.push('n6-native-repro: artifact mismatch');
    } else {
        checks.n6_native_repro = 'skip';
    }

    const assetsPath = join(OUT, 'ASSETS.json');
    if (existsSync(assetsPath)) {
        const assets = JSON.parse(readFileSync(assetsPath, 'utf8'));
        const cross = assets.cross ?? {};
        const crossTargets = Number(cross.targets ?? 0);
        const crossOk = Number(cross.okTargets ?? 0);
        const crossArtifacts = Number(cross.artifacts ?? 0);
        checks.cross_targets = crossTargets >= 9;
        if (!checks.cross_targets) problems.push('cross targets <9');
        checks.cross_assets = assets.ok === true &&
            crossTargets > 0 && crossOk === crossTargets && crossArtifacts > 0;
        if (!checks.cross_assets) problems.push('cross assets missing/incomplete');
        const nativeTargets = Array.isArray(assets.native?.targets)
            ? assets.native.targets.filter((t) => t.target !== 'host')
            : [];
        checks.cross_artifacts = nativeTargets.length >= 9 &&
            nativeTargets.every((t) => t.status === 'ok' && Number(t.artifacts) > 0);
        if (!checks.cross_artifacts) problems.push('cross artifacts missing/empty');
    } else {
        checks.cross_targets = false;
        checks.cross_assets = false;
        checks.cross_artifacts = false;
        problems.push('ASSETS.json missing (cross-link release)');
    }

    const ciPath = 'compat/ci-workflows.json';
    if (existsSync(ciPath)) {
        const ci = JSON.parse(readFileSync(ciPath, 'utf8'));
        checks.ci_workflows = ci.ok === true &&
            Number(ci.checks?.workflows ?? 0) >= 2 &&
            ci.checks?.secretsFrei === true &&
            ci.checks?.actionsGepinnt === true &&
            ci.checks?.matrixVollstaendig === true;
        if (!checks.ci_workflows) problems.push('CI workflows incomplete');
    } else {
        checks.ci_workflows = false;
        problems.push('compat/ci-workflows.json missing');
    }
}

const ok = problems.length === 0;
const report = {
    schema: 1,
    kind: 'i4-release-verify',
    generated: new Date().toISOString(),
    dir: basename(OUT),
    checks,
    problems,
    ok,
};
writeFileSync('compat/i4-release.json', JSON.stringify(report, null, 2) + '\n');
console.log(
    'I4: release-verify ' + (ok ? 'ok' : 'ERROR (' + problems.length + ')') +
    ' -> compat/i4-release.json' + (ok ? '' : '\n  ' + problems.join('\n  ')),
);
process.exit(ok ? 0 : 1);
