#!/usr/bin/env node
// REL-1: lokale Workflow-Validierung. Prüft YAML-Struktur, gepinnte
// Toolchains, Matrix-OS, Berechtigungen und "keine Secrets".
import { execFileSync } from 'node:child_process';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { exists, parseArgs, writeJson } from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const outPath = String(opts.out ?? 'compat/ci-workflows.json');
const allowMissingRuby = opts['allow-missing-ruby'] === true;
const dir = '.github/workflows';
const problems = [];
const skips = [];

function hasRuby() {
    try {
        execFileSync('ruby', ['--version'], { stdio: 'ignore' });
        return true;
    } catch {
        return false;
    }
}

if (!exists(dir)) {
    console.error('REL-1 workflow-check: ' + dir + ' missing');
    process.exit(1);
}
const files = readdirSync(dir)
    .filter((n) => n.endsWith('.yml') || n.endsWith('.yaml'))
    .sort()
    .map((n) => join(dir, n));

const ruby = hasRuby();
if (!ruby) {
    if (!allowMissingRuby) {
        console.error('REL-1 workflow-check: ruby missing (YAML parser); --allow-missing-ruby for the regex fallback');
        process.exit(1);
    }
    skips.push('ruby missing: YAML structure not parsed (regex checks only)');
}

function parseYaml(path) {
    const out = execFileSync(
        'ruby',
        ['-ryaml', '-rjson', '-e', 'puts JSON.generate(YAML.load_file(ARGV[0]))', path],
        { encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] },
    );
    return JSON.parse(out);
}

const allowActions = new Set([
    'actions/checkout@v4',
    'actions/setup-node@v4',
    'actions/upload-artifact@v4',
    'actions/download-artifact@v4',
    'actions/cache@v4',
    'actions/setup-python@v5',
    'dtolnay/rust-toolchain@1.100.0',
]);

const workflows = [];
for (const file of files) {
    const text = readFileSync(file, 'utf8');
    const rel = file.replace(/\\/g, '/');
    const wf = { file: rel, name: '', yaml: ruby, jobs: 0, runners: [], checks: {} };
    const localProblems = [];
    const push = (m) => {
        localProblems.push(m);
        problems.push(rel + ': ' + m);
    };

    // Regex-Checks unabhängig vom Parser
    if (/\$\{\{\s*secrets\./i.test(text)) push('secrets.* referenced (not allowed)');
    if (/\bpull_request_target\b/.test(text)) push('pull_request_target is not allowed');
    if (/\bgit\s+push\b/.test(text)) push('git push in workflow');
    if (/\bcargo\s+publish\b/.test(text)) push('cargo publish in workflow');
    if (/\b(npm|yarn|pnpm)\s+publish\b/.test(text)) push('npm publish in workflow');
    if (/\btwine\s+upload\b/.test(text)) push('twine upload in workflow');
    if (!/RUST_TOOLCHAIN:\s*["']1\.100\.0["']/.test(text)) push('RUST_TOOLCHAIN not pinned to 1.100.0');
    if (!/NODE_VERSION:\s*["']22\.23\.1["']/.test(text)) push('NODE_VERSION not pinned to 22.23.1');
    if (!/SOURCE_DATE_EPOCH:\s*["']?[0-9]+["']?/.test(text)) push('SOURCE_DATE_EPOCH not set');

    let doc = null;
    if (ruby) {
        try {
            doc = parseYaml(file);
        } catch (e) {
            push('YAML parse: ' + String(e.message ?? e).slice(0, 200));
        }
    }

    if (doc) {
        const on = doc.on ?? doc['true'] ?? doc[true];
        wf.name = doc.name ?? '';
        wf.checks.hasOn = Boolean(on);
        if (!on) push('no on trigger');
        wf.checks.permissionsRead = doc.permissions?.contents === 'read';
        if (!wf.checks.permissionsRead) push('top-level permissions.contents != read');
        const env = doc.env ?? {};
        wf.checks.envRust = String(env.RUST_TOOLCHAIN ?? '') === '1.100.0';
        wf.checks.envNode = String(env.NODE_VERSION ?? '') === '22.23.1';
        if (!wf.checks.envRust) push('env.RUST_TOOLCHAIN missing/wrong');
        if (!wf.checks.envNode) push('env.NODE_VERSION missing/wrong');

        const jobs = doc.jobs ?? {};
        wf.jobs = Object.keys(jobs).length;
        if (wf.jobs === 0) push('no jobs');
        for (const [jobName, job] of Object.entries(jobs)) {
            if (!job || typeof job !== 'object') {
                push(`job ${jobName}: invalid`);
                continue;
            }
            if (!job['runs-on']) push(`job ${jobName}: runs-on missing`);
            if (!job['timeout-minutes']) push(`job ${jobName}: timeout-minutes missing`);
            const runsOn = job['runs-on'];
            if (typeof runsOn === 'string') wf.runners.push(runsOn);
            if (Array.isArray(runsOn)) wf.runners.push(...runsOn);
            if (job.if && /github\.event_name\s*==\s*'pull_request'/.test(String(job.if))) {
                // ok
            }
            if (!Array.isArray(job.steps) || job.steps.length === 0) {
                push(`job ${jobName}: steps missing`);
                continue;
            }
            for (const step of job.steps) {
                const uses = step?.uses;
                if (typeof uses !== 'string') continue;
                const ref = uses.trim();
                if (!allowActions.has(ref)) {
                    push(`job ${jobName}: action not pinned/allowed: ${ref}`);
                }
            }
            const jobPerm = job.permissions;
            if (jobPerm && jobPerm.contents === 'write' && !/^publish/.test(jobName)) {
                push(`job ${jobName}: contents:write only allowed in the publish job`);
            }
        }
        wf.checks.matrixOs = ['macos', 'ubuntu', 'windows'].every((os) =>
            JSON.stringify(doc.jobs ?? {}).toLowerCase().includes(os),
        );
        if (!wf.checks.matrixOs) push('CI-Matrix without macos/ubuntu/windows');
        wf.checks.publishOptIn =
            !rel.endsWith('release.yml') ||
            (on?.workflow_dispatch?.inputs?.publish?.default === false &&
                on?.workflow_dispatch?.inputs?.publish?.type === 'boolean');
        if (!wf.checks.publishOptIn) push('release: publish input not opt-in (default false)');
        wf.checks.releaseTag =
            !rel.endsWith('release.yml') ||
            JSON.stringify(on?.push?.tags ?? []).includes('v*');
        if (!wf.checks.releaseTag) push('release: no tag trigger v*');
    }

    wf.problems = localProblems;
    workflows.push(wf);
}

const ok = problems.length === 0 && workflows.length > 0;
const report = {
    schema: 1,
    kind: 'ci-workflows',
    ok,
    workflows: workflows.map((w) => ({
        file: w.file,
        name: w.name,
        yamlParsed: w.yaml,
        jobs: w.jobs,
        runners: [...new Set(w.runners)].sort(),
        checks: w.checks,
        problems: w.problems,
    })),
    checks: {
        workflows: workflows.length,
        ruby,
        secretsFrei: !problems.some((p) => p.includes('secrets')),
        actionsGepinnt: !problems.some((p) => p.includes('action not pinned')),
        matrixVollstaendig: !problems.some((p) => p.includes('CI-Matrix')),
    },
    problems,
    skips,
};
writeJson(outPath, report);
console.log(
    'REL-1 workflow-check: ' + (ok ? 'ok' : 'ERROR (' + problems.length + ')') +
    ' — ' + workflows.length + ' workflows, yaml=' + (ruby ? 'ruby' : 'regex') +
    ' -> ' + outPath,
);
for (const p of problems) console.error('  ' + p);
process.exit(ok ? 0 : 1);
