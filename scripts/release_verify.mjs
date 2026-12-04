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
            problems.push('checksum-zeile ungueltig: ' + t);
            continue;
        }
        map.set(m[2].trim(), m[1]);
    }
    return map;
}

const need = ['manifest.json', 'SBOM.json', 'SHA256SUMS', 'CHECKSUMS.txt', 'ATTESTATION.json', 'LICENSE'];
for (const n of need) {
    checks['datei_' + n] = existsSync(join(OUT, n));
    if (!checks['datei_' + n]) problems.push('datei fehlt: ' + n);
}
if (problems.length === 0) {
    const sums = parseSums(join(OUT, 'SHA256SUMS'));
    let hashesOk = sums.size > 0;
    for (const [name, want] of sums) {
        const p = join(OUT, name);
        if (!existsSync(p)) {
            problems.push('artefakt fehlt: ' + name);
            hashesOk = false;
            continue;
        }
        const got = sha256(p);
        if (got !== want) {
            problems.push('sha256 falsch: ' + name);
            hashesOk = false;
        }
    }
    checks.sha256sums = hashesOk;

    const manifest = JSON.parse(readFileSync(join(OUT, 'manifest.json'), 'utf8'));
    const sbom = JSON.parse(readFileSync(join(OUT, 'SBOM.json'), 'utf8'));
    const att = JSON.parse(readFileSync(join(OUT, 'ATTESTATION.json'), 'utf8'));
    const version = readFileSync('VERSION', 'utf8').trim();
    checks.version_stimmig = manifest.version === version && sbom.version === version && att.version === version;
    if (!checks.version_stimmig) problems.push('versionen weichen von VERSION ab');
    checks.sbom_pakete = Array.isArray(sbom.packages) && sbom.packages.length > 0;
    if (!checks.sbom_pakete) problems.push('SBOM ohne pakete');
    checks.attestation_unsigniert = att.signed === false && typeof att.reason === 'string' && att.reason.length > 10;
    if (!checks.attestation_unsigniert) problems.push('attestation: signed/reason fehlt');
    const sumsSha = att.checksums_file?.sha256;
    checks.attestation_bindet_checksums = sumsSha === sha256(join(OUT, 'SHA256SUMS'));
    if (!checks.attestation_bindet_checksums) problems.push('attestation bindet SHA256SUMS nicht');
    checks.attestation_artefakte = Array.isArray(att.artifacts) && att.artifacts.length === manifest.artifacts.length;
    if (!checks.attestation_artefakte) problems.push('attestation-arteakte != manifest');
    checks.license = readFileSync(join(OUT, 'LICENSE'), 'utf8').includes('MIT License');
    if (!checks.license) problems.push('LICENSE ist nicht MIT');
    checks.manifest_groessen = manifest.artifacts.every((a) => statSync(join(OUT, a.name)).size === a.bytes);
    if (!checks.manifest_groessen) problems.push('manifest-groessen weichen ab');

    const n6Path = join(OUT, 'n6-native-repro.json');
    if (existsSync(n6Path)) {
        const n6 = JSON.parse(readFileSync(n6Path, 'utf8'));
        checks.n6_native_repro = n6.ok === true && n6.runs === 2 &&
            Array.isArray(n6.targets) && n6.targets.length > 0 &&
            n6.targets.every((t) => t.ok === true);
        if (!checks.n6_native_repro) problems.push('n6-native-repro: nicht ok');
        checks.n6_native_artefakte = Array.isArray(n6.targets) &&
            n6.targets.every((t) => Array.isArray(t.hashes) && t.hashes.every((h) => h.equal === true));
        if (!checks.n6_native_artefakte) problems.push('n6-native-repro: artefakt-abweichung');
    } else {
        checks.n6_native_repro = 'skip';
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
    'I4: release-verify ' + (ok ? 'ok' : 'FEHLER (' + problems.length + ')') +
    ' -> compat/i4-release.json' + (ok ? '' : '\n  ' + problems.join('\n  ')),
);
process.exit(ok ? 0 : 1);
