import { readFileSync } from 'node:fs';
import { createRunner } from './rust_runner.mjs';

const argv = process.argv.slice(2);
if (argv.length < 2) {
    console.error('aufruf: node rust_runner_cli.mjs <compiler.wasm> <file.rs> [--fn name] [--arg n]...');
    process.exit(2);
}
const compilerWasm = argv[0];
const sourcePath = argv[1];
let exportName = 'run';
const args = [];
for (let i = 2; i < argv.length; i++) {
    if (argv[i] === '--fn') {
        exportName = argv[++i];
    } else if (argv[i] === '--arg') {
        const raw = argv[++i];
        const n = Number(raw);
        args.push(Number.isNaN(n) ? raw : n);
    } else {
        console.error('unbekannte option: ' + argv[i]);
        process.exit(2);
    }
}
const runner = await createRunner(new Uint8Array(readFileSync(compilerWasm)));
const src = readFileSync(sourcePath, 'utf8');
try {
    const value = await runner.run(src, exportName, args);
    if (typeof value === 'bigint') {
        console.log(value.toString());
    } else {
        console.log(value);
    }
} catch (e) {
    console.error(String(e && e.message ? e.message : e));
    process.exit(1);
}
