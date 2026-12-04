import { readFileSync, writeFileSync } from 'node:fs';

const [wasmPath, inPath, outPath] = process.argv.slice(2);
if (!wasmPath || !inPath || !outPath) {
    console.error('aufruf: node selfhost_compile.mjs <compiler.wasm> <in.rs> <out.wasm>  (grosse quellen: selfhost_compile_worker.mjs)');
    process.exit(2);
}

const bytes = readFileSync(wasmPath);
const { instance } = await WebAssembly.instantiate(bytes, {});
const e = instance.exports;
const src = readFileSync(inPath);

const ptr = e.alloc(src.length);
new Uint8Array(e.memory.buffer, ptr, src.length).set(src);

const r = e.compile_source(ptr, src.length);
if (r[0] !== 1) {
    const dv = new DataView(e.memory.buffer);
    let msg = '';
    const eptr = r[4] >>> 0;
    const elen = r[5] >>> 0;
    for (let i = 0; i < elen; i++) {
        msg += String.fromCharCode(dv.getUint8(eptr + i));
    }
    console.error('compile-fehler: ' + msg);
    process.exit(1);
}

const dv = new DataView(e.memory.buffer);
const len = r[2] >>> 0;
const base = r[1] >>> 0;
const out = new Uint8Array(len);
for (let i = 0; i < len; i++) {
    out[i] = dv.getUint8(base + i);
}
writeFileSync(outPath, out);
console.log('OK ' + len + ' bytes -> ' + outPath);
