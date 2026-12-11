import { zipStore, unzipStore } from './zip.mjs';
import { opfsAvailable, saveProject, loadProject, deleteProject } from './opfs.mjs';
import {
    telemetryEnabled,
    setTelemetryEnabled,
    recordEvent,
    listEvents,
    clearEvents,
    exportEvents,
    exportErrorReport,
    clearTelemetryData,
} from './telemetry.mjs';
import {
    listVersions,
    saveVersion,
    getVersion,
    deleteVersion,
    clearVersions,
    exportVersions,
} from './versions.mjs';

const $ = (id) => document.getElementById(id);
const enc = new TextEncoder();
const dec = new TextDecoder();
const qp = new URLSearchParams(location.search);

const DEFAULT_PROJECT = {
    'src/lib.rs':
        'pub fn double(x: i32) -> i32 { x * 2 }\n\n' +
        '#[no_mangle]\n' +
        'pub extern "C" fn run(n: i32) -> i32 { double(n) + 1 }\n',
};

const state = {
    name: 'demo',
    files: { ...DEFAULT_PROJECT },
    active: 'src/lib.rs',
    compilerBytes: null,
    compilerLabel: '',
    runnerUsed: '',
    runnerUrls: qp.get('runner')
        ? [new URL(qp.get('runner'), location.href).href]
        : [
              new URL('../../dist/wasmrust.js', import.meta.url).href,
              new URL('../dist/wasmrust.js', import.meta.url).href,
              new URL('./dist/wasmrust.js', import.meta.url).href,
              new URL('./wasmrust.js', import.meta.url).href,
              new URL('../../scripts/rust_runner.mjs', import.meta.url).href,
              new URL('../scripts/rust_runner.mjs', import.meta.url).href,
              new URL('./rust_runner.mjs', import.meta.url).href,
          ],
    worker: null,
    workerSeq: 0,
    current: null,
    last: null,
    buildSeq: 0,
    persistTimer: 0,
    persistBusy: false,
    storageMode: 'local',
    swReady: false,
    swReg: null,
    updateReady: false,
};

const els = {
    name: $('name'),
    build: $('build'),
    cancel: $('cancel'),
    status: $('status'),
    storage: $('storage'),
    update: $('update'),
    reload: $('reload'),
    progress: $('progress'),
    error: $('error'),
    dlzip: $('dlzip'),
    reset: $('reset'),
    compiler: $('compiler'),
    compilerFile: $('compilerFile'),
    files: $('files'),
    newfile: $('newfile'),
    addfile: $('addfile'),
    importZip: $('import'),
    exportZip: $('export'),
    editor: $('editor'),
    log: $('log'),
    stats: $('stats'),
    n: $('n'),
    run: $('run'),
    runout: $('runout'),
    dlwasm: $('dlwasm'),
    dlloader: $('dlloader'),
    savever: $('savever'),
    versions: $('versions'),
    restorever: $('restorever'),
    delver: $('delver'),
    exportver: $('exportver'),
    verstatus: $('verstatus'),
    telemetry: $('telemetry'),
    telemetryExport: $('telemetryExport'),
    telemetryErrorExport: $('telemetryErrorExport'),
    telemetryClear: $('telemetryClear'),
    telemetryClearAll: $('telemetryClearAll'),
    telemetryStatus: $('telemetryStatus'),
};

function setStatus(text) {
    els.status.textContent = text;
}

function log(text) {
    els.log.textContent += text + '\n';
}

function storageKey() {
    return 'wasmrust.builder.v1';
}

function snapshot() {
    return { name: state.name, files: { ...state.files }, active: state.active };
}

function downloadText(filename, text, type) {
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([text], { type: type || 'application/json' }));
    a.download = filename;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

function renderVersions() {
    if (!els.versions) return;
    const versions = listVersions();
    els.versions.textContent = '';
    if (versions.length === 0) {
        const o = document.createElement('option');
        o.value = '';
        o.textContent = 'keine Versionen';
        els.versions.appendChild(o);
        if (els.verstatus) els.verstatus.textContent = 'keine Versionen (max. 8, lokal)';
        return;
    }
    for (const v of versions) {
        const o = document.createElement('option');
        o.value = v.id;
        o.textContent = (v.at || '').replace('T', ' ').slice(0, 19) + ' · ' + v.name;
        els.versions.appendChild(o);
    }
    if (els.verstatus) els.verstatus.textContent = versions.length + ' Version(en) lokal';
}

function applyVersion(v) {
    if (!v) return false;
    state.name = String(v.name || 'demo');
    state.files = { ...v.files };
    state.active =
        state.files[v.active] !== undefined
            ? String(v.active)
            : Object.keys(state.files).sort()[0] || 'src/lib.rs';
    els.name.value = state.name;
    els.editor.value = state.files[state.active] || '';
    renderFiles();
    persistSoon();
    return true;
}

function renderTelemetry() {
    const on = telemetryEnabled();
    if (els.telemetry) els.telemetry.checked = on;
    if (els.telemetryStatus) {
        els.telemetryStatus.textContent = on
            ? 'an · ' + listEvents().length + ' Ereignis(se) lokal (keine PII)'
            : 'aus (opt-in, keine PII)';
    }
}

function setStorage(mode) {
    state.storageMode = mode;
    if (els.storage) els.storage.textContent = 'Speicher: ' + mode;
}

function setProgress(v) {
    if (els.progress) els.progress.value = Math.max(0, Math.min(100, v));
}

function clearError() {
    if (!els.error) return;
    els.error.textContent = '';
    els.error.hidden = true;
}

function showError(text) {
    if (!els.error) return;
    els.error.textContent = String(text || 'fehler');
    els.error.hidden = false;
}

async function updateStorageInfo() {
    if (!els.storage) return;
    try {
        if (navigator.storage && navigator.storage.estimate) {
            const e = await navigator.storage.estimate();
            const usage = ((e.usage || 0) / 1048576).toFixed(1);
            const quota = ((e.quota || 0) / 1048576).toFixed(0);
            els.storage.textContent =
                'Speicher: ' + state.storageMode + ' · ' + usage + ' MB / ' + quota + ' MB';
            return;
        }
    } catch {}
    els.storage.textContent = 'Speicher: ' + state.storageMode;
}

async function persistNow() {
    if (state.persistBusy) {
        persistSoon();
        return;
    }
    state.persistBusy = true;
    const snap = snapshot();
    try {
        if (opfsAvailable()) {
            try {
                await saveProject('project', snap.files, { name: snap.name, active: snap.active });
                setStorage('OPFS');
                return;
            } catch (e) {
                log('opfs speichern fehlgeschlagen: ' + String((e && e.message) || e));
            }
        }
        localStorage.setItem(storageKey(), JSON.stringify(snap));
        setStorage('localStorage');
    } catch (e) {
        setStorage('nicht verfuegbar');
        log('speichern fehlgeschlagen: ' + String((e && e.message) || e));
    } finally {
        state.persistBusy = false;
        updateStorageInfo();
    }
}

function persistSoon() {
    clearTimeout(state.persistTimer);
    state.persistTimer = setTimeout(() => {
        persistNow().catch(() => {});
    }, 300);
}

function restoreLocal() {
    try {
        const raw = localStorage.getItem(storageKey());
        if (!raw) return false;
        const o = JSON.parse(raw);
        if (!o || typeof o !== 'object' || !o.files || typeof o.files !== 'object') return false;
        state.name = String(o.name || 'demo');
        state.files = {};
        for (const k of Object.keys(o.files)) state.files[k] = String(o.files[k] ?? '');
        if (Object.keys(state.files).length === 0) return false;
        state.active = state.files[o.active] !== undefined ? String(o.active) : Object.keys(state.files).sort()[0];
        return true;
    } catch {
        return false;
    }
}

async function restoreAll(force) {
    if (qp.get('autotest') === '1' && !force) return false;
    if (opfsAvailable()) {
        try {
            const r = await loadProject('project');
            const files = r && r.files ? r.files : {};
            if (Object.keys(files).length > 0) {
                state.files = files;
                const meta = r.meta || {};
                state.name = String(meta.name || state.name || 'demo');
                state.active =
                    files[meta.active] !== undefined
                        ? String(meta.active)
                        : Object.keys(files).sort()[0];
                setStorage('OPFS');
                return true;
            }
        } catch (e) {
            log('opfs laden fehlgeschlagen: ' + String((e && e.message) || e));
        }
    }
    const ok = restoreLocal();
    if (ok) setStorage('localStorage');
    return ok;
}

function paths() {
    return Object.keys(state.files).sort();
}

function renderFiles() {
    els.files.textContent = '';
    for (const p of paths()) {
        const li = document.createElement('li');
        const b = document.createElement('button');
        b.textContent = p + (p === state.active ? ' *' : '');
        b.addEventListener('click', () => {
            state.files[state.active] = els.editor.value;
            state.active = p;
            els.editor.value = state.files[p] || '';
            renderFiles();
            persistSoon();
        });
        li.appendChild(b);
        if (paths().length > 1) {
            const del = document.createElement('button');
            del.textContent = '×';
            del.title = 'Datei löschen';
            del.addEventListener('click', () => {
                delete state.files[p];
                if (state.active === p) state.active = paths()[0];
                els.editor.value = state.files[state.active] || '';
                renderFiles();
                persistSoon();
            });
            li.appendChild(del);
        }
        els.files.appendChild(li);
    }
}

function concatProject() {
    const list = paths();
    const ordered = [];
    if (list.includes('src/lib.rs')) ordered.push('src/lib.rs');
    for (const p of list) if (p !== 'src/lib.rs') ordered.push(p);
    let out = '';
    for (const p of ordered) {
        for (const line of String(state.files[p] || '').split('\n')) {
            if (/^mod\s+[A-Za-z_][A-Za-z0-9_]*\s*;$/.test(line.trim())) continue;
            out += line + '\n';
        }
    }
    return out;
}

function isWasmBytes(bytes) {
    const head = new Uint8Array(bytes.slice(0, 4));
    return head.length === 4 && head[0] === 0 && head[1] === 0x61 && head[2] === 0x73 && head[3] === 0x6d;
}

async function fetchCompiler() {
    const candidates = qp.get('compiler')
        ? [qp.get('compiler')]
        : [
              new URL('../../dist/compiler.wasm', import.meta.url).href,
              new URL('../dist/compiler.wasm', import.meta.url).href,
              new URL('./dist/compiler.wasm', import.meta.url).href,
              new URL('./compiler.wasm', import.meta.url).href,
              new URL('../../target/wasmrustwasm/compiler.wasm', import.meta.url).href,
              new URL('../../compiler.wasm', import.meta.url).href,
          ];
    let lastErr = null;
    for (const c of candidates) {
        try {
            const url = new URL(c, location.href).href;
            setStatus('lade compiler.wasm …');
            const r = await fetch(url, { cache: 'no-store' });
            if (!r.ok) throw new Error('HTTP ' + r.status);
            const bytes = await r.arrayBuffer();
            if (!isWasmBytes(bytes)) throw new Error('kein wasm (magic fehlt)');
            state.compilerBytes = bytes;
            state.compilerLabel = c + ' (' + (bytes.byteLength / 1048576).toFixed(1) + ' MB)';
            els.compiler.value = c;
            setStatus('compiler bereit: ' + state.compilerLabel);
            log('compiler: ' + state.compilerLabel);
            return;
        } catch (e) {
            lastErr = e;
        }
    }
    state.compilerBytes = null;
    setStatus('compiler.wasm nicht gefunden — URL eintragen oder Datei wählen');
    log('compiler-fehler: ' + String((lastErr && lastErr.message) || lastErr));
    throw lastErr || new Error('compiler.wasm fehlt');
}

function newWorker() {
    if (state.worker) {
        state.worker.terminate();
        state.worker = null;
    }
    state.runnerUsed = '';
    const w = new Worker(new URL('./build_worker.mjs', import.meta.url), { type: 'module' });
    w.onmessage = (ev) => onWorkerMessage(ev.data || {});
    w.onerror = (ev) => {
        onBuildError('worker: ' + String((ev && ev.message) || ev));
    };
    const copy = state.compilerBytes.slice(0);
    w.postMessage(
        { type: 'init', runnerUrls: state.runnerUrls, compilerBytes: copy },
        [copy]
    );
    state.worker = w;
    state.workerSeq += 1;
    return w;
}

function onWorkerMessage(msg) {
    if (!state.current || msg.id !== state.current.id) return;
    if (msg.type === 'progress') {
        setStatus('phase: ' + msg.phase);
        setProgress(msg.phase === 'loading-compiler' ? 15 : msg.phase === 'compiling' ? 55 : 70);
        return;
    }
    if (msg.type === 'ready') {
        state.runnerUsed = String(msg.runnerUrl || '');
        return;
    }
    if (msg.type === 'done') {
        onBuildDone(msg);
        return;
    }
    if (msg.type === 'error') {
        onBuildError(msg.error || 'build fehlgeschlagen');
    }
}

function onBuildError(err) {
    if (!state.current) return;
    const c = state.current;
    state.current = null;
    els.build.disabled = false;
    els.cancel.disabled = true;
    setStatus('fehler');
    setProgress(0);
    showError(err);
    log('fehler: ' + String(err));
    recordEvent(String(err) === 'abgebrochen' ? 'build-cancel' : 'build-error', {
        phase: 'compile',
        errorLen: String(err).length,
    });
    c.reject(new Error(String(err)));
}

async function onBuildDone(msg) {
    const c = state.current;
    state.current = null;
    els.build.disabled = false;
    els.cancel.disabled = true;
    try {
        const wasm = msg.wasm instanceof Uint8Array ? msg.wasm : new Uint8Array(msg.wasm);
        const { instance } = await WebAssembly.instantiate(wasm, {});
        state.last = {
            wasm,
            instance,
            exports: Object.keys(instance.exports).filter((k) => k !== 'memory'),
            compileMs: msg.compileMs,
            inputBytes: msg.inputBytes,
            initialMemoryBytes: msg.initialMemoryBytes,
            peakMemoryBytes: msg.peakMemoryBytes,
            wasmBytes: wasm.byteLength,
        };
        const peakMiB = (msg.peakMemoryBytes / 1048576).toFixed(0);
        const initMiB = (msg.initialMemoryBytes / 1048576).toFixed(0);
        els.stats.textContent =
            'compile ' + Math.round(msg.compileMs) + ' ms · wasm ' + wasm.byteLength +
            ' B · quelle ' + msg.inputBytes + ' B · compiler-memory ' + initMiB + ' → ' +
            peakMiB + ' MiB (peak = high-water, waechst nicht zurueck)';
        log(
            'fertig: ' + wasm.byteLength + ' B wasm, compile ' + Math.round(msg.compileMs) +
            ' ms, exports: ' + state.last.exports.join(', ')
        );
        recordEvent('build-done', {
            ms: msg.compileMs,
            inputBytes: msg.inputBytes,
            wasmBytes: wasm.byteLength,
            initialBytes: msg.initialMemoryBytes,
            peakBytes: msg.peakMemoryBytes,
            phase: 'compile',
        });
        setStatus('fertig');
        els.run.disabled = false;
        const wasmBlob = new Blob([wasm], { type: 'application/wasm' });
        const base = (state.name || 'demo').replace(/[^A-Za-z0-9_.-]/g, '_');
        if (els.dlwasm.href) URL.revokeObjectURL(els.dlwasm.href);
        if (els.dlloader.href) URL.revokeObjectURL(els.dlloader.href);
        els.dlwasm.href = URL.createObjectURL(wasmBlob);
        els.dlwasm.download = base + '.wasm';
        els.dlwasm.hidden = false;
        const loader = loaderSource(base, state.last.exports);
        els.dlloader.href = URL.createObjectURL(new Blob([loader], { type: 'text/javascript' }));
        els.dlloader.download = 'loader.js';
        els.dlloader.hidden = false;
        if (els.dlzip.href) URL.revokeObjectURL(els.dlzip.href);
        const allZip = combinedZip();
        els.dlzip.href = URL.createObjectURL(new Blob([allZip], { type: 'application/zip' }));
        els.dlzip.download = base + '-wasm.zip';
        els.dlzip.hidden = false;
        setProgress(100);
        clearError();
        updateStorageInfo();
        c.resolve(msg);
    } catch (e) {
        onBuildError(String((e && e.message) || e));
        c.reject(e);
        return;
    }
}

function loaderSource(base, exports) {
    return (
        '// wasmRUST loader fuer ' + base + '.wasm — generiert vom Browser-Builder.\n' +
        '// Exports: ' + exports.join(', ') + '\n' +
        'export async function load(url = "./' + base + '.wasm") {\n' +
        '    const resp = await fetch(url, { cache: "no-store" });\n' +
        '    if (!resp.ok) throw new Error("HTTP " + resp.status);\n' +
        '    const bytes = await resp.arrayBuffer();\n' +
        '    const { instance } = await WebAssembly.instantiate(bytes, {});\n' +
        '    return instance.exports;\n' +
        '}\n'
    );
}

function combinedZip() {
    if (!state.last) throw new Error('noch kein build');
    const base = (state.name || 'demo').replace(/[^A-Za-z0-9_.-]/g, '_');
    const readme =
        'wasmRUST — ' + base + '\n\n' +
        '1. loader.js neben ' + base + '.wasm legen.\n' +
        "2. import { load } from './loader.js'; const ex = await load();\n" +
        "3. Exporte aufrufen, z. B. ex.run(5).\n\n" +
        'Der Loader nutzt fetch + WebAssembly.instantiate (same-origin).\n';
    return zipStore([
        { path: base + '.wasm', data: state.last.wasm },
        { path: 'loader.js', data: enc.encode(loaderSource(base, state.last.exports)) },
        { path: 'README.txt', data: enc.encode(readme) },
    ]);
}

function build() {
    if (state.current) return Promise.reject(new Error('build laeuft bereits'));
    if (!state.compilerBytes) return Promise.reject(new Error('compiler.wasm fehlt'));
    state.files[state.active] = els.editor.value;
    const source = concatProject();
    recordEvent('build-start', { inputBytes: enc.encode(source).length, phase: 'compile' });
    const w = state.worker || newWorker();
    const id = ++state.buildSeq;
    els.build.disabled = true;
    els.cancel.disabled = false;
    els.run.disabled = true;
    clearError();
    setProgress(5);
    setStatus('baue …');
    log('build: quelle ' + enc.encode(source).length + ' B, dateien ' + paths().join(', '));
    return new Promise((resolve, reject) => {
        state.current = { id, resolve, reject };
        w.postMessage({ type: 'build', id, source });
    });
}

function cancel() {
    if (!state.current) return;
    state.worker.terminate();
    state.worker = null;
    onBuildError('abgebrochen');
}

function runCurrent(n) {
    if (!state.last || !state.last.instance) throw new Error('noch kein build');
    const f = state.last.instance.exports.run;
    if (typeof f !== 'function') {
        throw new Error("export 'run' fehlt (exports: " + state.last.exports.join(', ') + ')');
    }
    const v = f(n);
    els.runout.textContent = 'run(' + n + ') = ' + v;
    return v;
}

async function importProject(file) {
    const bytes = new Uint8Array(await file.arrayBuffer());
    const entries = unzipStore(bytes);
    const files = {};
    for (const name of Object.keys(entries)) {
        if (!name.endsWith('.rs')) continue;
        files[name] = dec.decode(entries[name]);
    }
    if (Object.keys(files).length === 0) throw new Error('keine .rs-Dateien im ZIP');
    state.files = files;
    state.active = files['src/lib.rs'] !== undefined ? 'src/lib.rs' : Object.keys(files).sort()[0];
    els.editor.value = files[state.active] || '';
    renderFiles();
    persistSoon();
    log('importiert: ' + Object.keys(files).join(', '));
}

function exportProject() {
    state.files[state.active] = els.editor.value;
    const entries = paths().map((p) => ({ path: p, data: enc.encode(state.files[p] || '') }));
    const zip = zipStore(entries);
    const base = (state.name || 'demo').replace(/[^A-Za-z0-9_.-]/g, '_');
    const a = document.createElement('a');
    a.href = URL.createObjectURL(new Blob([zip], { type: 'application/zip' }));
    a.download = base + '-projekt.zip';
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}

async function resetProject() {
    if (qp.get('autotest') !== '1' && !window.confirm('Projekt wirklich zuruecksetzen?')) return;
    try {
        await deleteProject('project');
    } catch {}
    try {
        localStorage.removeItem(storageKey());
    } catch {}
    state.name = 'demo';
    state.files = { ...DEFAULT_PROJECT };
    state.active = 'src/lib.rs';
    els.name.value = 'demo';
    els.editor.value = state.files['src/lib.rs'];
    renderFiles();
    clearError();
    setProgress(0);
    await persistNow();
    setStatus('zurueckgesetzt');
    log('projekt zurueckgesetzt');
}

function addFile() {
    const p = els.newfile.value.trim();
    if (!p) return;
    if (!p.endsWith('.rs')) return log('datei muss .rs enden');
    if (p.startsWith('/') || p.includes('..')) return log('unsicherer pfad: ' + p);
    state.files[state.active] = els.editor.value;
    state.files[p] = '';
    state.active = p;
    els.newfile.value = '';
    els.editor.value = '';
    renderFiles();
    persistSoon();
}

async function setupServiceWorker() {
    if (qp.get('nosw') === '1') return false;
    if (!('serviceWorker' in navigator)) return false;
    try {
        const reg = await navigator.serviceWorker.register('./sw.js');
        state.swReg = reg;
        if (!state.updateReady) {
            reg.addEventListener('updatefound', () => {
                const nw = reg.installing;
                if (!nw) return;
                nw.addEventListener('statechange', () => {
                    if (nw.state === 'installed' && navigator.serviceWorker.controller) {
                        state.updateReady = true;
                        if (els.update) els.update.hidden = false;
                    }
                });
            });
        }
        await navigator.serviceWorker.ready;
        await waitForController(3000);
        const keys = await caches.keys();
        state.swReady = keys.some((k) => k.startsWith('wasmrust-builder-'));
        if (state.swReady) {
            try {
                const cu = els.compiler.value || qp.get('compiler') || '../../target/wasmrustwasm/compiler.wasm';
                await fetch(new URL(cu, location.href).href, { cache: 'reload' });
                window.__BUILDER_OFFLINE_READY__ = true;
            } catch {}
            log('service worker bereit (offline-faehig)');
        }
        return state.swReady;
    } catch (e) {
        log('service worker fehlgeschlagen: ' + String((e && e.message) || e));
        return false;
    }
}

function waitForController(ms) {
    return new Promise((resolve) => {
        if (navigator.serviceWorker.controller) return resolve(true);
        const timer = setTimeout(() => resolve(!!navigator.serviceWorker.controller), ms);
        navigator.serviceWorker.addEventListener(
            'controllerchange',
            () => {
                clearTimeout(timer);
                resolve(true);
            },
            { once: true }
        );
    });
}

async function buildRaw(source) {
    if (!state.compilerBytes) throw new Error('compiler.wasm fehlt');
    const w = state.worker || newWorker();
    const id = ++state.buildSeq;
    return new Promise((resolve, reject) => {
        state.current = { id, resolve, reject };
        w.postMessage({ type: 'build', id, source: String(source) });
    });
}

async function autotestRun() {
    window.__BUILDER__ = { status: 'loading' };
    try {
        const telemetryDefaultOff = !telemetryEnabled();
        clearEvents();
        setTelemetryEnabled(false);
        clearVersions();
        await build();
        const run5 = runCurrent(5);
        const extras = {
            zipOk: false,
            zipAllOk: false,
            loaderOk: false,
            persistOk: false,
            resetOk: false,
            errorOk: false,
            errorTextOk: false,
            recoverOk: false,
            telemetryOk: false,
            versionsOk: false,
            opfs: opfsAvailable(),
            swOk: state.swReady === true,
            storage: state.storageMode,
        };
        const entries = unzipStore(
            zipStore(paths().map((p) => ({ path: p, data: enc.encode(state.files[p] || '') })))
        );
        extras.zipOk = !!entries['src/lib.rs'];
        const loader = state.last ? loaderSource('demo', state.last.exports) : '';
        extras.loaderOk =
            loader.includes('export async function load') &&
            loader.includes('return instance.exports');
        try {
            const all = unzipStore(combinedZip());
            const names = Object.keys(all);
            extras.zipAllOk =
                names.some((n) => n.endsWith('.wasm')) &&
                names.includes('loader.js') &&
                names.includes('README.txt');
        } catch {
            extras.zipAllOk = false;
        }
        await persistNow();
        extras.storage = state.storageMode;
        if (opfsAvailable()) {
            try {
                const r = await loadProject('project');
                extras.persistOk = !!(r.files && r.files['src/lib.rs']);
            } catch {}
        }
        if (!extras.persistOk) {
            try {
                const raw = localStorage.getItem(storageKey());
                const o = raw ? JSON.parse(raw) : null;
                extras.persistOk = !!(o && o.files && o.files['src/lib.rs'] !== undefined);
            } catch {}
        }
        const snap = snapshot();
        try {
            await deleteProject('project');
            localStorage.removeItem(storageKey());
        } catch {}
        const afterReset = await restoreAll(true);
        extras.resetOk = afterReset === false;
        state.files = snap.files;
        state.name = snap.name;
        state.active = snap.active;
        await persistNow();
        try {
            await buildRaw('fn broken(');
            extras.errorOk = false;
        } catch {
            extras.errorOk = true;
            extras.errorTextOk = !!(
                els.error &&
                !els.error.hidden &&
                String(els.error.textContent || '').length > 0
            );
        }
        await build();
        extras.recoverOk = runCurrent(5) === 11;
        try {
            setTelemetryEnabled(true);
            clearEvents();
            await build();
            try {
                await buildRaw('fn broken(');
            } catch {}
            const evs = listEvents();
            const allowed = new Set([
                't', 'kind', 'ms', 'inputBytes', 'wasmBytes', 'initialBytes', 'peakBytes',
                'errorLen', 'phase',
            ]);
            const keysOk = evs.every((e) => Object.keys(e).every((k) => allowed.has(k)));
            const noPii = evs.every(
                (e) =>
                    e.source === undefined &&
                    e.url === undefined &&
                    e.name === undefined &&
                    e.error === undefined &&
                    e.errorText === undefined
            );
            const errorEvent = evs.some(
                (e) => e.kind === 'build-error' && typeof e.errorLen === 'number' && e.errorLen > 0
            );
            extras.telemetryOk =
                telemetryDefaultOff && evs.length >= 2 && keysOk && noPii && errorEvent;
        } catch {
            extras.telemetryOk = false;
        } finally {
            clearEvents();
            setTelemetryEnabled(false);
        }
        try {
            const before = snapshot();
            const v = saveVersion(before);
            const afterSave = listVersions();
            const loaded = getVersion(v.id);
            state.files['src/lib.rs'] = 'fn broken_version() {}';
            const applied = applyVersion(loaded);
            const restored =
                applied && state.files['src/lib.rs'] === before.files['src/lib.rs'];
            deleteVersion(v.id);
            const afterDelete = listVersions();
            let exportOk = false;
            try {
                const j = JSON.parse(exportVersions());
                exportOk = Array.isArray(j.versions);
            } catch {}
            extras.versionsOk =
                afterSave.length === 1 && restored && afterDelete.length === 0 && exportOk;
            applyVersion(before);
            await persistNow();
            clearVersions();
        } catch {
            extras.versionsOk = false;
        }
        window.__BUILDER__ = {
            status: 'done',
            run5,
            compileMs: state.last ? state.last.compileMs : null,
            initialBytes: state.last ? state.last.initialMemoryBytes : null,
            peakBytes: state.last ? state.last.peakMemoryBytes : null,
            wasmBytes: state.last ? state.last.wasmBytes : null,
            exports: state.last ? state.last.exports : [],
            compiler: state.compilerLabel,
            runner: state.runnerUsed || (state.runnerUrls.length > 0 ? state.runnerUrls[0] : ''),
            extras,
        };
        log('autotest: run(5)=' + run5 + ' extras=' + JSON.stringify(extras));
    } catch (e) {
        window.__BUILDER__ = { status: 'error', error: String((e && e.message) || e) };
        log('autotest-fehler: ' + String((e && e.message) || e));
    }
}

window.__BUILDER_TEST__ = {
    getProject: () => snapshot(),
    exportZip: () => {
        state.files[state.active] = els.editor.value;
        return zipStore(paths().map((p) => ({ path: p, data: enc.encode(state.files[p] || '') })));
    },
    importZip: async (bytes) => {
        await importProject(new File([bytes], 'test.zip'));
        return snapshot();
    },
    loader: () => (state.last ? loaderSource('demo', state.last.exports) : null),
    zipAll: () => combinedZip(),
    reset: () => resetProject(),
    persist: async () => {
        await persistNow();
        return state.storageMode;
    },
    loadStored: () => restoreAll(true),
    buildRaw,
    opfsAvailable,
    telemetry: {
        enabled: telemetryEnabled,
        set: setTelemetryEnabled,
        list: listEvents,
        clear: clearEvents,
        export: exportEvents,
    },
    versions: {
        list: listVersions,
        save: () => saveVersion(snapshot()),
        restore: (id) => applyVersion(getVersion(id)),
        delete: deleteVersion,
        clear: clearVersions,
        export: exportVersions,
    },
};

async function init() {
    if (qp.get('autotest') === '1') window.__BUILDER__ = { status: 'loading' };
    const restored = await restoreAll(false);
    if (!restored) state.files = { ...DEFAULT_PROJECT };
    state.name = String(state.name || 'demo');
    els.name.value = state.name;
    els.editor.value = state.files[state.active] || '';
    renderFiles();
    renderVersions();
    renderTelemetry();
    setStorage(state.storageMode);
    updateStorageInfo();
    if (state.runnerUrls.length > 0) els.compiler.placeholder = 'compiler.wasm-URL';
    els.compiler.value = qp.get('compiler') || '';
    try {
        await fetchCompiler();
    } catch {
        if (qp.get('autotest') === '1') {
            window.__BUILDER__ = { status: 'error', error: 'compiler.wasm nicht gefunden' };
        }
        return;
    }
    els.build.disabled = false;
    await setupServiceWorker();
    if (qp.get('autotest') === '1') await autotestRun();
}

els.editor.addEventListener('input', () => {
    state.files[state.active] = els.editor.value;
    persistSoon();
});
els.name.addEventListener('input', () => {
    state.name = els.name.value;
    persistSoon();
});
els.addfile.addEventListener('click', addFile);
els.build.addEventListener('click', () => {
    build().catch((e) => log('build-fehler: ' + String((e && e.message) || e)));
});
els.cancel.addEventListener('click', cancel);
els.run.addEventListener('click', () => {
    try {
        runCurrent(Number(els.n.value));
    } catch (e) {
        els.runout.textContent = String((e && e.message) || e);
    }
});
els.compiler.addEventListener('change', async () => {
    const v = els.compiler.value.trim();
    if (!v) return;
    try {
        const r = await fetch(new URL(v, location.href).href, { cache: 'no-store' });
        if (!r.ok) throw new Error('HTTP ' + r.status);
        state.compilerBytes = await r.arrayBuffer();
        state.compilerLabel = v + ' (' + (state.compilerBytes.byteLength / 1048576).toFixed(1) + ' MB)';
        setStatus('compiler bereit: ' + state.compilerLabel);
        log('compiler: ' + state.compilerLabel);
        if (state.worker) {
            state.worker.terminate();
            state.worker = null;
        }
    } catch (e) {
        log('compiler-fehler: ' + String((e && e.message) || e));
    }
});
els.compilerFile.addEventListener('change', async () => {
    const f = els.compilerFile.files && els.compilerFile.files[0];
    if (!f) return;
    try {
        const bytes = await f.arrayBuffer();
        if (!isWasmBytes(bytes)) throw new Error('kein wasm (magic fehlt)');
        state.compilerBytes = bytes;
        state.compilerLabel = f.name + ' (' + (state.compilerBytes.byteLength / 1048576).toFixed(1) + ' MB)';
        els.compiler.value = '';
        setStatus('compiler bereit: ' + state.compilerLabel);
        log('compiler: ' + state.compilerLabel);
        if (state.worker) {
            state.worker.terminate();
            state.worker = null;
        }
    } catch (e) {
        setStatus('compiler.wasm ungültig');
        log('compiler-fehler: ' + String((e && e.message) || e));
    }
});
els.importZip.addEventListener('change', async () => {
    const f = els.importZip.files && els.importZip.files[0];
    if (!f) return;
    try {
        await importProject(f);
    } catch (e) {
        log('import-fehler: ' + String((e && e.message) || e));
    }
});
els.exportZip.addEventListener('click', exportProject);
els.savever.addEventListener('click', () => {
    try {
        saveVersion(snapshot());
        renderVersions();
        setStatus('version gespeichert');
        log('version gespeichert');
    } catch (e) {
        log('version-fehler: ' + String((e && e.message) || e));
    }
});
els.restorever.addEventListener('click', () => {
    const id = els.versions.value;
    const v = id ? getVersion(id) : null;
    if (!v) return log('version-fehler: keine version gewaehlt');
    if (applyVersion(v)) {
        setStatus('version geladen');
        log('version geladen: ' + v.at);
    }
});
els.delver.addEventListener('click', () => {
    const id = els.versions.value;
    if (!id) return;
    try {
        deleteVersion(id);
        renderVersions();
        setStatus('version geloescht');
    } catch (e) {
        log('version-fehler: ' + String((e && e.message) || e));
    }
});
els.exportver.addEventListener('click', () => {
    downloadText('wasmrust-versionen.json', exportVersions());
    log('versionen exportiert');
});
els.telemetry.addEventListener('change', () => {
    const on = !!els.telemetry.checked;
    setTelemetryEnabled(on);
    if (on) recordEvent('session-start');
    renderTelemetry();
    log('telemetrie: ' + (on ? 'an (lokal)' : 'aus'));
});
els.telemetryExport.addEventListener('click', () => {
    downloadText('wasmrust-diagnose.json', exportEvents());
    log('diagnose exportiert');
});
els.telemetryErrorExport.addEventListener('click', () => {
    downloadText('wasmrust-fehlerbericht.json', exportErrorReport());
    log('fehlerbericht exportiert');
});
els.telemetryClear.addEventListener('click', () => {
    clearEvents();
    renderTelemetry();
    log('diagnose-ereignisse geloescht');
});
els.telemetryClearAll.addEventListener('click', () => {
    clearTelemetryData();
    renderTelemetry();
    log('telemetrie geloescht (inkl. opt-in)');
});
els.reset.addEventListener('click', () => {
    resetProject().catch((e) => log('reset-fehler: ' + String((e && e.message) || e)));
});
els.reload.addEventListener('click', () => location.reload());
document.addEventListener('dragover', (e) => e.preventDefault());
document.addEventListener('drop', async (e) => {
    e.preventDefault();
    const f = e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files[0];
    if (!f) return;
    if (!f.name.endsWith('.zip')) {
        log('drop: nur .zip-projekte werden importiert');
        return;
    }
    try {
        await importProject(f);
        setStatus('importiert');
    } catch (err) {
        log('import-fehler: ' + String((err && err.message) || err));
    }
});

init();
