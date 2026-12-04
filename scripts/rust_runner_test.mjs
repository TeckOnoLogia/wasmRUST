import { readFileSync, writeFileSync, mkdtempSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createRunner } from './rust_runner.mjs';

const wasmPath = process.argv[2] ?? 'target/wasmrustwasm/compiler.wasm';
const runner = await createRunner(new Uint8Array(readFileSync(wasmPath)));

const src = '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n';
const direct = await runner.run(src, 'run', [5]);
const eval5 = await runner.evalNumber('n * 3 + 1', 5);
const evalNeg = await runner.evalNumber('if n > 0 { 7 } else { 3 }', -2);

let err = '';
try {
    runner.compile('#[no_mangle] pub extern "C" fn run(n: i32) -> i32 { n + }');
} catch (e) {
    err = e.message;
}

const dir = mkdtempSync(join(tmpdir(), 'wasmrustwasm-runner-'));
const srcFile = join(dir, 'sample.rs');
writeFileSync(srcFile, '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n');
const cliScript = fileURLToPath(new URL('./rust_runner_cli.mjs', import.meta.url));
const cli = execFileSync(process.execPath, [cliScript, wasmPath, srcFile, '--fn', 'run', '--arg', '5'])
    .toString()
    .trim();

const limitedSrc = '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n';
const smallSrc = await createRunner(new Uint8Array(readFileSync(wasmPath)), { maxSourceBytes: 32 });
let srcLimit = false;
try {
    smallSrc.compile(limitedSrc);
} catch (e) {
    srcLimit = String(e.message).includes('quelle');
}
const smallWasm = await createRunner(new Uint8Array(readFileSync(wasmPath)), { maxWasmBytes: 16 });
let wasmLimit = false;
try {
    smallWasm.compile(limitedSrc);
} catch (e) {
    wasmLimit = String(e.message).includes('wasm');
}
const smallMem = await createRunner(new Uint8Array(readFileSync(wasmPath)), { maxMemoryBytes: 1024 });
let memLimit = false;
try {
    smallMem.compile(limitedSrc);
} catch (e) {
    memLimit = String(e.message).includes('speicher');
}
console.log('limits=' + (srcLimit && wasmLimit && memLimit ? 'ok' : 'fehler'));

console.log('direct=' + direct);
console.log('cli=' + cli);
console.log('eval5=' + eval5);
console.log('evalneg=' + evalNeg);
console.log('error=' + (err.length > 0 ? 'ja' : 'nein'));
if (!srcLimit || !wasmLimit || !memLimit || direct !== 6 || cli !== '6' || eval5 !== 16 || evalNeg !== 3 || err.length === 0) {
    console.error('FAIL');
    process.exit(1);
}
console.log('OK');
