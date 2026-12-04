import { readFileSync } from 'node:fs';
import { createRunner } from './wasmrust.js';

const wasm = readFileSync(new URL('./compiler.wasm', import.meta.url));
const runner = await createRunner(wasm);
const src = '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n';
console.log('run(5) =', await runner.run(src, 'run', [5]));
