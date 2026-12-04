#!/usr/bin/env node
// REL-1/2/3/4/6: lokaler Release-Selbsttest. Workflow-Check + zwei
// Release-Läufe (Repro) + SBOM/Signier/Verify-Reports prüfen.
import { execFileSync } from 'node:child_process';
import { ensureSourceDateEpoch, exists, parseArgs, readJson, writeJson } from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const checks = {};
const problems = [];
const epoch = ensureSourceDateEpoch();

function run(name, args) {
    process.stdout.write(`[selftest] ${name}\n`);
    try {
        execFileSync('node', args, {
            stdio: 'inherit',
            env: { ...process.env, SOURCE_DATE_EPOCH: String(epoch) },
        });
        return true;
    } catch (e) {
        problems.push(`${name}: ${String(e.message ?? e).slice(0, 300)}`);
        return false;
    }
}

function check(name, ok, message) {
    checks[name] = ok;
    if (!ok) problems.push(message);
}

const workflowsOk = run('workflow_check', ['scripts/ci/workflow_check.mjs']);
const reproArgs = ['scripts/ci/repro.mjs'];
if (opts['with-compiler'] === true) reproArgs.push('--with-compiler');
const reproOk = run('repro', reproArgs);

const wf = exists('compat/ci-workflows.json') ? readJson('compat/ci-workflows.json') : null;
const repro = exists('compat/rel-repro.json') ? readJson('compat/rel-repro.json') : null;
const sbom = exists('compat/rel-sbom.json') ? readJson('compat/rel-sbom.json') : null;
const signing = exists('compat/rel-signing.json') ? readJson('compat/rel-signing.json') : null;
const signingEnv = exists('compat/rel-signing-env.json')
    ? readJson('compat/rel-signing-env.json')
    : null;
const assets = exists('compat/rel-assets.json') ? readJson('compat/rel-assets.json') : null;
const verify = exists('compat/rel-verify.json') ? readJson('compat/rel-verify.json') : null;
const n6 = exists('compat/n6-native-repro.json') ? readJson('compat/n6-native-repro.json') : null;

check('workflow_check', workflowsOk && wf?.ok === true, 'workflows: nicht ok');
check('workflow_count', wf?.checks?.workflows >= 2, 'workflows: <2');
check('workflow_secrets_frei', wf?.checks?.secretsFrei === true, 'workflows: secrets gefunden');
check('workflow_actions_gepinnt', wf?.checks?.actionsGepinnt === true, 'workflows: actions nicht gepinnt');
check('workflow_matrix', wf?.checks?.matrixVollstaendig === true, 'workflows: matrix unvollstaendig');

check('repro', reproOk && repro?.ok === true, 'repro: nicht ok');
check('repro_runs', repro?.runs === 2, 'repro: runs != 2');
check('repro_identisch', repro?.treeHashA === repro?.treeHashB, 'repro: tree-hash ungleich');
check('repro_dateien', (repro?.files ?? 0) > 0, 'repro: keine dateien');
check('repro_native', repro?.nativeReproOk === true, 'repro: native nicht ok');

check('sbom', sbom?.ok === true, 'sbom: nicht ok');
check('sbom_komponenten', (sbom?.components ?? 0) > 0, 'sbom: keine komponenten');
check('sbom_lizenzen', Array.isArray(sbom?.unknownLicenses) && sbom.unknownLicenses.length === 0, 'sbom: unbekannte lizenzen');

check('signing', signing?.ok === true && signing?.signed === false, 'signing: status ungueltig');
check('signing_dryrun', signing?.dryRun === true, 'signing: kein dry-run');
check(
    'signing_preflight',
    signingEnv?.ok === true && signingEnv?.secretsInReport === false,
    'signing-preflight: nicht ok/secrets',
);
check('assets', assets?.ok === true, 'assets: nicht ok');
check('toolchain_addon', assets?.toolchainAddon?.validated === true, 'toolchain-addon: nicht validiert');
check('verify', verify?.ok === true, 'verify: nicht ok');
check('verify_platform', typeof verify?.platform === 'string' && verify.platform !== '', 'verify: plattform fehlt');
check('n6', n6?.ok === true && n6?.runs === 2, 'n6: nicht ok');

const ok = problems.length === 0;
const report = {
    schema: 1,
    kind: 'rel-selftest',
    ok,
    sourceDateEpoch: epoch,
    checks,
    problems,
    reports: {
        workflows: 'compat/ci-workflows.json',
        repro: 'compat/rel-repro.json',
        sbom: 'compat/rel-sbom.json',
        signing: 'compat/rel-signing.json',
        verify: 'compat/rel-verify.json',
    },
};
writeJson('compat/rel-selftest.json', report);
console.log(
    'REL selftest: ' + (ok ? 'PASS' : 'FAIL (' + problems.length + ')') +
    ' — ' + Object.values(checks).filter(Boolean).length + '/' + Object.keys(checks).length +
    ' checks -> compat/rel-selftest.json',
);
for (const p of problems) console.error('  ' + p);
process.exit(ok ? 0 : 1);
