#!/usr/bin/env node
// I3: Fuzz-Smoke — deterministische Mutationen aus Korpusfragmenten.
// Stufe 1: `check` (Parse/Typecheck), Stufe 2: `ir-emit` (IR/Emit) fuer
// check-ok-Faelle. Budget: 0 Panics, 0 Timeouts, 0 Crashes (Signal).
// Fehlerfaelle werden zeilenweise minimiert und als Repro gespeichert.
// Ergebnis: compat/i3-fuzz.json
import { spawnSync } from 'node:child_process';
import { writeFileSync, readFileSync, readdirSync, statSync, mkdirSync, rmSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';

const TMP = join(tmpdir(), 'wasmrustwasm_i3');
rmSync(TMP, { recursive: true, force: true });
mkdirSync(TMP, { recursive: true });

const cli = 'target/debug/wasmrustwasm';
const TIMEOUT_MS = 10_000;
const CASES = 180;

function files(dir) {
    return readdirSync(dir)
        .filter((n) => n.endsWith('.rs') && statSync(join(dir, n)).isFile())
        .map((n) => ({ name: n.replace(/\.rs$/, ''), text: readFileSync(join(dir, n), 'utf8') }))
        .sort((a, b) => (a.name < b.name ? -1 : 1));
}
const corpus = [...files('examples/rust100'), ...files('examples/apps')];

let state = 0xc0ffee;
function rnd() {
    state = (state * 1664525 + 1013904223) >>> 0;
    return state;
}
function pick(n) {
    return rnd() % n;
}

const noise = ['{', '}', '(', ')', ';', ',', '"', '<', '>', '&', '|', '?', '!'];
const keywords = [
    'let x: i32 = ;',
    'fn',
    'match',
    'impl',
    'if {',
    'while',
    '-> ',
    '::<',
    '#[cfg(',
    'let bad: i32 = "nope";',
    '1.unknown_method()',
];

function mutate(text) {
    const lines = text.split('\n');
    const kind = pick(10);
    if (kind === 0 && lines.length > 2) {
        lines.splice(pick(lines.length), 1);
        return { kind: 'delete-line', text: lines.join('\n') };
    }
    if (kind === 1 && lines.length > 1) {
        const i = pick(lines.length);
        lines.splice(i, 0, lines[i]);
        return { kind: 'duplicate-line', text: lines.join('\n') };
    }
    if (kind === 2 && text.length > 2) {
        const i = pick(text.length);
        return {
            kind: 'replace-char',
            text: text.slice(0, i) + noise[pick(noise.length)] + text.slice(i + 1),
        };
    }
    if (kind === 3 && text.length > 2) {
        return { kind: 'truncate', text: text.slice(0, pick(text.length)) };
    }
    if (kind === 4) {
        const i = pick(lines.length);
        lines.splice(i, 0, keywords[pick(keywords.length)]);
        return { kind: 'insert-token', text: lines.join('\n') };
    }
    if (kind === 5) {
        return {
            kind: 'type-mismatch',
            text: text.replace(/i32/g, pick(2) === 0 ? 'String' : 'bool'),
        };
    }
    if (kind === 6) {
        return {
            kind: 'unknown-method',
            text: text.replace(/\n/, '\nlet bad = 1.unknown_method();\n'),
        };
    }
    if (kind === 7 && lines.length > 1) {
        const i = pick(lines.length);
        lines.splice(i, 0, lines[i], lines[(i + 1) % lines.length]);
        return { kind: 'duplicate-block', text: lines.join('\n') };
    }
    if (kind === 8) {
        return { kind: 'unbalanced-brace', text: text + '\n{\n' };
    }
    if (text.length > 3) {
        const i = pick(text.length);
        const j = pick(text.length);
        const a = text.split('');
        const t = a[i];
        a[i] = a[j];
        a[j] = t;
        return { kind: 'swap-bytes', text: a.join('') };
    }
    return { kind: 'identity', text };
}

function runCli(args) {
    return spawnSync(cli, args, { encoding: 'utf8', timeout: TIMEOUT_MS });
}

function classify(r) {
    if (r.error && String(r.error).includes('ETIMEDOUT')) return 'timeout';
    if (r.signal) return 'crash';
    const out = (r.stderr ?? '') + (r.stdout ?? '');
    if (out.includes('panicked at')) return 'panic';
    if (r.status === 0) return 'ok';
    return 'error';
}

function failureStatus(status) {
    return status === 'panic' || status === 'timeout' || status === 'crash';
}

function minimizeSource(text, stage, wanted, maxSteps) {
    let cur = text;
    let steps = 0;
    let changed = true;
    while (changed && steps < maxSteps) {
        changed = false;
        const lines = cur.split('\n');
        for (let i = 0; i < lines.length && steps < maxSteps; i++) {
            const cand = lines.slice(0, i).concat(lines.slice(i + 1)).join('\n');
            if (cand === cur) continue;
            const p = join(TMP, 'min_probe.rs');
            writeFileSync(p, cand);
            const st = stage === 'check' ? classify(runCli(['check', p])) : classify(runCli(['ir-emit', p, '-o', join(TMP, 'min_probe.wasm')]));
            if (st === wanted) {
                cur = cand;
                steps += 1;
                changed = true;
                break;
            }
            steps += 1;
        }
    }
    return { text: cur, steps };
}

function minimizerSelfTest() {
    const probe = (s) => s.split('\n').includes('PANIC');
    let cur = 'a\nPANIC\nb\nc';
    let steps = 0;
    let changed = true;
    while (changed && steps < 20) {
        changed = false;
        const lines = cur.split('\n');
        for (let i = 0; i < lines.length && steps < 20; i++) {
            const cand = lines.slice(0, i).concat(lines.slice(i + 1)).join('\n');
            if (probe(cand)) {
                cur = cand;
                steps += 1;
                changed = true;
                break;
            }
            steps += 1;
        }
    }
    return cur === 'PANIC' && steps > 0;
}

mkdirSync('compat/i3-fuzz-findings', { recursive: true });
const selfTest = minimizerSelfTest();

const results = [];
const kinds = {};
const counts = {
    'check-ok': 0,
    'check-err': 0,
    'emit-ok': 0,
    'emit-err': 0,
    panics: 0,
    timeouts: 0,
    crashes: 0,
};
let repros = 0;
const t0 = Date.now();
for (let i = 0; i < CASES; i++) {
    const base = corpus[pick(corpus.length)];
    const m = mutate(base.text);
    kinds[m.kind] = (kinds[m.kind] ?? 0) + 1;
    const src = join(TMP, 'case_' + i + '.rs');
    const out = join(TMP, 'case_' + i + '.wasm');
    writeFileSync(src, m.text);

    const chk = runCli(['check', src]);
    const cst = classify(chk);
    let stage = 'check';
    let status = cst;
    if (cst === 'ok') {
        counts['check-ok'] += 1;
        const em = runCli(['ir-emit', src, '-o', out]);
        const est = classify(em);
        stage = 'emit';
        status = est;
        if (est === 'ok') counts['emit-ok'] += 1;
        else if (est === 'error') counts['emit-err'] += 1;
    } else if (cst === 'error') {
        counts['check-err'] += 1;
    }
    if (status === 'panic') counts.panics += 1;
    if (status === 'timeout') counts.timeouts += 1;
    if (status === 'crash') counts.crashes += 1;

    if (failureStatus(status)) {
        const min = minimizeSource(m.text, stage, status, 40);
        const name = 'case_' + i + '_' + stage + '_' + status + '.rs';
        writeFileSync(join('compat/i3-fuzz-findings', name), min.text);
        repros += 1;
        const stderr = (chk.stderr ?? '') + (chk.stdout ?? '');
        results.push({
            case: i,
            base: base.name,
            mutation: m.kind,
            stage,
            status,
            repro: 'compat/i3-fuzz-findings/' + name,
            original_bytes: m.text.length,
            minimized_bytes: min.text.length,
            minimize_steps: min.steps,
            stderr: stderr.replace(/\s+/g, ' ').slice(0, 300),
        });
    }
}
const totalMs = Date.now() - t0;
const bad = counts.panics + counts.timeouts + counts.crashes;
const report = {
    schema: 1,
    kind: 'i3-fuzz',
    generated: new Date().toISOString(),
    seed: '0xc0ffee',
    corpus: corpus.length,
    cases: CASES,
    timeout_ms: TIMEOUT_MS,
    stages: ['check', 'ir-emit'],
    mutations: kinds,
    counts,
    minimizer: {
        enabled: true,
        selftest: selfTest,
        repros,
        dir: 'compat/i3-fuzz-findings',
    },
    total_ms: totalMs,
    failures: results,
    ok: bad === 0 && selfTest,
};
writeFileSync('compat/i3-fuzz.json', JSON.stringify(report, null, 2) + '\n');
console.log(
    'I3: ' + CASES + ' cases (' + corpus.length + ' sources) in ' + totalMs + ' ms, ' +
    'check-ok=' + counts['check-ok'] + ' check-err=' + counts['check-err'] +
    ' emit-ok=' + counts['emit-ok'] + ' emit-err=' + counts['emit-err'] +
    ' panics=' + counts.panics + ' timeouts=' + counts.timeouts +
    ' crashes=' + counts.crashes + ' minimizer=' + (selfTest ? 'ok' : 'FAIL') +
    ' -> compat/i3-fuzz.json',
);
process.exit(report.ok ? 0 : 1);
