#!/usr/bin/env node
// Browser-Smoke-Gate (docs/browser.md): headless Chrome lädt compiler.wasm,
// kompiliert ein T0-Beispiel, instanziiert das Ergebnis und führt run(0)/run(5) aus.
// Budgets: Modul <= 16 MiB gzip, Kompilierzeit < 5000 ms, Guest-Peak <= 1 GiB,
// Mobile-Peak <= 512 MiB.
import { createServer } from 'node:http';
import { createServer as createNetServer } from 'node:net';
import { readFileSync, writeFileSync, mkdirSync, rmSync, existsSync } from 'node:fs';
import { spawn } from 'node:child_process';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { gzipSync } from 'node:zlib';

const args = process.argv.slice(2);
function opt(name, def) {
    const i = args.indexOf(name);
    if (i >= 0 && i + 1 < args.length) return args[i + 1];
    return def;
}
const requireBrowser = args.includes('--require');
const offlineMode = args.includes('--offline');
const stressMode = args.includes('--stress');
const stressBudgetMs = Number(opt('--stress-budget-ms', '30000'));
const defaultCompilerPath = existsSync('dist/compiler.wasm')
    ? 'dist/compiler.wasm'
    : 'target/wasmrustwasm/compiler.wasm';
const compilerPath = opt('--compiler', defaultCompilerPath);
const samplePath = opt('--sample', 'examples/browser_smoke/sample.rs');
const pagePath = opt('--page', 'examples/browser_smoke/index.html');
const outPath = opt('--out', 'compat/browser-smoke.json');
const resourceRoot = opt('--root', '.');
const compileBudgetMs = Number(opt('--compile-budget-ms', '5000'));
const gzBudgetBytes = Number(opt('--gz-budget-bytes', String(16 * 1024 * 1024)));
const guestBudgetBytes = Number(opt('--guest-budget-bytes', String(1024 * 1024 * 1024)));
const mobileBudgetBytes = Number(opt('--mobile-budget-bytes', String(512 * 1024 * 1024)));
const expected0 = Number(opt('--expect0', '0'));
const expected5 = Number(opt('--expect5', '30'));

if (!existsSync(compilerPath)) {
    console.error('browser-smoke: compiler.wasm fehlt: ' + compilerPath + ' (zuerst bauen)');
    process.exit(1);
}
if (!existsSync(samplePath)) {
    console.error('browser-smoke: sample fehlt: ' + samplePath);
    process.exit(1);
}
if (!existsSync(pagePath)) {
    console.error('browser-smoke: page fehlt: ' + pagePath);
    process.exit(1);
}

function chromeCandidates() {
    const list = [];
    if (process.env.CHROME_BIN) list.push(process.env.CHROME_BIN);
    list.push('/Applications/Google Chrome.app/Contents/MacOS/Google Chrome');
    for (const p of ['/usr/bin/chromium', '/usr/bin/chromium-browser', '/usr/bin/google-chrome', '/usr/bin/google-chrome-stable']) {
        list.push(p);
    }
    return list;
}
const chromeBin = chromeCandidates().find((p) => p && existsSync(p));

function writeReport(report) {
    try {
        mkdirSync('compat', { recursive: true });
        writeFileSync(outPath, JSON.stringify(report, null, 2) + '\n');
    } catch (e) {
        console.error('browser-smoke: report schreiben fehlgeschlagen: ' + e.message);
    }
}

if (!chromeBin) {
    const report = {
        schema: 1,
        kind: 'browser-smoke',
        generated: new Date().toISOString(),
        skipped: true,
        reason: 'kein Chrome/Chromium gefunden (CHROME_BIN setzen)',
        ok: false,
    };
    writeReport(report);
    console.log('Browser-Smoke: SKIP (kein Chrome/Chromium gefunden) -> ' + outPath);
    process.exit(requireBrowser ? 2 : 0);
}

function sleep(ms) {
    return new Promise((r) => setTimeout(r, ms));
}

async function freePort() {
    return await new Promise((resolve, reject) => {
        const s = createNetServer();
        s.once('error', reject);
        s.listen(0, '127.0.0.1', () => {
            const p = s.address().port;
            s.close(() => resolve(p));
        });
    });
}

function openCdp(wsUrl) {
    const ws = new WebSocket(wsUrl);
    let nextId = 0;
    const pending = new Map();
    const ready = new Promise((resolve, reject) => {
        ws.addEventListener('open', () => resolve());
        ws.addEventListener('error', (e) => reject(new Error('cdp: ' + (e && e.message ? e.message : e))));
    });
    ws.addEventListener('message', (ev) => {
        let msg;
        try {
            msg = JSON.parse(ev.data);
        } catch {
            return;
        }
        if (msg.id && pending.has(msg.id)) {
            const { resolve, reject } = pending.get(msg.id);
            pending.delete(msg.id);
            if (msg.error) reject(new Error('cdp: ' + JSON.stringify(msg.error)));
            else resolve(msg.result);
        }
    });
    return {
        ws,
        ready,
        send(method, params = {}) {
            return new Promise((resolve, reject) => {
                const id = ++nextId;
                pending.set(id, { resolve, reject });
                ws.send(JSON.stringify({ id, method, params }));
            });
        },
        close() {
            try {
                ws.close();
            } catch {}
        },
    };
}

const compilerBytes = readFileSync(compilerPath);
const sampleBytes = readFileSync(samplePath);
const compilerGz = gzipSync(compilerBytes).length;
const pageHtml = readFileSync(pagePath);
const runnerJs = readFileSync('scripts/rust_runner.mjs');
const distRunnerJs = existsSync('dist/wasmrust.js')
    ? readFileSync('dist/wasmrust.js')
    : runnerJs;
const workerJs = readFileSync('examples/browser_smoke/build_worker.mjs');
const clientJs = readFileSync('examples/browser_smoke/build_client.mjs');
const vfsJs = readFileSync('examples/browser_smoke/vfs.mjs');
const uploadJs = readFileSync('examples/browser_smoke/upload.mjs');
const uiJs = readFileSync('examples/browser_smoke/ui.mjs');
const sandboxClientJs = readFileSync('examples/browser_smoke/sandbox_client.mjs');
const sandboxFrameHtml = readFileSync('examples/browser_smoke/sandbox_frame.html');
const sandboxFrameJs = readFileSync('examples/browser_smoke/sandbox_frame.mjs');
const builderWebDir = 'examples/builder_web';
const builderWebPages = {
    '/builder_web/index.html': readFileSync(builderWebDir + '/index.html'),
    '/builder_web/app.mjs': readFileSync(builderWebDir + '/app.mjs'),
    '/builder_web/build_worker.mjs': readFileSync(builderWebDir + '/build_worker.mjs'),
    '/builder_web/zip.mjs': readFileSync(builderWebDir + '/zip.mjs'),
    '/builder_web/opfs.mjs': readFileSync(builderWebDir + '/opfs.mjs'),
    '/builder_web/telemetry.mjs': readFileSync(builderWebDir + '/telemetry.mjs'),
    '/builder_web/versions.mjs': readFileSync(builderWebDir + '/versions.mjs'),
    '/builder_web/sw.js': readFileSync(builderWebDir + '/sw.js'),
};
const builderWebCsp =
    "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self'; " +
    "connect-src 'self'; style-src 'unsafe-inline'; img-src 'self' data:; base-uri 'none'";
const vfsSamplePath = 'examples/browser_smoke/vfs_sample.rs';
const vfsSampleBytes = readFileSync(vfsSamplePath);
const bigSamplePath = 'examples/apps/app_inventory.rs';
let bigSampleBytes = null;
try {
    bigSampleBytes = readFileSync(bigSamplePath);
} catch {
    bigSampleBytes = null;
}
const stressParts = ['generiert (n Funktionen)'];
let stressN = Number(opt('--stress-n', '20000'));

let httpPort = 0;
const cspTop =
    "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self' blob:; " +
    "connect-src 'self' blob:; style-src 'self' 'unsafe-inline'; img-src 'self' data:; " +
    "frame-src 'self'; base-uri 'none'; frame-ancestors 'self'";
const server = createServer((req, res) => {
    const u = (req.url || '/').split('?')[0];
    const origin = 'http://127.0.0.1:' + httpPort;
    const cspFrame =
        'default-src \'none\'; script-src ' + origin + ' \'wasm-unsafe-eval\'; worker-src ' + origin + ' blob:; ' +
        'connect-src ' + origin + ' blob:; style-src \'unsafe-inline\'; base-uri \'none\'; ' +
        "frame-ancestors 'self'";
    const baseHeaders = {
        'access-control-allow-origin': '*',
        'x-content-type-options': 'nosniff',
    };
    if (u === '/') {
        res.writeHead(200, {
            ...baseHeaders,
            'content-type': 'text/html; charset=utf-8',
            'content-security-policy': cspTop,
        });
        res.end(pageHtml);
    } else if (u === '/ui.mjs') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'text/javascript; charset=utf-8' });
        res.end(uiJs);
    } else if (u === '/sandbox_client.mjs') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'text/javascript; charset=utf-8' });
        res.end(sandboxClientJs);
    } else if (u === '/sandbox_frame.html') {
        res.writeHead(200, {
            ...baseHeaders,
            'content-type': 'text/html; charset=utf-8',
            'content-security-policy': cspFrame,
        });
        res.end(sandboxFrameHtml);
    } else if (u === '/sandbox_frame.mjs') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'text/javascript; charset=utf-8' });
        res.end(sandboxFrameJs);
    } else if (u === '/rust_runner.mjs') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'text/javascript; charset=utf-8' });
        res.end(runnerJs);
    } else if (u === '/build_worker.mjs') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'text/javascript; charset=utf-8' });
        res.end(workerJs);
    } else if (u === '/build_client.mjs') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'text/javascript; charset=utf-8' });
        res.end(clientJs);
    } else if (u === '/vfs.mjs') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'text/javascript; charset=utf-8' });
        res.end(vfsJs);
    } else if (u === '/upload.mjs') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'text/javascript; charset=utf-8' });
        res.end(uploadJs);
    } else if (u === '/vfs_sample.rs') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'text/plain; charset=utf-8' });
        res.end(vfsSampleBytes);
    } else if (u === '/big_sample.rs') {
        if (!bigSampleBytes) {
            res.writeHead(404, { ...baseHeaders, 'content-type': 'text/plain' });
            res.end('not found');
        } else {
            res.writeHead(200, { ...baseHeaders, 'content-type': 'text/plain; charset=utf-8' });
            res.end(bigSampleBytes);
        }
    } else if (u === '/compiler.wasm') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'application/wasm' });
        res.end(compilerBytes);
    } else if (u === '/sample.rs') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'text/plain; charset=utf-8' });
        res.end(sampleBytes);
    } else if (u === '/dist/compiler.wasm') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'application/wasm' });
        res.end(compilerBytes);
    } else if (u === '/dist/wasmrust.js') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'text/javascript; charset=utf-8' });
        res.end(distRunnerJs);
    } else if (u === '/builder_web/compiler.wasm') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'application/wasm' });
        res.end(compilerBytes);
    } else if (u === '/builder_web/rust_runner.mjs') {
        res.writeHead(200, { ...baseHeaders, 'content-type': 'text/javascript; charset=utf-8' });
        res.end(runnerJs);
    } else if (builderWebPages[u] || u === '/builder_web/' || u === '/builder_web') {
        const key = builderWebPages[u] ? u : '/builder_web/index.html';
        const isHtml = key.endsWith('.html');
        const headers = {
            ...baseHeaders,
            'content-type': isHtml ? 'text/html; charset=utf-8' : 'text/javascript; charset=utf-8',
        };
        if (isHtml) headers['content-security-policy'] = builderWebCsp;
        res.writeHead(200, headers);
        res.end(builderWebPages[key]);
    } else {
        res.writeHead(404, { ...baseHeaders, 'content-type': 'text/plain' });
        res.end('not found');
    }
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
httpPort = server.address().port;

// Zweiter Server ohne /dist am Domain-Root: simuliert ein GitHub-Pages-
// Projekt-Site-Layout /repo/builder/ + /repo/dist/ (Default ../dist/…).
const deployServer = createServer((req, res) => {
    const u = (req.url || '/').split('?')[0];
    const prefix = '/repo';
    let body = null;
    let type = 'text/plain; charset=utf-8';
    if (u === prefix + '/builder/' || u === prefix + '/builder/index.html') {
        body = builderWebPages['/builder_web/index.html'];
        type = 'text/html; charset=utf-8';
    } else if (u.startsWith(prefix + '/builder/')) {
        const key = '/builder_web/' + u.slice((prefix + '/builder/').length);
        if (builderWebPages[key]) {
            body = builderWebPages[key];
            type = key.endsWith('.html') ? 'text/html; charset=utf-8' : 'text/javascript; charset=utf-8';
        }
    } else if (u === prefix + '/dist/compiler.wasm') {
        body = compilerBytes;
        type = 'application/wasm';
    } else if (u === prefix + '/dist/wasmrust.js') {
        body = distRunnerJs;
        type = 'text/javascript; charset=utf-8';
    }
    const headers = { 'access-control-allow-origin': '*', 'x-content-type-options': 'nosniff' };
    if (body === null) {
        res.writeHead(404, headers);
        res.end('not found');
        return;
    }
    res.writeHead(200, { ...headers, 'content-type': type });
    res.end(body);
});
await new Promise((r) => deployServer.listen(0, '127.0.0.1', r));
const deployPort = deployServer.address().port;

const cdpPort = await freePort();
const profile = join(tmpdir(), 'wasmrustwasm_browser_' + process.pid);
rmSync(profile, { recursive: true, force: true });
mkdirSync(profile, { recursive: true });

const chrome = spawn(
    chromeBin,
    [
        '--headless=new',
        '--remote-debugging-port=' + cdpPort,
        '--user-data-dir=' + profile,
        '--no-first-run',
        '--no-default-browser-check',
        '--disable-gpu',
        '--disable-dev-shm-usage',
        '--disable-background-networking',
        'about:blank',
    ],
    { stdio: 'ignore' }
);

let conn = null;
let report = null;
let exitCode = 1;
try {
    const versionUrl = 'http://127.0.0.1:' + cdpPort + '/json/version';
    let version = null;
    for (let i = 0; i < 100; i++) {
        try {
            const r = await fetch(versionUrl);
            if (r.ok) {
                version = await r.json();
                break;
            }
        } catch {}
        await sleep(100);
    }
    if (!version) throw new Error('cdp: DevTools-Endpunkt nicht erreichbar (Port ' + cdpPort + ')');

    const targetUrl =
        'http://127.0.0.1:' + httpPort + (stressMode ? '/?stress=1&stressN=' + stressN : '/');
    let target = null;
    try {
        const tr = await fetch(
            'http://127.0.0.1:' + cdpPort + '/json/new?' + encodeURIComponent(targetUrl),
            { method: 'PUT' }
        );
        if (tr.ok) target = await tr.json();
    } catch {}
    if (!target) {
        const tr = await fetch('http://127.0.0.1:' + cdpPort + '/json/new?' + encodeURIComponent(targetUrl));
        if (!tr.ok) throw new Error('cdp: target-create fehlgeschlagen');
        target = await tr.json();
    }
    if (!target.webSocketDebuggerUrl) throw new Error('cdp: target ohne webSocketDebuggerUrl');

    conn = openCdp(target.webSocketDebuggerUrl);
    await conn.ready;
    await conn.send('Runtime.enable');

    let result = null;
    const start = Date.now();
    const resultTimeoutMs = stressMode ? 180000 : 60000;
    while (Date.now() - start < resultTimeoutMs) {
        const r = await conn.send('Runtime.evaluate', {
            expression: 'window.__RESULT__ || null',
            returnByValue: true,
        });
        const v = r && r.result ? r.result.value : null;
        if (v && v.status && v.status !== 'running') {
            result = v;
            break;
        }
        await sleep(100);
    }
    if (!result) throw new Error('browser: kein Ergebnis (Timeout)');

    if (result.status !== 'ok') throw new Error('browser: ' + String(result.error || result.status));

    const uiSource = '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 {\n    n * 7 + 1\n}\n';
    const uiSet = JSON.stringify(uiSource);
    await conn.send('Runtime.evaluate', {
        expression:
            'document.getElementById("editor").value = ' + uiSet + ';' +
            'document.getElementById("un").value = "5";' +
            'document.getElementById("build").click(); "ok"',
        returnByValue: true,
    });
    let ui = null;
    const uiStart = Date.now();
    while (Date.now() - uiStart < 30000) {
        const r = await conn.send('Runtime.evaluate', {
            expression: 'window.__UI__ || null',
            returnByValue: true,
        });
        const v = r && r.result ? r.result.value : null;
        if (v && v.status && v.status !== 'building' && v.status !== 'idle') {
            ui = v;
            break;
        }
        await sleep(100);
    }
    if (!ui) throw new Error('builder-ui: kein Ergebnis (Timeout)');
    if (ui.status !== 'done') throw new Error('builder-ui: ' + String(ui.error || ui.status));
    const uiOk =
        ui.run === 36 &&
        ui.n === 5 &&
        ui.validated === true &&
        ui.downloadName === 'editor-result.wasm' &&
        ui.hasBlobUrl === true &&
        ui.editorBytes === uiSource.length &&
        typeof ui.logs === 'string' &&
        ui.logs.indexOf('fertig:') >= 0;
    if (!uiOk) throw new Error('builder-ui: unerwartetes ergebnis ' + JSON.stringify(ui));

    const projectFiles = {
        'src/lib.rs': 'pub fn helper(x: i32) -> i32 { x * 3 }\n',
        'src/extra.rs':
            '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { helper(n) + 1 }\n',
    };
    async function waitUiStatus(timeoutMs) {
        const start = Date.now();
        while (Date.now() - start < timeoutMs) {
            const r = await conn.send('Runtime.evaluate', {
                expression: 'window.__UI__ || null',
                returnByValue: true,
            });
            const v = r && r.result ? r.result.value : null;
            if (v && v.status && v.status !== 'building' && v.status !== 'idle') return v;
            await sleep(100);
        }
        return null;
    }
    await conn.send('Runtime.evaluate', {
        expression:
            'window.__UI__ = {status:"idle"};' +
            'window.__PROJECT__.setFiles(' + JSON.stringify(projectFiles) + ');' +
            'document.getElementById("un").value = "5";' +
            'document.getElementById("build").click(); "ok"',
        returnByValue: true,
    });
    const projUi = await waitUiStatus(30000);
    if (!projUi) throw new Error('project-ui: kein Ergebnis (Timeout)');
    if (projUi.status !== 'done') throw new Error('project-ui: ' + String(projUi.error || projUi.status));
    const projFilesOk =
        projUi.run === 16 &&
        Array.isArray(projUi.files) &&
        projUi.files.includes('src/lib.rs') &&
        projUi.files.includes('src/extra.rs') &&
        projUi.multiFile === true &&
        projUi.validated === true;

    const round = await conn.send('Runtime.evaluate', {
        expression:
            '(async () => {' +
            ' window.__PROJECT__.setFiles({"src/lib.rs":"// reset"});' +
            ' const files = await window.__PROJECT__.reload();' +
            ' const m = window.__PROJECT__.getFiles();' +
            ' return {files, extra: m["src/extra.rs"] || "", lib: m["src/lib.rs"] || ""};' +
            '})()',
        awaitPromise: true,
        returnByValue: true,
    });
    const roundVal = round && round.result ? round.result.value : null;
    const reloadOk =
        !!roundVal &&
        Array.isArray(roundVal.files) &&
        roundVal.files.includes('src/lib.rs') &&
        roundVal.files.includes('src/extra.rs') &&
        String(roundVal.extra).indexOf('helper(n)') >= 0 &&
        String(roundVal.lib).indexOf('helper(x: i32)') >= 0;

    await conn.send('Runtime.evaluate', {
        expression:
            'window.__UI__ = {status:"idle"};' +
            'document.getElementById("build").click(); "ok"',
        returnByValue: true,
    });
    const projUi2 = await waitUiStatus(30000);
    if (!projUi2) throw new Error('project-ui-reload: kein Ergebnis (Timeout)');
    if (projUi2.status !== 'done') throw new Error('project-ui-reload: ' + String(projUi2.error || projUi2.status));
    const projReloadRunOk = projUi2.run === 16;
    const projectOk = projFilesOk && reloadOk && projReloadRunOk;

    let builderWeb = null;
    try {
        await conn.send('Page.enable');
    } catch {}
    try {
        await conn.send('Page.navigate', {
            url:
                'http://127.0.0.1:' + httpPort +
                '/builder_web/?autotest=1&compiler=/dist/compiler.wasm&runner=/dist/wasmrust.js',
        });
    } catch (e) {
        builderWeb = { status: 'error', error: 'navigate: ' + String((e && e.message) || e) };
    }
    const bwStart = Date.now();
    while (!builderWeb && Date.now() - bwStart < 60000) {
        let v = null;
        try {
            const r = await conn.send('Runtime.evaluate', {
                expression: 'window.__BUILDER__ || null',
                returnByValue: true,
            });
            v = r && r.result ? r.result.value : null;
        } catch {}
        if (v && v.status && v.status !== 'loading') builderWeb = v;
        else await sleep(150);
    }
    if (!builderWeb) builderWeb = { status: 'timeout' };
    const bwExtras = builderWeb.extras || null;
    const builderWebOk =
        builderWeb.status === 'done' &&
        builderWeb.run5 === 11 &&
        !!bwExtras &&
        bwExtras.zipOk === true &&
        bwExtras.zipAllOk === true &&
        bwExtras.loaderOk === true &&
        bwExtras.persistOk === true &&
        bwExtras.resetOk === true &&
        bwExtras.errorOk === true &&
        bwExtras.errorTextOk === true &&
        bwExtras.recoverOk === true &&
        bwExtras.telemetryOk === true &&
        bwExtras.versionsOk === true &&
        bwExtras.swOk === true;

    let offlineDetail = { required: offlineMode, ok: true };
    if (offlineMode) {
        try {
            await conn.send('Network.enable');
            await conn.send('Network.emulateNetworkConditions', {
                offline: true,
                latency: 0,
                downloadThroughput: 0,
                uploadThroughput: 0,
            });
            await conn.send('Page.reload', { ignoreCache: false });
            let ob = null;
            const tOff = Date.now();
            while (Date.now() - tOff < 60000) {
                try {
                    const r = await conn.send('Runtime.evaluate', {
                        expression: 'window.__BUILDER__ || null',
                        returnByValue: true,
                    });
                    const v = r && r.result ? r.result.value : null;
                    if (v && v.status && v.status !== 'loading') {
                        ob = v;
                        break;
                    }
                } catch {}
                await sleep(200);
            }
            const offlineOk = !!ob && ob.status === 'done' && ob.run5 === 11;
            offlineDetail = {
                required: true,
                ok: offlineOk,
                status: ob ? ob.status : 'timeout',
                run5: ob ? (ob.run5 ?? null) : null,
            };
            await conn.send('Network.emulateNetworkConditions', {
                offline: false,
                latency: 0,
                downloadThroughput: -1,
                uploadThroughput: -1,
            });
        } catch (e) {
            offlineDetail = { required: true, ok: false, error: String((e && e.message) || e) };
        }
    }
    const offlineOk = offlineDetail.ok === true;

    // Deployment-Regression: Builder ohne ?compiler=/?runner= (Default-Pfade
    // ../../dist/…) — entspricht dem dokumentierten statischen Layout.
    let builderDefaults = { ok: false };
    try {
        await conn.send('Runtime.evaluate', {
            expression: 'window.__BUILDER__ = {status:"loading"}; "ok"',
            returnByValue: true,
        });
        await conn.send('Page.navigate', {
            url: 'http://127.0.0.1:' + httpPort + '/builder_web/?autotest=1&nosw=1',
        });
        let bd = null;
        const bdStart = Date.now();
        while (!bd && Date.now() - bdStart < 60000) {
            let v = null;
            try {
                const r = await conn.send('Runtime.evaluate', {
                    expression: 'window.__BUILDER__ || null',
                    returnByValue: true,
                });
                v = r && r.result ? r.result.value : null;
            } catch {}
            if (v && v.status && v.status !== 'loading') bd = v;
            else await sleep(150);
        }
        const dExtras = bd && bd.extras ? bd.extras : null;
        const defaultsOk =
            !!bd &&
            bd.status === 'done' &&
            bd.run5 === 11 &&
            String(bd.compiler || '').includes('/dist/compiler.wasm') &&
            String(bd.runner || '').includes('/dist/wasmrust.js') &&
            !!dExtras &&
            dExtras.zipOk === true &&
            dExtras.telemetryOk === true &&
            dExtras.versionsOk === true;
        builderDefaults = {
            ok: defaultsOk,
            status: bd ? bd.status : 'timeout',
            run5: bd ? (bd.run5 ?? null) : null,
            compiler: bd ? (bd.compiler || null) : null,
            runner: bd ? (bd.runner || null) : null,
            extrasOk: !!dExtras && dExtras.zipOk === true && dExtras.telemetryOk === true && dExtras.versionsOk === true,
            error: bd ? (bd.error || null) : null,
        };
    } catch (e) {
        builderDefaults = { ok: false, error: String((e && e.message) || e) };
    }
    const builderDefaultsOk = builderDefaults.ok === true;

    // GitHub-Pages-Projekt-Site: /repo/builder/ + /repo/dist/ (kein /dist am
    // Domain-Root); der Builder muss den ../dist-Kandidaten nehmen.
    let builderSubpath = { ok: false };
    try {
        await conn.send('Runtime.evaluate', {
            expression: 'window.__BUILDER__ = {status:"loading"}; "ok"',
            returnByValue: true,
        });
        await conn.send('Page.navigate', {
            url: 'http://127.0.0.1:' + deployPort + '/repo/builder/?autotest=1&nosw=1',
        });
        let bs = null;
        const bsStart = Date.now();
        while (!bs && Date.now() - bsStart < 60000) {
            let v = null;
            try {
                const r = await conn.send('Runtime.evaluate', {
                    expression: 'window.__BUILDER__ || null',
                    returnByValue: true,
                });
                v = r && r.result ? r.result.value : null;
            } catch {}
            if (v && v.status && v.status !== 'loading') bs = v;
            else await sleep(150);
        }
        const sExtras = bs && bs.extras ? bs.extras : null;
        const subpathOk =
            !!bs &&
            bs.status === 'done' &&
            bs.run5 === 11 &&
            String(bs.compiler || '').includes('/repo/dist/compiler.wasm') &&
            String(bs.runner || '').includes('/repo/dist/wasmrust.js') &&
            !!sExtras &&
            sExtras.zipOk === true &&
            sExtras.telemetryOk === true &&
            sExtras.versionsOk === true;
        builderSubpath = {
            ok: subpathOk,
            status: bs ? bs.status : 'timeout',
            run5: bs ? (bs.run5 ?? null) : null,
            compiler: bs ? (bs.compiler || null) : null,
            runner: bs ? (bs.runner || null) : null,
            extrasOk: !!sExtras && sExtras.zipOk === true && sExtras.telemetryOk === true && sExtras.versionsOk === true,
            error: bs ? (bs.error || null) : null,
        };
    } catch (e) {
        builderSubpath = { ok: false, error: String((e && e.message) || e) };
    }
    const builderSubpathOk = builderSubpath.ok === true;

    const phases = result.worker && Array.isArray(result.worker.phases) ? result.worker.phases : [];
    const progressOk = phases.includes('loading-compiler') && phases.includes('compiling');
    const abortOk = !!(result.worker && result.worker.aborted && result.worker.rebuildOk);
    const vfsOk = !!(result.vfs && result.vfs.ok && result.vfs.run === 3 && result.vfs.outText === 'hallo-5');
    const uploadOk = !!(result.upload && result.upload.ok);
    const builderOk = uiOk;
    const sandboxOk = !!(result.sandbox && result.sandbox.ok && result.sandbox.capDenied && result.sandbox.isolated && result.sandbox.run5 === 36 && result.csp && result.csp.evalBlocked && result.csp.inlineBlocked);
    const projectUiOk = projectOk === true;
    const previewOk = !!(result.preview && result.preview.ok);
    const compileOk = result.compileMs <= compileBudgetMs;
    const gzOk = compilerGz <= gzBudgetBytes;
    const guestPeak = Math.max(
        result.peakMemoryBytes || result.guestMemoryBytes || 0,
        result.big && typeof result.big.peakBytes === 'number' ? result.big.peakBytes : 0,
        result.stress && typeof result.stress.peakBytes === 'number' ? result.stress.peakBytes : 0
    );
    const guestOk = guestPeak <= guestBudgetBytes;
    const mobileOk = guestPeak <= mobileBudgetBytes;
    const stressOk =
        !stressMode ||
        !!(result.stress && result.stress.ok && result.stress.compileMs <= stressBudgetMs && result.stress.peakBytes <= guestBudgetBytes);
    const bigRequired = !!bigSampleBytes;
    const bigOk = bigRequired
        ? !!(result.big && result.big.ok && result.big.compileMs <= compileBudgetMs)
        : true;
    const runOk = result.run0 === expected0 && result.run5 === expected5;
    const ok = compileOk && gzOk && guestOk && mobileOk && bigOk && stressOk && runOk && progressOk && abortOk && vfsOk && uploadOk && previewOk && builderOk && sandboxOk && projectUiOk && builderWebOk && builderDefaultsOk && builderSubpathOk && offlineOk && result.wasmBytes > 0;
    report = {
        schema: 1,
        kind: 'browser-smoke',
        generated: new Date().toISOString(),
        browser: {
            bin: chromeBin,
            cdp: version.Browser || '',
            userAgent: result.browser || '',
        },
        sample: {
            path: samplePath,
            bytes: sampleBytes.length,
            expected: { run0: expected0, run5: expected5 },
        },
        compiler: {
            path: compilerPath,
            bytes: compilerBytes.length,
            gzipBytes: compilerGz,
            budgetGzipBytes: gzBudgetBytes,
            ok: gzOk,
        },
        build: {
            wasmBytes: result.wasmBytes,
            buildMs: result.buildMs,
            compileMs: result.compileMs,
            budgetMs: compileBudgetMs,
            ok: compileOk,
            progressPhases: phases,
            progressOk,
            initialMemoryBytes: result.initialMemoryBytes ?? null,
            peakMemoryBytes: result.peakMemoryBytes ?? result.guestMemoryBytes ?? null,
        },
        worker: {
            abortOk,
            aborted: !!(result.worker && result.worker.aborted),
            rebuildOk: !!(result.worker && result.worker.rebuildOk),
            rebuildRun5: result.worker ? result.worker.rebuildRun5 : null,
        },
        project: {
            ok: projectUiOk,
            files: projUi.files,
            multiFile: projUi.multiFile,
            multiRun: projUi.run,
            reloadFiles: roundVal ? roundVal.files : null,
            reloadOk,
            runAfterReload: projUi2.run,
        },
        sandbox: {
            ok: sandboxOk,
            ready: !!(result.sandbox && result.sandbox.readyOk),
            capabilityDenied: !!(result.sandbox && result.sandbox.capDenied),
            isolated: !!(result.sandbox && result.sandbox.isolated),
            capabilityBuildRun: result.sandbox ? result.sandbox.run5 : null,
            cspEvalBlocked: !!(result.csp && result.csp.evalBlocked),
            cspInlineBlocked: !!(result.csp && result.csp.inlineBlocked),
            deniedError: result.sandbox ? result.sandbox.deniedError : null,
        },
        builder: {
            ok: builderOk,
            run: ui.run,
            n: ui.n,
            validated: ui.validated,
            downloadName: ui.downloadName,
            hasBlobUrl: ui.hasBlobUrl,
            editorBytes: ui.editorBytes,
            buildMs: ui.buildMs,
        },
        upload: {
            ok: uploadOk,
            bytes: result.upload ? result.upload.bytes : null,
            chunks: result.upload ? result.upload.chunks : null,
            progressEvents: result.upload ? result.upload.progressEvents : null,
            sameBytes: !!(result.upload && result.upload.sameBytes),
            run5: result.upload ? result.upload.run5 : null,
        },
        preview: {
            ok: previewOk,
            bytes: result.preview ? result.preview.bytes : null,
            magic: !!(result.preview && result.preview.magic),
            validated: !!(result.preview && result.preview.validated),
            run5: result.preview ? result.preview.run5 : null,
            downloadName: result.preview ? result.preview.downloadName : null,
            hasUrl: !!(result.preview && result.preview.hasUrl),
        },
        vfs: {
            sample: vfsSamplePath,
            bytes: vfsSampleBytes.length,
            ok: vfsOk,
            backend: result.vfs ? result.vfs.backend : null,
            mounted: result.vfs ? result.vfs.seeded : null,
            run: result.vfs ? result.vfs.run : null,
            outText: result.vfs ? result.vfs.outText : null,
            flushed: result.vfs ? result.vfs.flushed : null,
            opfsRoundtrip: !!(result.vfs && result.vfs.opfsRoundtrip),
            error: result.vfs ? result.vfs.error : null,
        },
        big: {
            path: bigSamplePath,
            bytes: bigSampleBytes ? bigSampleBytes.length : null,
            required: bigRequired,
            ok: bigOk,
            skipped: !!(result.big && result.big.skipped),
            inputBytes: result.big ? result.big.inputBytes : null,
            wasmBytes: result.big ? result.big.wasmBytes : null,
            compileMs: result.big ? result.big.compileMs : null,
            initialBytes: result.big ? result.big.initialBytes : null,
            peakBytes: result.big ? result.big.peakBytes : null,
            run5: result.big ? result.big.run5 : null,
            error: result.big ? result.big.error || null : null,
        },
        stress: {
            path: 'generiert (' + stressN + ' Funktionen)',
            required: stressMode,
            ok: stressOk,
            budgetMs: stressBudgetMs,
            skipped: !stressMode || !!(result.stress && result.stress.skipped),
            functions: result.stress ? result.stress.functions : null,
            inputBytes: result.stress ? result.stress.inputBytes : null,
            wasmBytes: result.stress ? result.stress.wasmBytes : null,
            compileMs: result.stress ? result.stress.compileMs : null,
            wallMs: result.stress ? result.stress.wallMs : null,
            initialBytes: result.stress ? result.stress.initialBytes : null,
            peakBytes: result.stress ? result.stress.peakBytes : null,
            error: result.stress ? result.stress.error || null : null,
        },
        builderWeb: {
            ok: builderWebOk,
            status: builderWeb.status || null,
            run5: builderWeb.run5 ?? null,
            compileMs: builderWeb.compileMs ?? null,
            initialBytes: builderWeb.initialBytes ?? null,
            peakBytes: builderWeb.peakBytes ?? null,
            wasmBytes: builderWeb.wasmBytes ?? null,
            exports: builderWeb.exports ?? null,
            extras: bwExtras,
            error: builderWeb.error || null,
        },
        builderDefaults,
        builderSubpath,
        offline: offlineDetail,
        guest: {
            memoryBytes: guestPeak,
            initialBytes: result.initialMemoryBytes ?? null,
            peakBytes: result.peakMemoryBytes ?? result.guestMemoryBytes ?? null,
            bigPeakBytes: result.big ? result.big.peakBytes : null,
            stressPeakBytes: result.stress ? result.stress.peakBytes : null,
            budgetBytes: guestBudgetBytes,
            mobileBudgetBytes,
            mobilePeakBytes: guestPeak,
            mobileOk,
            ok: guestOk,
        },
        run: { run0: result.run0, run5: result.run5, ok: runOk },
        ok,
    };
    writeReport(report);
    if (ok) {
        console.log(
            'Browser-Smoke: OK (' + (version.Browser || 'Chrome') +
            ', compiler ' + (compilerBytes.length / 1048576).toFixed(1) + ' MB, gz ' +
            (compilerGz / 1048576).toFixed(2) + ' MB, compile ' + Math.round(result.compileMs) +
            ' ms, guest-peak ' + Math.round(guestPeak / 1048576) + ' MiB, mobile ' +
            (mobileOk ? 'ok' : 'FAIL') + ' (' + Math.round(guestPeak / 1048576) + ' / ' +
            Math.round(mobileBudgetBytes / 1048576) + ' MiB), big ' +
            (bigOk ? 'ok' : 'FAIL') + ', worker-abbruch ' +
            (abortOk ? 'ok' : 'FEHLER') + ', vfs ' + (vfsOk ? 'ok' : 'FEHLER') +
            ' (' + (result.vfs ? result.vfs.backend : '?') + '), upload ' +
            (uploadOk ? (result.upload.chunks + ' chunks') : 'FEHLER') + ', preview ' +
            (previewOk ? 'ok' : 'FEHLER') + ', builder ' + (builderOk ? 'ok' : 'FEHLER') +
            ', sandbox ' + (sandboxOk ? 'ok' : 'FEHLER') +
            ', project ' + (projectUiOk ? 'ok' : 'FEHLER') +
            ', builder-web ' + (builderWebOk ? 'ok' : 'FAIL') +
            ', defaults ' + (builderDefaultsOk ? 'ok' : 'FAIL') +
            ', subpath ' + (builderSubpathOk ? 'ok' : 'FAIL') +
            ', offline ' + (offlineMode ? (offlineOk ? 'ok' : 'FAIL') : 'skip') +
            ', stress ' + (stressMode ? (stressOk ? 'ok' : 'FAIL') : 'skip') +
            ') -> ' + outPath
        );
        exitCode = 0;
    } else {
        console.error(
            'Browser-Smoke: FAIL (compile ' + Math.round(result.compileMs) + ' ms, gz ' +
            compilerGz + ' B, guest-peak ' + guestPeak + ' B, mobile ' +
            (mobileOk ? 'ok' : 'FAIL') + ', run ' +
            result.run0 + '/' + result.run5 + ')'
        );
        exitCode = 1;
    }
} catch (e) {
    report = {
        schema: 1,
        kind: 'browser-smoke',
        generated: new Date().toISOString(),
        skipped: false,
        error: String((e && e.message) || e),
        ok: false,
    };
    writeReport(report);
    console.error('Browser-Smoke: FAIL ' + report.error);
    exitCode = 1;
} finally {
    if (conn) conn.close();
    try {
        chrome.kill('SIGKILL');
    } catch {}
    server.close();
    deployServer.close();
    try {
        rmSync(profile, { recursive: true, force: true });
    } catch {
        // Chrome kann das Profil beim Shutdown kurz noch offen halten
    }
}
process.exit(exitCode);
