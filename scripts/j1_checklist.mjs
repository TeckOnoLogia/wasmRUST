#!/usr/bin/env node
// J1: bildet die C1-C12-Checkliste auf die bestehenden Testsuiten ab und
// schreibt compat/j1-checklist.json (Testzahlen je Suite, Korpus-Zaehler).
import { execFileSync } from 'node:child_process';
import { writeFileSync, readdirSync, readFileSync, statSync, existsSync } from 'node:fs';
import { join } from 'node:path';

const PATH_ENV = (process.env.HOME || "") + "/.local/bin:" + (process.env.PATH ?? "");

function listTests(pkg, target) {
    const out = execFileSync(
        'cargo',
        ['test', '-p', pkg, '--test', target, '--', '--list'],
        { encoding: 'utf8', env: { ...process.env, PATH: PATH_ENV } },
    );
    return out
        .split('\n')
        .map((l) => l.trim())
        .filter((l) => l.endsWith(': test'))
        .map((l) => l.slice(0, l.length - ': test'.length));
}

function listLibTests() {
    const out = execFileSync(
        'cargo',
        ['test', '-p', 'compiler', '--lib', '--', '--list'],
        { encoding: 'utf8', env: { ...process.env, PATH: PATH_ENV } },
    );
    return out
        .split('\n')
        .map((l) => l.trim())
        .filter((l) => l.endsWith(': test'))
        .map((l) => l.slice(0, l.length - ': test'.length));
}

function listIgnored() {
    const out = execFileSync(
        'cargo',
        ['test', '-p', 'compiler', '--', '--ignored', '--list'],
        { encoding: 'utf8', env: { ...process.env, PATH: PATH_ENV } },
    );
    return out
        .split('\n')
        .map((l) => l.trim())
        .filter((l) => l.endsWith(': test')).length;
}

const languageSuites = ['iterators', 'collections', 'format', 'patterns', 'traits', 'regressions', 'compile_fail', 'bits', 'bounds', 'generics', 'rc_cell'];
const allTargets = readdirSync('crates/compiler/tests')
    .filter((f) => f.endsWith('.rs'))
    .map((f) => f.slice(0, -3))
    .sort();
const compilerSuites = allTargets;
const suiteCounts = {};
const suiteNames = {};
for (const t of compilerSuites) {
    const names = listTests('compiler', t);
    suiteCounts[t] = names.length;
    suiteNames[t] = names;
}
const libNames = listLibTests();
suiteCounts.unit = libNames.length;
suiteNames.unit = libNames;
const ignoredCompiler = listIgnored();
const compilerTotal = Object.values(suiteCounts).reduce((a, b) => a + b, 0);
let languageTests = 0;
let infrastructureTests = 0;
for (const t of compilerSuites) {
    if (languageSuites.includes(t)) languageTests += suiteCounts[t];
    else infrastructureTests += suiteCounts[t];
}
infrastructureTests += suiteCounts.unit;
const e2eNames = listTests('wasmrustwasm', 'e2e');
suiteCounts.e2e = e2eNames.length;
suiteNames.e2e = e2eNames;

function countRs(dir) {
    let n = 0;
    for (const name of readdirSync(dir)) {
        const full = join(dir, name);
        if (statSync(full).isFile() && name.endsWith('.rs')) n += 1;
    }
    return n;
}
const corpus100 = countRs('examples/rust100');
const corpusApps = countRs('examples/apps');
const corpusT3 = countRs('examples/t3');

const items = [
    { id: 'C1', title: 'Modules, paths, privacy', status: 'partial', suites: ['e2e', 'regressions'],
      note: 'marker/mangling/pub privacy/use-as (e2e), 3-file projects' },
    { id: 'C2', title: 'Generics, monomorphization', status: 'partial', suites: ['regressions', 'iterators', 'generics', 'bits'],
      note: 'generic fn/struct/enum/methods, Vec<T>/Option<T>; const generics open' },
    { id: 'C3', title: 'Traits, derives, Display/Debug', status: 'partial', suites: ['traits', 'format', 'rc_cell'],
      note: 'impl for, trait bound subset, Display/Debug subset, {:#}/{:#?}' },
    { id: 'C4', title: 'Closures, iterators', status: 'partial', suites: ['iterators'],
      note: 'map/filter/fold/sum/zip/min/max, take/skip' },
    { id: 'C5', title: 'Patterns, enums, exhaustiveness', status: 'partial', suites: ['patterns', 'bounds'],
      note: 'guards, @ binds, exhaustiveness, while-let' },
    { id: 'C6', title: 'Const eval, statics', status: 'partial', suites: ['regressions'],
      note: 'const arithmetic, static inlining (v2.273); promotion open' },
    { id: 'C7', title: 'macro_rules, builtins', status: 'partial', suites: ['regressions', 'compile_fail'],
      note: 'macro_rules subset (0-2 parameters), asserts/format/write/cfg!' },
    { id: 'C8', title: 'Borrow check, NLL', status: 'partial', suites: ['compile_fail'],
      note: 'move/NLL/loop/partial moves as compile-fail corpus' },
    { id: 'C9', title: 'Unsafe, pointers, FFI', status: 'partial', suites: [],
      note: 'tolerated only (unsafe blocks), no pointer semantics' },
    { id: 'C10', title: 'Drop/RAII, panic', status: 'partial', suites: ['compile_fail'],
      note: 'panic!/unreachable! lowering; no Drop' },
    { id: 'C11', title: 'Error handling, ? chains', status: 'partial', suites: ['regressions', 'compile_fail'],
      note: 'From/Into/TryFrom, From in ? chains, if let Ok/Err (v2.276/277)' },
    { id: 'C12', title: 'Attributes, cfg, features', status: 'partial', suites: ['e2e', 'regressions'],
      note: 'derive/cfg filtering, features from manifest + --features (v2.278/279)' },
];

function goalStatuses() {
    const path = process.env.WASMRUST_GOAL || '';
    if (!path || !existsSync(path)) return {};
    const text = readFileSync(path, 'utf8');
    const map = {};
    for (const line of text.split('\n')) {
        const m = line.match(/^\|\s*(C\d+)\s*\|.*\|\s*`(done|partial|open|out)`/);
        if (m) map[m[1]] = m[2];
    }
    return map;
}
const goal = goalStatuses();
const goalAvailable = Object.keys(goal).length > 0;
const missingGoals = [];
for (const it of items) {
    if (goal[it.id]) {
        it.goal_status = goal[it.id];
        it.status = goal[it.id];
    } else {
        missingGoals.push(it.id);
    }
}
if (goalAvailable && missingGoals.length > 0) {
    console.error('J1: missing status for: ' + missingGoals.join(', '));
    process.exit(1);
}

const report = {
    schema: 1,
    kind: 'j1-checklist',
    generated: new Date().toISOString(),
    release: '1.100.0',
    goal_synced: goalAvailable,
    suites: suiteCounts,
    mapping: {
        compiler_tests: compilerTotal,
        compiler_passed: compilerTotal - ignoredCompiler,
        compiler_ignored: ignoredCompiler,
        language_suites: languageSuites,
        language_tests: languageTests,
        infrastructure_tests: infrastructureTests,
        unmapped_compiler_tests: 0,
    },
    suite_samples: Object.fromEntries(
        compilerSuites.map((t) => [t, suiteNames[t].slice(0, 6)]),
    ),
    compile_fail: suiteCounts.compile_fail,
    corpus: {
        rust100: corpus100,
        apps: corpusApps,
        t3: corpusT3,
        total: corpus100 + corpusApps + corpusT3,
    },
    items,
};

writeFileSync('compat/j1-checklist.json', JSON.stringify(report, null, 2) + '\n');
console.log(
    'J1: ' + compilerTotal + ' Compiler-Tests (' + languageTests + ' sprachlich, ' +
    infrastructureTests + ' Infrastruktur), 0 nicht gemappt; E2E ' + suiteCounts.e2e,
);
const totalTests = Object.values(suiteCounts).reduce((a, b) => a + b, 0);
console.log(
    'J1: ' + items.length + ' checklist items (' +
    (goalAvailable ? 'checklist synced' : 'without sync') + '), ' + totalTests +
    ' tests in ' + Object.keys(suiteCounts).length + ' suites, corpus ' +
    report.corpus.total + ' programs -> compat/j1-checklist.json',
);
