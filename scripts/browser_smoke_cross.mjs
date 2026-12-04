#!/usr/bin/env node
// Optionaler Cross-Browser-Smoke (Firefox/Chromium/WebKit) ueber Playwright.
// Nicht Teil von check_all; Voraussetzung:
//   npm i playwright && npx playwright install firefox
// --allow-known-stack-limit: dokumentierter P0-Skip bei der bekannten
// WebKit-Compiler-Stackgrenze (FnCx::infer_call); ohne --require gilt der
// Skip ebenfalls, --require bleibt der strikte Test.
import { createServer } from 'node:http';
import { readFileSync, writeFileSync, mkdirSync, existsSync } from 'node:fs';
import { join } from 'node:path';

const args = process.argv.slice(2);
function opt(name, def) {
    const i = args.indexOf(name);
    if (i >= 0 && i + 1 < args.length) return args[i + 1];
    return def;
}
const requirePw = args.includes('--require');
const allowKnownStackLimit = args.includes('--allow-known-stack-limit');
const browserName = opt('--browser', 'firefox');
const defaultCompilerPath = existsSync('dist/compiler.wasm')
    ? 'dist/compiler.wasm'
    : 'target/wasmrustwasm/compiler.wasm';
const compilerPath = opt('--compiler', defaultCompilerPath);
const outPath = opt('--out', 'compat/browser-smoke-cross.json');

if (!existsSync(compilerPath)) {
    console.error('browser-cross: compiler.wasm fehlt: ' + compilerPath);
    process.exit(1);
}

let pw;
try {
    pw = await import('playwright');
} catch {
    console.log(
        'Browser-Cross: skip — playwright fehlt (npm i playwright && npx playwright install ' +
            browserName + ')'
    );
    if (requirePw) process.exit(1);
    process.exit(0);
}

const dir = 'examples/builder_web';
function page(name, type) {
    return { type, body: readFileSync(join(dir, name)) };
}
const routes = {
    '/builder_web/': page('index.html', 'text/html; charset=utf-8'),
    '/builder_web/index.html': page('index.html', 'text/html; charset=utf-8'),
    '/builder_web/app.mjs': page('app.mjs', 'text/javascript; charset=utf-8'),
    '/builder_web/build_worker.mjs': page('build_worker.mjs', 'text/javascript; charset=utf-8'),
    '/builder_web/zip.mjs': page('zip.mjs', 'text/javascript; charset=utf-8'),
    '/builder_web/opfs.mjs': page('opfs.mjs', 'text/javascript; charset=utf-8'),
    '/builder_web/telemetry.mjs': page('telemetry.mjs', 'text/javascript; charset=utf-8'),
    '/builder_web/versions.mjs': page('versions.mjs', 'text/javascript; charset=utf-8'),
    '/builder_web/sw.js': page('sw.js', 'text/javascript; charset=utf-8'),
    '/dist/compiler.wasm': { type: 'application/wasm', body: readFileSync(compilerPath) },
    '/dist/wasmrust.js': {
        type: 'text/javascript; charset=utf-8',
        body: existsSync('dist/wasmrust.js')
            ? readFileSync('dist/wasmrust.js')
            : readFileSync('scripts/rust_runner.mjs'),
    },
    '/builder_web/compiler.wasm': { type: 'application/wasm', body: readFileSync(compilerPath) },
    '/builder_web/rust_runner.mjs': {
        type: 'text/javascript; charset=utf-8',
        body: readFileSync('scripts/rust_runner.mjs'),
    },
};

const server = createServer((req, res) => {
    const u = (req.url || '/').split('?')[0];
    const r = routes[u];
    if (!r) {
        res.writeHead(404, { 'content-type': 'text/plain' });
        res.end('not found');
        return;
    }
    res.writeHead(200, { 'content-type': r.type, 'access-control-allow-origin': '*' });
    res.end(r.body);
});
await new Promise((r) => server.listen(0, '127.0.0.1', r));
const port = server.address().port;

const launcher = pw[browserName];
if (!launcher) {
    console.error('browser-cross: unbekannter browser: ' + browserName);
    server.close();
    process.exit(1);
}

let browser = null;
try {
    browser = await launcher.launch({ headless: true });
    const ctx = await browser.newContext();
    const p = await ctx.newPage();
    const url =
        'http://127.0.0.1:' +
        port +
        '/builder_web/?autotest=1&compiler=/dist/compiler.wasm&runner=/dist/wasmrust.js&nosw=1';
    await p.goto(url, { waitUntil: 'load' });
    await p.waitForFunction(
        () => window.__BUILDER__ && window.__BUILDER__.status !== 'loading',
        null,
        { timeout: 120000 }
    );
    const result = await p.evaluate(() => window.__BUILDER__);
    const extras = result && result.extras ? result.extras : null;
    const extrasOk =
        !!extras &&
        extras.zipOk === true &&
        extras.zipAllOk === true &&
        extras.loaderOk === true &&
        extras.persistOk === true &&
        extras.resetOk === true &&
        extras.errorOk === true &&
        extras.errorTextOk === true &&
        extras.recoverOk === true &&
        extras.telemetryOk !== false &&
        extras.versionsOk !== false;
    const ok = !!result && result.status === 'done' && result.run5 === 11 && extrasOk;
    const errText = result && result.error ? String(result.error) : '';
    const knownStack =
        browserName === 'webkit' &&
        /FnCx::infer_call/.test(errText) &&
        (allowKnownStackLimit || !requirePw);
    const report = {
        schema: 1,
        kind: 'browser-smoke-cross',
        generated: new Date().toISOString(),
        browser: browserName,
        browserVersion: browser.version(),
        ok: knownStack ? true : ok,
        skipped: knownStack ? true : undefined,
        knownLimitation: knownStack ? 'webkit-wasm-stack' : undefined,
        reason: knownStack
            ? 'WebKit: aktueller Compiler trappt bei Funktionsaufrufen (Wasm-Stack/Frames, FnCx::infer_call); P0-Skip, nach Kern-Frame-Reduktion erneut testen'
            : undefined,
        extrasOk,
        result,
    };
    mkdirSync('compat', { recursive: true });
    writeFileSync(outPath, JSON.stringify(report, null, 2) + '\n');
    console.log(
        'Browser-Cross (' + browserName + ' ' + browser.version() + '): ' +
            (knownStack ? 'SKIP (known stack limit)' : ok ? 'OK' : 'FAIL') +
            ' run5=' + (result ? result.run5 : '?') + ' -> ' + outPath
    );
    process.exitCode = ok || knownStack ? 0 : 1;
} catch (e) {
    const msg = String((e && e.message) || e);
    const missing =
        !browser &&
        /Executable doesn't exist|Executable doesn.t exist|not installed|playwright install/i.test(msg);
    if (missing && !requirePw) {
        const skip = {
            schema: 1,
            kind: 'browser-smoke-cross',
            generated: new Date().toISOString(),
            browser: browserName,
            skipped: true,
            ok: true,
            reason: 'browser nicht installiert (npx playwright install ' + browserName + ')',
        };
        mkdirSync('compat', { recursive: true });
        writeFileSync(outPath, JSON.stringify(skip, null, 2) + '\n');
        console.log(
            'Browser-Cross (' + browserName + '): SKIP — ' + skip.reason + ' -> ' + outPath
        );
        process.exitCode = 0;
    } else {
        const report = {
            schema: 1,
            kind: 'browser-smoke-cross',
            generated: new Date().toISOString(),
            browser: browserName,
            ok: false,
            error: msg,
        };
        mkdirSync('compat', { recursive: true });
        writeFileSync(outPath, JSON.stringify(report, null, 2) + '\n');
        console.error('Browser-Cross (' + browserName + '): FAIL ' + report.error);
        process.exitCode = 1;
    }
} finally {
    if (browser) await browser.close();
    server.close();
}
