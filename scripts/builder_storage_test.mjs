#!/usr/bin/env node
// Regression fuer H5/H6: lokale Projektversionen (versions.mjs) und opt-in
// Diagnose (telemetry.mjs). Kein Browser, kein Netz; prueft Grenzen, PII-Filter
// und dass beide Module keine Netzwerk-APIs verwenden.
import { readFileSync, writeFileSync } from 'node:fs';

const args = process.argv.slice(2);
const outIdx = args.indexOf('--out');
const outPath = outIdx >= 0 && outIdx + 1 < args.length ? args[outIdx + 1] : null;

class MemStorage {
    constructor() {
        this.map = new Map();
    }
    getItem(key) {
        return this.map.has(key) ? this.map.get(key) : null;
    }
    setItem(key, value) {
        this.map.set(String(key), String(value));
    }
    removeItem(key) {
        this.map.delete(key);
    }
    clear() {
        this.map.clear();
    }
    key(i) {
        return [...this.map.keys()][i] ?? null;
    }
    get length() {
        return this.map.size;
    }
}

globalThis.localStorage = new MemStorage();

const V = await import('../examples/builder_web/versions.mjs');
const T = await import('../examples/builder_web/telemetry.mjs');

let failed = 0;
const results = [];
function ok(name, cond, detail) {
    const pass = !!cond;
    results.push({ name, ok: pass, ...(detail === undefined ? {} : { detail: String(detail) }) });
    if (pass) {
        console.log('ok   ' + name);
    } else {
        failed++;
        console.log('FAIL ' + name + (detail === undefined ? '' : ' (' + detail + ')'));
    }
}

// --- H5: lokale Versionen -------------------------------------------------
ok('versions: empty', V.listVersions().length === 0);
V.clearVersions();

const unsafe = V.saveVersion({
    name: 'sicher',
    active: 'src/lib.rs',
    files: {
        'src/lib.rs': 'fn a() {}',
        '../evil.rs': 'x',
        '/abs.rs': 'x',
        'src\\win.rs': 'x',
    },
});
const unsafeList = V.listVersions();
ok(
    'versions: path filter',
    unsafeList.length === 1 &&
        Object.keys(unsafeList[0].files).length === 1 &&
        unsafeList[0].files['src/lib.rs'] === 'fn a() {}',
    JSON.stringify(unsafeList[0] && unsafeList[0].files)
);
ok('versions: name/active', unsafe.name === 'sicher' && unsafe.active === 'src/lib.rs');

let last = null;
for (let i = 0; i < 10; i++) {
    last = V.saveVersion({ name: 'v' + i, files: { 'src/lib.rs': 'fn v' + i + '() {}' } });
}
const capped = V.listVersions();
ok('versions: max 8', capped.length === 8, String(capped.length));
ok('versions: newest first', capped[0].id === last.id);
ok(
    'versions: get',
    !!V.getVersion(last.id) && V.getVersion(last.id).files['src/lib.rs'] === 'fn v9() {}'
);
ok('versions: unknown id', V.getVersion('fehlt') === null);

const exportedText = V.exportVersions();
const exported = JSON.parse(exportedText);
ok(
    'versions: export',
    exported.schema === 1 && exported.kind === 'wasmrust-builder-versions' && Array.isArray(exported.versions) && exported.versions.length === 8
);
V.clearVersions();
const imported = V.importVersions(exportedText);
ok(
    'versions: import',
    imported.ok === true && imported.count === 8 && V.listVersions().length === 8 && V.listVersions()[0].files['src/lib.rs'] === 'fn v9() {}'
);
ok(
    'versions: import reject',
    V.importVersions('{"kind":"falsch"}').ok === false && V.importVersions('kein json').ok === false && V.listVersions().length === 8
);

V.deleteVersion(last.id);
ok('versions: delete', V.listVersions().length === 7 && V.getVersion(last.id) === null);
V.clearVersions();
ok('versions: clear', V.listVersions().length === 0);

// --- H6: opt-in Diagnose --------------------------------------------------
ok('telemetry: off by default', T.telemetryEnabled() === false);
ok('telemetry: off writes nothing', T.recordEvent('build-start', { inputBytes: 12 }) === null && T.listEvents().length === 0);
ok('telemetry: no storage', (() => {
    const saved = globalThis.localStorage;
    globalThis.localStorage = undefined;
    const off = T.telemetryEnabled() === false && T.setTelemetryEnabled(true) === false;
    globalThis.localStorage = saved;
    return off;
})());
ok('telemetry: enable', T.setTelemetryEnabled(true) === true && T.telemetryEnabled() === true);

T.recordEvent('session-start');
const done = T.recordEvent('build-done', {
    ms: 12.6,
    inputBytes: 34,
    wasmBytes: 56,
    initialBytes: 64 * 1024 * 1024,
    peakBytes: 64 * 1024 * 1024,
    errorLen: 3,
    phase: 'compile',
    source: 'fn geheim() {}',
    url: 'https://example.invalid/x',
    name: 'privat',
    error: 'fehlertext',
    errorText: 'fehlertext',
});
const allowed = new Set(['t', 'kind', 'ms', 'inputBytes', 'wasmBytes', 'initialBytes', 'peakBytes', 'errorLen', 'phase']);
ok(
    'telemetry: allowlist only',
    !!done && Object.keys(done).every((k) => allowed.has(k)) && done.ms === 13,
    done ? Object.keys(done).join(',') : 'null'
);
ok(
    'telemetry: no PII',
    !!done &&
        done.source === undefined &&
        done.url === undefined &&
        done.name === undefined &&
        done.error === undefined &&
        done.errorText === undefined
);
const badPhase = T.recordEvent('build-done', { phase: 'download', ms: 1 });
ok('telemetry: phase allowlist', !!badPhase && badPhase.phase === undefined);
const before = T.listEvents().length;
ok('telemetry: unknown type', T.recordEvent('pii', { ms: 1 }) === null && T.listEvents().length === before);

for (let i = 0; i < 60; i++) T.recordEvent('build-start', { inputBytes: i });
ok('telemetry: ring buffer 50', T.listEvents().length === 50, String(T.listEvents().length));
const evs = T.listEvents();
ok(
    'telemetry: timestamps',
    evs.every((e) => typeof e.t === 'string' && !Number.isNaN(Date.parse(e.t))) &&
        evs.every((e) => typeof e.kind === 'string')
);
const tExport = JSON.parse(T.exportEvents());
ok(
    'telemetry: export',
    tExport.schema === 1 && tExport.kind === 'wasmrust-builder-telemetry' && tExport.enabled === true && tExport.events.length === 50
);
T.recordEvent('build-error', {
    phase: 'compile',
    errorLen: 7,
    source: 'fn geheim() {}',
    url: 'https://example.invalid/x',
    name: 'privat',
    errorText: 'fehlertext',
});
const er = JSON.parse(T.exportErrorReport());
ok(
    'telemetry: error report',
    er.schema === 1 && er.kind === 'wasmrust-builder-error-report' && er.enabled === true && er.events.length === 1 && er.events[0].kind === 'build-error'
);
ok(
    'telemetry: error report no PII',
    !!er.events[0] &&
        er.events[0].source === undefined &&
        er.events[0].url === undefined &&
        er.events[0].name === undefined &&
        er.events[0].errorText === undefined
);
T.clearEvents();
ok('telemetry: clear', T.listEvents().length === 0);
T.setTelemetryEnabled(false);
ok('telemetry: off again', T.telemetryEnabled() === false);
T.setTelemetryEnabled(true);
T.recordEvent('build-start', { inputBytes: 1 });
ok(
    'telemetry: clear all data',
    T.clearTelemetryData() === true && T.telemetryEnabled() === false && T.listEvents().length === 0
);
ok('telemetry: clear all data no storage', (() => {
    const saved = globalThis.localStorage;
    globalThis.localStorage = undefined;
    const r = T.clearTelemetryData() === false;
    globalThis.localStorage = saved;
    return r;
})());

// --- keine externen Dienste ----------------------------------------------
const sources = ['examples/builder_web/versions.mjs', 'examples/builder_web/telemetry.mjs'].map((p) =>
    readFileSync(p, 'utf8')
);
const network = /\bfetch\s*\(|XMLHttpRequest|WebSocket|sendBeacon|EventSource|https?:\/\//;
ok(
    'module: no network APIs',
    sources.every((s) => !network.test(s)),
    sources.map((s) => (network.test(s) ? 'hit' : 'clean')).join(',')
);

if (outPath) {
    writeFileSync(
        outPath,
        JSON.stringify(
            {
                schema: 1,
                kind: 'builder-storage',
                generated: new Date().toISOString(),
                checks: results,
                ok: failed === 0,
            },
            null,
            2
        ) + '\n'
    );
}
console.log('builder-storage: ' + (failed === 0 ? 'OK' : failed + ' failures'));
process.exit(failed === 0 ? 0 : 1);
