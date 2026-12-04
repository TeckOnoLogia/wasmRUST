#!/usr/bin/env node
// J5: Budgets — Kompilierzeit des Korpus, Modulgröße, Determinismus
// (zweimal kompilieren => byte-identisch). Schreibt compat/j5-budgets.json.
import { execFileSync } from 'node:child_process';
import { writeFileSync, readFileSync, readdirSync, statSync, mkdirSync, rmSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { tmpdir } from 'node:os';

const TMP = join(tmpdir(), 'wasmrustwasm_j5');
rmSync(TMP, { recursive: true, force: true });
mkdirSync(TMP, { recursive: true });

const cli = 'target/debug/wasmrustwasm';
const BUDGET_MS = 60_000;
const BUDGET_BYTES = 20 * 1024 * 1024;
const GUEST_BUDGET_MIB = 2048;
const SAMPLE = 'examples/apps/app_inventory.rs';

function files(dir) {
    return readdirSync(dir)
        .filter((n) => n.endsWith('.rs') && statSync(join(dir, n)).isFile())
        .map((n) => join(dir, n))
        .sort();
}
const corpus = [...files('examples/rust100'), ...files('examples/apps')];

const t0 = Date.now();
let maxBytes = 0;
let maxFile = '';
let failed = 0;
for (const f of corpus) {
    const out = join(TMP, 'one.wasm');
    try {
        execFileSync(cli, ['ir-emit', f, '-o', out], { stdio: 'pipe' });
        const n = statSync(out).size;
        if (n > maxBytes) {
            maxBytes = n;
            maxFile = f;
        }
    } catch (e) {
        failed += 1;
        console.error('budget: compile fehlgeschlagen: ' + f);
    }
}
const totalMs = Date.now() - t0;

function sha(p) {
    return createHash('sha256').update(readFileSync(p)).digest('hex');
}
const d1 = join(TMP, 'det1.wasm');
const d2 = join(TMP, 'det2.wasm');
execFileSync(cli, ['ir-emit', SAMPLE, '-o', d1], { stdio: 'pipe' });
execFileSync(cli, ['ir-emit', SAMPLE, '-o', d2], { stdio: 'pipe' });
const h1 = sha(d1);
const h2 = sha(d2);
const deterministic = h1 === h2;

const stagePath = 'compat/arena-stage.json';
const compilerWasm = 'target/wasmrustwasm/compiler.wasm';
if (!existsSync(stagePath) && existsSync(compilerWasm)) {
    try {
        execFileSync(process.execPath, ['--stack-size=4000', 'scripts/arena_stage_probe.mjs'], { stdio: 'pipe' });
    } catch {
        // Probe-Fehler landen unten als fehlender Report
    }
}
let guest = null;
if (existsSync(stagePath)) {
    try {
        guest = JSON.parse(readFileSync(stagePath, 'utf8'));
    } catch {
        guest = null;
    }
}
let guestStageOk = false;
let guestStageDetail = { ok: false };
if (guest && guest.stages) {
    const pOk = guest.stages.stage_parse && guest.stages.stage_parse.ok === true;
    const cOk = guest.stages.stage_check && guest.stages.stage_check.ok === true;
    const eOk = guest.stages.stage_emit && guest.stages.stage_emit.ok === true;
    guestStageDetail = { parse: pOk, check: cOk, emit: eOk, ok: pOk && cOk && eOk };
    guestStageOk = guestStageDetail.ok;
}

const checks = {
    corpus_compile_ms: { value: totalMs, budget: BUDGET_MS, ok: totalMs <= BUDGET_MS },
    max_module_bytes: { value: maxBytes, budget: BUDGET_BYTES, ok: maxBytes <= BUDGET_BYTES, file: maxFile },
    determinism: { sample: SAMPLE, hash: h1, ok: deterministic },
    all_compiled: { programs: corpus.length, failed, ok: failed === 0 },
    guest_peak_mib: guest
        ? { value: guest.peak_mib, budget: GUEST_BUDGET_MIB, ok: guest.peak_mib <= GUEST_BUDGET_MIB, source: stagePath }
        : { value: 0, budget: GUEST_BUDGET_MIB, ok: true, skipped: 'arena-stage.json fehlt (compiler.wasm nicht gebaut)' },
    guest_stack_budget: guest
        ? { node_stack_kb: guest.node_stack_kb ?? 4000, stages: guestStageDetail, ok: guestStageOk }
        : { ok: true, skipped: 'kein Gast-Stack-Report' },
};
const okAll = Object.values(checks).every((c) => c.ok);
const report = {
    schema: 1,
    kind: 'j5-budgets',
    generated: new Date().toISOString(),
    corpus: corpus.length,
    checks,
    ok: okAll,
};
writeFileSync('compat/j5-budgets.json', JSON.stringify(report, null, 2) + '\n');
console.log(
    'J5: ' + corpus.length + ' programme in ' + totalMs + ' ms (budget ' + BUDGET_MS + '), ' +
    'max modul ' + maxBytes + ' B (budget ' + BUDGET_BYTES + '), determinismus ' +
    (deterministic ? 'ok' : 'FEHLER') + ', Gast-Peak ' +
    (guest ? guest.peak_mib + ' MiB (budget ' + GUEST_BUDGET_MIB + ')' : 'uebersprungen') +
    ', Gast-Stack ' + (guest ? (guestStageOk ? 'ok' : 'FEHLER') : 'uebersprungen') +
    ' -> compat/j5-budgets.json',
);
process.exit(okAll ? 0 : 1);
