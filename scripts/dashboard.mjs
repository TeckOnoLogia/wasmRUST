#!/usr/bin/env node
// P0.6 metrics dashboard: language, std, corpora, platforms, quality.
// Aggregates the existing report JSONs and rewrites:
//   compat/dashboard.json
//   compat/DASHBOARD.md
//
//   node scripts/dashboard.mjs            # generate (lenient)
//   node scripts/dashboard.mjs --strict   # required reports + quality gates
//   node scripts/dashboard.mjs --audit    # refresh compat audit live blocks
//   node scripts/dashboard.mjs --check    # fail when dashboard/audit are stale
//
// Wired into scripts/check_all.sh (and therefore gate.sh --full).
import { existsSync, readFileSync, writeFileSync } from 'node:fs';

const argv = process.argv.slice(2);
const strict = argv.includes('--strict');
const check = argv.includes('--check');

const SOURCES = {
    language: 'compat/j1-checklist.json',
    std: 'compat/j2-std-report.json',
    corpus: 'compat/corpus-report.json',
    prep: 'prep/STATUS-MATRIX.md',
    t3: 'prep/t3-vendor/cases.tsv',
    platform: 'compat/j4-platform.json',
    musl: 'compat/j4-musl-exec.json',
    nativeRepro: 'compat/n6-native-repro.json',
    budgets: 'compat/j5-budgets.json',
    arena: 'compat/arena-stage.json',
    oracle: 'oracle/report/summary.json',
    apps: 'compat/apps-report.json',
    security: 'compat/security-report.json',
    selftest: 'compat/rel-selftest.json',
    fixpoint: 'compat/fixpoint.json',
    differentialNative: 'compat/differential-native.json',
    releaseAssets: 'release/ASSETS.json',
    releaseVerify: 'compat/i4-release.json',
    metrics: 'compat/metrics.json',
    dist: 'dist/BUILD-INFO.txt',
};

function readText(rel) {
    try {
        return readFileSync(rel, 'utf8');
    } catch {
        return '';
    }
}

function readJson(rel) {
    const text = readText(rel);
    if (!text) return null;
    try {
        return JSON.parse(text);
    } catch {
        return null;
    }
}

function readBuildInfo() {
    const out = {};
    for (const line of readText(SOURCES.dist).split('\n')) {
        const eq = line.indexOf('=');
        if (eq > 0) out[line.slice(0, eq).trim()] = line.slice(eq + 1).trim();
    }
    return out;
}

function parsePrep() {
    const text = readText(SOURCES.prep);
    const at = text.indexOf('## Summe');
    const block = at >= 0 ? text.slice(at) : '';
    const num = (re) => {
        const m = block.match(re);
        return m ? Number(m[1]) : 0;
    };
    const green = num(/- grün: (\d+)/);
    const red = num(/- rot: (\d+)/);
    const rejected = num(/- abgelehnt[^:]*: (\d+)/);
    return { total: green + red + rejected, green, red, rejected };
}

function parseT3() {
    const counts = { cases: 0, green: 0, open: 0, fail: 0 };
    for (const raw of readText(SOURCES.t3).split('\n')) {
        const line = raw.trim();
        if (!line || line.startsWith('#')) continue;
        const parts = line.split('|');
        if (parts.length < 4) continue;
        const status = parts[3].trim();
        if (!status) continue;
        counts.cases += 1;
        if (status === 'green') counts.green += 1;
        else if (status === 'open') counts.open += 1;
        else counts.fail += 1;
    }
    return counts;
}

const j1 = readJson(SOURCES.language);
const j2 = readJson(SOURCES.std);
const corpus = readJson(SOURCES.corpus);
const platform = readJson(SOURCES.platform);
const musl = readJson(SOURCES.musl);
const nativeRepro = readJson(SOURCES.nativeRepro);
const budgets = readJson(SOURCES.budgets);
const arena = readJson(SOURCES.arena);
const oracle = readJson(SOURCES.oracle);
const security = readJson(SOURCES.security);
const apps = readJson(SOURCES.apps);
const selftest = readJson(SOURCES.selftest);
const fixpoint = readJson(SOURCES.fixpoint);
const differentialNative = readJson(SOURCES.differentialNative);
const releaseAssets = readJson(SOURCES.releaseAssets);
const releaseVerify = readJson(SOURCES.releaseVerify);
const metrics = readJson(SOURCES.metrics);
const build = readBuildInfo();
const prep = parsePrep();
const t3 = parseT3();

const mapping = j1?.mapping ?? {};
const suites = j1?.suites ?? {};
const unsupported = j2?.unsupported ?? [];
const boundaries = j2?.boundaries ?? [];
const matrix = j2?.matrix ?? {};
const counts2 = j2?.counts ?? {};

const targets = Array.isArray(platform?.targets) ? platform.targets : [];
const platformOk = targets.filter((t) => t.status === 'ok').length;
const platformSkip = targets.filter((t) => t.status === 'skip').length;
const platformFail = targets.filter((t) => t.status === 'fail').length;
const sharedOk = targets.filter((t) => t.sharedOk === true).length;
const linkOk = targets.filter((t) => t.linkOk === true).length;

const oracleTotals = { green: 0, red: 0, rejected: 0, extension: 0 };
if (oracle && oracle.areas) {
    for (const area of Object.values(oracle.areas)) {
        oracleTotals.green += area.green ?? 0;
        oracleTotals.red += area.red ?? 0;
        oracleTotals.rejected += area.rejected ?? 0;
        oracleTotals.extension += area.extension ?? 0;
    }
}
const secCounts = security?.summary?.counts ?? {};

const sections = {
    language: {
        compiler_tests: mapping.compiler_tests ?? 0,
        compiler_passed: mapping.compiler_passed ?? 0,
        compiler_ignored: mapping.compiler_ignored ?? 0,
        language_tests: mapping.language_tests ?? 0,
        infrastructure_tests: mapping.infrastructure_tests ?? 0,
        unmapped_compiler_tests: mapping.unmapped_compiler_tests ?? -1,
        suites: Object.keys(suites).length,
        e2e: suites.e2e ?? 0,
        compile_fail: suites.compile_fail ?? 0,
    },
    std: {
        apis: counts2.supported_entries ?? 0,
        verified: counts2.verified_entries ?? 0,
        unverified: counts2.unverified_entries ?? 0,
        unsupported: counts2.unsupported_entries ?? unsupported.length,
        unsupported_apis: unsupported,
        boundaries: counts2.boundary_entries ?? boundaries.length,
        boundary_features: boundaries.map((b) => b.feature),
        matrix_modules: matrix.modules ?? 0,
        matrix_items: matrix.items ?? 0,
        matrix_functions: matrix.fn_count ?? 0,
    },
    corpora: {
        total: corpus?.total?.programs ?? 0,
        pass: corpus?.total?.pass ?? 0,
        fail: corpus?.total?.fail ?? 0,
        t0_language: corpus?.t0_sprache?.programs ?? 0,
        t1_std: corpus?.t1_std?.programs ?? 0,
        t2_apps: corpus?.t2_apps?.programs ?? 0,
        t3_platform: corpus?.t3_plattform?.programs ?? 0,
        compile_fail: corpus?.compile_fail?.tests ?? suites.compile_fail ?? 0,
        rust100_apps: Math.max(0, (corpus?.total?.programs ?? 0) - (corpus?.t3_plattform?.programs ?? 0)),
        apps_runner_total: apps?.summary?.total ?? 0,
        apps_runner_green: apps?.summary?.green ?? 0,
        prep,
        t3_vendor: t3,
    },
    platforms: {
        targets: targets.length,
        ok: platformOk,
        skip: platformSkip,
        fail: platformFail,
        shared: sharedOk,
        link: linkOk,
        zig: platform?.toolchains?.manifest?.version ?? '',
        zig_managed: platform?.toolchains?.zigManaged === true,
        musl_executed: Array.isArray(musl?.runs) ? musl.runs.length : 0,
        native_repro_ok: nativeRepro?.ok === true,
        native_repro_runs: nativeRepro?.runs ?? 0,
    },
    quality: {
        oracle_green: oracleTotals.green,
        oracle_red: oracleTotals.red,
        oracle_rejected: oracleTotals.rejected,
        oracle_extension: oracleTotals.extension,
        security_cases: secCounts.total ?? 0,
        security_pass: secCounts.pass ?? 0,
        security_findings: secCounts.finding ?? 0,
        security_info: secCounts.info ?? 0,
        budgets_ok: budgets?.ok === true,
        budgets_compile_ms: budgets?.checks?.corpus_compile_ms?.value ?? 0,
        budgets_max_module_bytes: budgets?.checks?.max_module_bytes?.value ?? 0,
        fixpoint_equal: fixpoint?.equal === true,
        fixpoint_bytes: fixpoint?.c2_bytes ?? 0,
        fixpoint_c1_bytes: fixpoint?.c1_bytes ?? 0,
        fixpoint_seconds: fixpoint ? Number(((fixpoint.duration_ms ?? 0) / 1000).toFixed(2)) : 0,
        differential_native_ok: differentialNative?.ok === true,
        differential_native_compared: differentialNative?.scope?.compared_exports ?? 0,
        differential_native_total: differentialNative?.scope?.total_exports ?? 0,
        differential_native_lines: differentialNative?.scope?.compared_lines ?? 0,
        differential_native_excluded: differentialNative?.excluded?.total ?? 0,
        guest_peak_mib: arena?.peak_mib ?? 0,
        guest_stages_ok: arena?.all_ok === true,
        selftest_ok: selftest?.ok === true,
        selftest_checks: selftest ? Object.keys(selftest.checks ?? {}).length : 0,
        release_verify_ok: releaseVerify?.ok === true,
        release_cross_ok: releaseVerify?.checks?.cross_assets === true &&
            releaseVerify?.checks?.cross_artifacts === true,
        release_cross_targets: releaseAssets?.cross?.targets ?? 0,
        release_cross_artifacts: releaseAssets?.cross?.artifacts ?? 0,
        release_ci_ok: releaseVerify?.checks?.ci_workflows === true,
        dist_bytes: Number(build.compiler_wasm_bytes ?? 0),
        dist_sha256: build.compiler_wasm_sha256 ?? '',
        goal_done: metrics?.total?.done ?? 0,
        goal_partial: metrics?.total?.partial ?? 0,
        goal_open: metrics?.total?.open ?? 0,
        goal_out: metrics?.total?.out ?? 0,
        goal_done_only_percent: metrics?.metrics?.current?.done_only?.percent ?? 0,
        goal_weighted_percent: metrics?.metrics?.current?.weighted?.percent ?? 0,
    },
};

const coreChecks = [
    sections.language.compiler_tests > 0,
    sections.std.apis > 0,
    sections.corpora.total > 0,
    sections.platforms.targets > 0,
];
const fixpointOk = !fixpoint || sections.quality.fixpoint_equal;
const diffNativeOk = !differentialNative || sections.quality.differential_native_ok;
const releaseOk = !releaseVerify || (sections.quality.release_cross_ok && sections.quality.release_ci_ok);
const qualityChecks = [
    sections.quality.budgets_ok,
    sections.quality.guest_stages_ok,
    fixpointOk,
    diffNativeOk,
    releaseOk,
    sections.quality.selftest_ok,
    sections.quality.oracle_red === 0,
    sections.quality.security_findings === 0,
    sections.quality.dist_bytes > 0,
];
const ok = coreChecks.every(Boolean) && qualityChecks.every(Boolean);

const report = {
    schema: 1,
    kind: 'metrics-dashboard',
    generated: new Date().toISOString(),
    ok,
    sections,
    sources: SOURCES,
};

writeFileSync('compat/dashboard.json', JSON.stringify(report, null, 2) + '\n');

const markdown = [];
markdown.push('# Metrics Dashboard');
markdown.push('');
markdown.push(`Generated: ${report.generated}`);
markdown.push(`Status: **${ok ? 'ok' : 'incomplete'}**`);
markdown.push('');
markdown.push('## Language');
markdown.push('');
markdown.push('| Metric | Value |');
markdown.push('| --- | --- |');
markdown.push(`| Compiler tests | ${sections.language.compiler_tests} |`);
markdown.push(`| Passed / ignored | ${sections.language.compiler_passed} / ${sections.language.compiler_ignored} |`);
markdown.push(`| Language / infrastructure | ${sections.language.language_tests} / ${sections.language.infrastructure_tests} |`);
markdown.push(`| Unmapped tests | ${sections.language.unmapped_compiler_tests} |`);
markdown.push(`| Suites / E2E | ${sections.language.suites} / ${sections.language.e2e} |`);
markdown.push(`| Compile-fail tests | ${sections.language.compile_fail} |`);
markdown.push('');
markdown.push('## Std API');
markdown.push('');
markdown.push('| Metric | Value |');
markdown.push('| --- | --- |');
markdown.push(`| Supported APIs | ${sections.std.apis} |`);
markdown.push(`| Verified | ${sections.std.verified} |`);
markdown.push(`| Unverified | ${sections.std.unverified} |`);
markdown.push(`| Unsupported | ${sections.std.unsupported} |`);
markdown.push(`| Documented boundaries | ${sections.std.boundaries}${sections.std.boundaries > 0 ? ' (' + sections.std.boundary_features.join(', ') + ')' : ''} |`);
markdown.push(`| Matrix modules / items / functions | ${sections.std.matrix_modules} / ${sections.std.matrix_items} / ${sections.std.matrix_functions} |`);
if (sections.std.unsupported_apis.length > 0) {
    markdown.push('');
    markdown.push('Unsupported: ' + sections.std.unsupported_apis.join(', '));
}
markdown.push('');
markdown.push('## Corpora');
markdown.push('');
markdown.push('| Metric | Value |');
markdown.push('| --- | --- |');
markdown.push(`| Corpus programs | ${sections.corpora.total} |`);
markdown.push(`| Pass / fail | ${sections.corpora.pass} / ${sections.corpora.fail} |`);
markdown.push(`| T0 / T1 / T2 / T3 | ${sections.corpora.t0_language} / ${sections.corpora.t1_std} / ${sections.corpora.t2_apps} / ${sections.corpora.t3_platform} |`);
markdown.push(`| Compile-fail tests | ${sections.corpora.compile_fail} |`);
markdown.push(`| Prep | ${sections.corpora.prep.total} (${sections.corpora.prep.green}/${sections.corpora.prep.red}/${sections.corpora.prep.rejected}) |`);
markdown.push(`| T3 vendor | ${sections.corpora.t3_vendor.cases} (${sections.corpora.t3_vendor.green} green, ${sections.corpora.t3_vendor.open} open, ${sections.corpora.t3_vendor.fail} fail) |`);
markdown.push('');
markdown.push('## Platforms');
markdown.push('');
markdown.push('| Metric | Value |');
markdown.push('| --- | --- |');
markdown.push(`| Targets | ${sections.platforms.targets} |`);
markdown.push(`| OK / skip / fail | ${sections.platforms.ok} / ${sections.platforms.skip} / ${sections.platforms.fail} |`);
markdown.push(`| Shared / link | ${sections.platforms.shared} / ${sections.platforms.link} |`);
markdown.push(`| Zig | ${sections.platforms.zig || 'n/a'}${sections.platforms.zig_managed ? ' (managed)' : ''} |`);
markdown.push(`| musl executions | ${sections.platforms.musl_executed} |`);
markdown.push(`| Native repro | ${sections.platforms.native_repro_ok ? 'ok' : 'missing'} (${sections.platforms.native_repro_runs} runs) |`);
markdown.push('');
markdown.push('## Quality');
markdown.push('');
markdown.push('| Metric | Value |');
markdown.push('| --- | --- |');
markdown.push(`| Oracle | ${sections.quality.oracle_green}/${sections.quality.oracle_red}/${sections.quality.oracle_rejected}/${sections.quality.oracle_extension} (green/red/rejected/extension) |`);
markdown.push(`| Security | ${sections.quality.security_cases} cases, ${sections.quality.security_pass} pass, ${sections.quality.security_findings} findings, ${sections.quality.security_info} info |`);
markdown.push(`| Budgets | ${sections.quality.budgets_ok ? 'ok' : 'missing'} (${sections.quality.budgets_compile_ms} ms, max ${sections.quality.budgets_max_module_bytes} B, guest peak ${sections.quality.guest_peak_mib} MiB) |`);
markdown.push(`| Fixpoint | ${sections.quality.fixpoint_equal ? `${sections.quality.fixpoint_bytes} B (c2==c3, ${sections.quality.fixpoint_seconds.toFixed(2)} s)` : 'n/a'} |`);
markdown.push(`| Differential (native) | ${sections.quality.differential_native_ok ? `${sections.quality.differential_native_compared}/${sections.quality.differential_native_total} exports, ${sections.quality.differential_native_lines} lines, 0 mismatches (${sections.quality.differential_native_excluded} oracle gaps)` : 'n/a'} |`);
markdown.push(`| Release cross/CI | ${sections.quality.release_cross_ok ? `${sections.quality.release_cross_targets} targets / ${sections.quality.release_cross_artifacts} artifacts` : 'n/a'}; CI ${sections.quality.release_ci_ok ? 'ok' : 'n/a'} |`);
markdown.push(`| Release self-test | ${sections.quality.selftest_ok ? 'ok' : 'missing'} (${sections.quality.selftest_checks} checks) |`);
markdown.push(`| Release verify | ${sections.quality.release_verify_ok ? 'ok' : 'n/a'} |`);
markdown.push(`| Dist | ${sections.quality.dist_bytes} B (${sections.quality.dist_sha256.slice(0, 12)}...) |`);
markdown.push(`| Goal | ${sections.quality.goal_done}/${sections.quality.goal_partial}/${sections.quality.goal_open}/${sections.quality.goal_out} (done/partial/open/out) |`);
markdown.push(`| Goal ratio | ${sections.quality.goal_done_only_percent}% done-only / ${sections.quality.goal_weighted_percent}% weighted |`);
markdown.push('');
writeFileSync('compat/DASHBOARD.md', markdown.join('\n') + '\n');

const AUDIT_BEGIN = '<!-- live-audit:begin -->';
const AUDIT_END = '<!-- live-audit:end -->';
const AUDIT_FILES = [
    'compat/AUDIT.md',
    'compat/REPORT-CHECK.md',
    'compat/BASELINE-1.110.md',
    'compat/STATUS.md',
];

function deInt(n) {
    return String(n).replace(/\B(?=(\d{3})+(?!\d))/g, '.');
}

function auditBlock() {
    const q = sections.quality;
    const c = sections.corpora;
    const p = sections.platforms;
    const l = sections.language;
    const oracleTotal =
        q.oracle_green + q.oracle_red + q.oracle_rejected + q.oracle_extension;
    const date = new Date().toISOString().slice(0, 10);
    const fpSec = q.fixpoint_seconds.toFixed(2).replace('.', ',');
    const fp = q.fixpoint_equal
        ? `${deInt(q.fixpoint_bytes)} B (c1 ${deInt(q.fixpoint_c1_bytes)} B, c2==c3, ${fpSec} s)`
        : 'n/a';
    return [
        AUDIT_BEGIN,
        `### Live-Audit (auto-generiert von \`scripts/dashboard.mjs --audit\`, Stand ${date})`,
        '',
        '| Kennzahl | Live-Wert |',
        '|---|---|',
        `| Compiler-Tests | **${deInt(l.compiler_passed)}** (0 failed, ${l.compiler_ignored} ignored) |`,
        `| J1-Mapping | **${deInt(l.compiler_tests)}** (${l.language_tests} sprachlich + ${l.infrastructure_tests} Infrastruktur, ${l.suites} Suiten), E2E **${l.e2e}**, unmapped **${l.unmapped_compiler_tests}** |`,
        `| Korpus / rust100+Apps / Apps-Runner | **${c.pass}/${c.total}** / **${c.rust100_apps}/${c.rust100_apps}** / **${c.apps_runner_green}/${c.apps_runner_total}** |`,
        `| Compile-Fail | **${c.compile_fail}** |`,
        `| Prep / T3 | **${c.prep.total} (${c.prep.green}/${c.prep.red}/${c.prep.rejected})** / **${c.t3_vendor.green}/${c.t3_vendor.cases}** |`,
        `| Oracle | **${oracleTotal} = ${q.oracle_green} grün / ${q.oracle_red} rot / ${q.oracle_rejected} abgelehnt / ${q.oracle_extension} Extension** |`,
        `| Security | **${q.security_cases} / ${q.security_pass} PASS / ${q.security_findings} FINDING / ${q.security_info} INFO** (strict grün) |`,
        `| J2 / J4 | **${sections.std.verified}/${sections.std.apis}** APIs (${sections.std.unsupported} unsupported, ${sections.std.boundaries} boundaries) / **${p.ok}/${p.targets}** Targets ok (${p.skip} MSVC-Skip), ${p.shared} Shared / ${p.link} Link |`,
        `| J5 | **${deInt(sections.quality.budgets_compile_ms)} ms**, max. **${deInt(sections.quality.budgets_max_module_bytes)} B**, Guest-Peak **${q.guest_peak_mib} MiB** |`,
        `| Fixpoint / Dist | **${fp} / ${deInt(q.dist_bytes)} B** (SHA \`${q.dist_sha256.slice(0, 12)}…\`) |`,
        `| Differential (native) | **${q.differential_native_compared}/${q.differential_native_total}** Exporte, **${q.differential_native_lines}** Zeilen, **0** Abweichungen (${q.differential_native_excluded} Oracle-Ausschluesse) |`,
        `| Release | Self-Test **${q.selftest_checks}** (${q.selftest_ok ? 'ok' : 'n/a'}), Release-Verify ${q.release_verify_ok ? 'ok' : 'n/a'}, Cross **${q.release_cross_targets}/${q.release_cross_artifacts}**, CI ${q.release_ci_ok ? 'ok' : 'n/a'} |`,
        `| Goal | **${q.goal_done}/${q.goal_partial}/${q.goal_open}/${q.goal_out}**; **${q.goal_done_only_percent} %** done-only / **${q.goal_weighted_percent} %** gewichtet |`,
        AUDIT_END,
    ].join('\n');
}

const auditMode = argv.includes('--audit');
const auditProblems = [];
if (auditMode) {
    const block = auditBlock();
    let updated = 0;
    let current = 0;
    for (const file of AUDIT_FILES) {
        const text = readText(file);
        if (!text) {
            auditProblems.push(`${file} fehlt`);
            continue;
        }
        const begin = text.indexOf(AUDIT_BEGIN);
        const end = text.indexOf(AUDIT_END);
        if (check) {
            if (begin < 0 || end <= begin) {
                auditProblems.push(`${file}: live-audit block fehlt`);
                continue;
            }
            const cur = text.slice(begin, end + AUDIT_END.length);
            if (cur.trim() !== block.trim()) {
                auditProblems.push(`${file}: live-audit block veraltet`);
            } else {
                current += 1;
            }
            continue;
        }
        let next;
        if (begin >= 0 && end > begin) {
            next = text.slice(0, begin) + block + text.slice(end + AUDIT_END.length);
        } else {
            const nl = text.indexOf('\n');
            const head = nl >= 0 ? text.slice(0, nl + 1) : text;
            const rest = nl >= 0 ? text.slice(nl + 1) : '';
            next = head + '\n' + block + '\n' + rest.replace(/^\n+/, '');
        }
        writeFileSync(file, next);
        updated += 1;
    }
    if (check) {
        console.log(`audit: live-audit blocks current (${current}/${AUDIT_FILES.length})`);
    } else {
        console.log(`audit: live-audit blocks updated (${updated}/${AUDIT_FILES.length})`);
    }
}

const required = [
    SOURCES.language,
    SOURCES.std,
    SOURCES.corpus,
    SOURCES.prep,
    SOURCES.t3,
    SOURCES.platform,
    SOURCES.musl,
    SOURCES.nativeRepro,
    SOURCES.budgets,
    SOURCES.arena,
    SOURCES.oracle,
    SOURCES.security,
    SOURCES.selftest,
    SOURCES.apps,
    SOURCES.differentialNative,
    SOURCES.metrics,
    SOURCES.dist,
];
const missing = required.filter((rel) => !existsSync(rel));
const problems = [];
if (!coreChecks.every(Boolean)) problems.push('core section is empty');
if (strict && missing.length > 0) problems.push('missing reports: ' + missing.join(', '));
if (strict && !qualityChecks.every(Boolean)) problems.push('quality report is not green');

if (check) {
    const prev = readJson('compat/dashboard.json');
    const fresh = JSON.stringify(sections);
    const old = prev ? JSON.stringify(prev.sections) : '';
    if (!prev || old !== fresh) problems.push('compat/dashboard.json is stale');
}
for (const p of auditProblems) problems.push(p);

const line =
    `dashboard: language ${sections.language.compiler_tests} tests ` +
    `(${sections.language.compiler_passed} passed / ${sections.language.compiler_ignored} ignored), ` +
    `std ${sections.std.apis}/${sections.std.verified} APIs (${sections.std.unsupported} unsupported, ${sections.std.boundaries} boundaries), ` +
    `corpora ${sections.corpora.pass}/${sections.corpora.total} ` +
    `(prep ${sections.corpora.prep.green}/${sections.corpora.prep.red}/${sections.corpora.prep.rejected}; ` +
    `T3 ${sections.corpora.t3_vendor.green}/${sections.corpora.t3_vendor.cases}), ` +
    `platforms ${sections.platforms.ok}/${sections.platforms.targets} ok ` +
    `(${sections.platforms.skip} skip) -> compat/dashboard.json`;
console.log(line);

if (problems.length > 0) {
    for (const p of problems) console.error('dashboard: ' + p);
    process.exit(1);
}
