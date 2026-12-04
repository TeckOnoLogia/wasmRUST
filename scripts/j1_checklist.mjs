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

const compilerSuites = ['iterators', 'collections', 'format', 'patterns', 'traits', 'regressions', 'compile_fail'];
const suiteCounts = {};
const suiteNames = {};
for (const t of compilerSuites) {
    const names = listTests('compiler', t);
    suiteCounts[t] = names.length;
    suiteNames[t] = names;
}
const e2eNames = listTests('wasmrustwasm', 'e2e');
suiteCounts.e2e = e2eNames.length;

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
    { id: 'C1', title: 'Module, Pfade, Privacy', status: 'partial', suites: ['e2e', 'regressions'],
      note: 'Marker/Mangling/pub-Privacy/use-as (e2e), 3-Dateien-Projekte' },
    { id: 'C2', title: 'Generics, Monomorphisierung', status: 'partial', suites: ['regressions', 'iterators'],
      note: 'generische Fn/Struct/Enum/Methoden, Vec<T>/Option<T>; Const-Generics offen' },
    { id: 'C3', title: 'Traits, Derives, Display/Debug', status: 'partial', suites: ['traits', 'format'],
      note: 'impl for, Bounds-Teilmenge, Display/Debug-Subset, {:#}/{:#?}' },
    { id: 'C4', title: 'Closures, Iteratoren', status: 'partial', suites: ['iterators'],
      note: 'map/filter/fold/sum/zip/min/max, take/skip' },
    { id: 'C5', title: 'Pattern, Enums, Exhaustiveness', status: 'partial', suites: ['patterns'],
      note: 'Guards, @-Binds, Exhaustiveness, while-let' },
    { id: 'C6', title: 'Const-Eval, Statics', status: 'partial', suites: ['regressions'],
      note: 'const-Arithmetik, static-Inline (v2.273); Promotion offen' },
    { id: 'C7', title: 'macro_rules, Builtins', status: 'partial', suites: ['regressions', 'compile_fail'],
      note: 'macros_rules-Subset (0-2 Parameter), asserts/format/write/cfg!' },
    { id: 'C8', title: 'Borrow-Check, NLL', status: 'partial', suites: ['compile_fail'],
      note: 'Move/NLL/Loop/Teil-Moves als Compile-Fail-Korpus' },
    { id: 'C9', title: 'Unsafe, Pointer, FFI', status: 'partial', suites: [],
      note: 'nur toleriert (unsafe-Blöcke), keine Pointer-Semantik' },
    { id: 'C10', title: 'Drop/RAII, Panic', status: 'partial', suites: ['compile_fail'],
      note: 'panic!/unreachable!-Lowering; kein Drop' },
    { id: 'C11', title: 'Fehlerbehandlung, ?-Ketten', status: 'partial', suites: ['regressions', 'compile_fail'],
      note: 'From/Into/TryFrom, From in ?-Ketten, if let Ok/Err (v2.276/277)' },
    { id: 'C12', title: 'Attribute, cfg, Features', status: 'partial', suites: ['e2e', 'regressions'],
      note: 'derive/cfg-Filter, features aus Manifest + --features (v2.278/279)' },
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
    console.error('J1: Status fehlt fuer: ' + missingGoals.join(', '));
    process.exit(1);
}

const report = {
    schema: 1,
    kind: 'j1-checklist',
    generated: new Date().toISOString(),
    release: '1.100.0',
    goal_synced: goalAvailable,
    suites: suiteCounts,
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
const totalTests = Object.values(suiteCounts).reduce((a, b) => a + b, 0);
console.log(
    'J1: ' + items.length + ' checklisten-items (' +
    (goalAvailable ? 'Checkliste synchron' : 'ohne Sync') + '), ' + totalTests +
    ' tests in ' + Object.keys(suiteCounts).length + ' suiten, korpus ' +
    report.corpus.total + ' programme -> compat/j1-checklist.json',
);
