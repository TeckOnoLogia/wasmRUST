#!/usr/bin/env node
// REL-5: compiler.wasm aus dem Selfhost-Test bereitstellen.
// Schreibt target/wasmrustwasm/compiler.wasm (Freshness-Guard in dist.sh).
import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, readdirSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { exists, parseArgs, sha256File } from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const targetDir = process.env.CARGO_TARGET_DIR ?? 'target';
const wasmDir = join(targetDir, 'wasmrustwasm');
const wasm = join(wasmDir, 'compiler.wasm');
const project = join(wasmDir, 'compiler_project.wasm');
const force = opts.force === true;

function newestSourceMtime() {
    let newest = 0;
    const rec = (dir) => {
        for (const ent of readdirSync(dir, { withFileTypes: true })) {
            const p = join(dir, ent.name);
            if (ent.isDirectory()) rec(p);
            else if (ent.isFile() && ent.name.endsWith('.rs')) {
                newest = Math.max(newest, statSync(p).mtimeMs);
            }
        }
    };
    rec('crates/compiler/src');
    return newest;
}

function fresh() {
    if (!exists(wasm)) return false;
    return statSync(wasm).mtimeMs >= newestSourceMtime();
}

if (!force && fresh()) {
    console.log(
        'REL-5 compiler.wasm: frisch — ' + wasm + ' (' + statSync(wasm).size +
        ' B, ' + sha256File(wasm).slice(0, 16) + '…)',
    );
    process.exit(0);
}

console.log('[compiler_wasm] selfhost_project_zip');
try {
    execFileSync(
        'cargo',
        ['+1.100.0', 'test', '-p', 'compiler', '--test', 'selfhost', 'selfhost_project_zip', '--', '--ignored'],
        {
            stdio: 'inherit',
            env: { ...process.env, SOURCE_DATE_EPOCH: process.env.SOURCE_DATE_EPOCH ?? '1796083200' },
        },
    );
} catch (e) {
    console.error('REL-5 compiler.wasm: selfhost-Test fehlgeschlagen');
    process.exit(1);
}
if (!exists(project)) {
    console.error('REL-5 compiler.wasm: ' + project + ' fehlt');
    process.exit(1);
}
mkdirSync(wasmDir, { recursive: true });
copyFileSync(project, wasm);
const size = statSync(wasm).size;
if (size < 1024 * 1024) {
    console.error('REL-5 compiler.wasm: unerwartet klein (' + size + ' B)');
    process.exit(1);
}
const head = readFileSync(wasm).subarray(0, 4);
if (head.toString('latin1') !== '\u0000asm') {
    console.error('REL-5 compiler.wasm: kein wasm-magic');
    process.exit(1);
}
console.log(
    'REL-5 compiler.wasm: ' + wasm + ' (' + size + ' B, ' + sha256File(wasm) + ')',
);
