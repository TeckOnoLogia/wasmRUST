import { readFileSync, writeFileSync } from 'node:fs';

const [wasmPath, srcPath, outPath] = process.argv.slice(2);
if (!wasmPath || !srcPath || !outPath) {
    console.error('aufruf: node selfhost_bootstrap.mjs <compiler.wasm> <compiler-src.txt> <out.wasm>');
    process.exit(2);
}

const bytes = readFileSync(wasmPath);
const { instance } = await WebAssembly.instantiate(bytes, {});
const e = instance.exports;
const src = readFileSync(srcPath);

const ptr = e.alloc(src.length);
new Uint8Array(e.memory.buffer, ptr, src.length).set(src);

const t0 = Date.now();
const r = e.compile_source(ptr, src.length);
const ms = Date.now() - t0;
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
console.log('OK ' + len + ' bytes in ' + ms + ' ms -> ' + outPath);
