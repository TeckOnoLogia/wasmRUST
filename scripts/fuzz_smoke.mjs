#!/usr/bin/env node
// I3: Fuzz-Smoke — deterministische Mutationen aus Korpusfragmenten, jeder
// Fall wird durch den CLI-Compiler geschickt. Budget: 0 Panics, 0 Timeouts,
// 0 Crashes (Absturz/Signal). Ergebnis: compat/i3-fuzz.json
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
const keywords = ['let x: i32 = ;', 'fn', 'match', 'impl', 'if {', 'while', '-> ', '::<', '#[cfg('];

function mutate(text) {
    const lines = text.split('\n');
    const kind = pick(6);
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

const results = [];
const kinds = {};
let compileOk = 0;
let compileErr = 0;
let panics = 0;
let timeouts = 0;
let crashes = 0;
const t0 = Date.now();
for (let i = 0; i < CASES; i++) {
    const base = corpus[pick(corpus.length)];
    const m = mutate(base.text);
    kinds[m.kind] = (kinds[m.kind] ?? 0) + 1;
    const src = join(TMP, 'case_' + i + '.rs');
    const out = join(TMP, 'case_' + i + '.wasm');
    writeFileSync(src, m.text);
    const r = spawnSync(cli, ['ir-emit', src, '-o', out], {
        encoding: 'utf8',
        timeout: TIMEOUT_MS,
    });
    const stderr = (r.stderr ?? '') + (r.stdout ?? '');
    let status = 'ok';
    if (r.error && String(r.error).includes('ETIMEDOUT')) {
        status = 'timeout';
        timeouts += 1;
    } else if (r.signal) {
        status = 'crash';
        crashes += 1;
    } else if (stderr.includes('panicked at')) {
        status = 'panic';
        panics += 1;
    } else if (r.status === 0) {
        status = 'compile-ok';
        compileOk += 1;
    } else {
        status = 'compile-err';
        compileErr += 1;
    }
    if (status !== 'compile-ok' && status !== 'compile-err') {
        results.push({
            case: i,
            base: base.name,
            mutation: m.kind,
            status,
            stderr: stderr.replace(/\s+/g, ' ').slice(0, 300),
        });
    }
}
const totalMs = Date.now() - t0;
const bad = panics + timeouts + crashes;
const report = {
    schema: 1,
    kind: 'i3-fuzz',
    generated: new Date().toISOString(),
    seed: '0xc0ffee',
    corpus: corpus.length,
    cases: CASES,
    timeout_ms: TIMEOUT_MS,
    mutations: kinds,
    counts: {
        'compile-ok': compileOk,
        'compile-err': compileErr,
        panics,
        timeouts,
        crashes,
    },
    total_ms: totalMs,
    failures: results,
    ok: bad === 0,
};
writeFileSync('compat/i3-fuzz.json', JSON.stringify(report, null, 2) + '\n');
console.log(
    'I3: ' + CASES + ' cases (' + corpus.length + ' sources) in ' + totalMs + ' ms, ' +
    'ok=' + compileOk + ' err=' + compileErr + ' panics=' + panics + ' timeouts=' +
    timeouts + ' crashes=' + crashes + ' -> compat/i3-fuzz.json',
);
process.exit(bad === 0 ? 0 : 1);
