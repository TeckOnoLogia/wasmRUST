#!/usr/bin/env node
// Statischer Fallback-Test: Die App-Galerie muss ohne WebAssembly/WebGL
// funktionieren (keine externen Skripte) und alle Apps + Demo-Links enthalten.
import { readFileSync, existsSync } from 'node:fs';
import { join, dirname, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const page = readFileSync(join(ROOT, 'examples', 'fallback', 'index.html'), 'utf8');
const fail = (m) => { console.error('FAIL ' + m); process.exit(1); };

const rows = (page.match(/<tr><td><code>app_/g) || []).length;
if (rows !== 50) fail(`app rows ${rows} != 50`);
if (/<script[^>]+src=/.test(page)) fail('fallback page must not load external scripts');
if (!page.includes('ohne WebAssembly')) fail('missing no-wasm label');
if (!page.includes('WebGL wird von keiner wasmRUST-App benötigt')) fail('missing WebGL note');

for (const [href, dir] of [
    ['../builder_web/', 'builder_web'],
    ['../web_runner/', 'web_runner'],
    ['../builder/', 'builder'],
]) {
    if (!page.includes(`href="${href}"`)) fail(`missing link ${href}`);
    if (!existsSync(join(ROOT, 'examples', dir, 'index.html'))) fail(`missing ${dir}/index.html`);
}

for (const p of ['builder_web', 'web_runner', 'builder']) {
    const html = readFileSync(join(ROOT, 'examples', p, 'index.html'), 'utf8');
    if (!html.includes('caps-fallback')) fail(`${p} missing fallback banner`);
    if (!html.includes('../fallback/')) fail(`${p} missing fallback link`);
}
console.log('fallback page: OK (50 apps, 3 demos, no external scripts)');
