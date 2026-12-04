import { parentPort, workerData } from 'node:worker_threads';
import { readFileSync, writeFileSync } from 'node:fs';

const { compilerWasm, srcPath, outPath } = workerData;

try {
    const { instance } = await WebAssembly.instantiate(readFileSync(compilerWasm), {});
    const e = instance.exports;
    const src = readFileSync(srcPath);
    const ptr = e.alloc(src.length);
    new Uint8Array(e.memory.buffer, ptr, src.length).set(src);
    const r = e.compile_source(ptr, src.length);
    if (r[0] !== 1) {
        const dv = new DataView(e.memory.buffer);
        let msg = '';
        const base = r[4] >>> 0;
        const len = r[5] >>> 0;
        for (let i = 0; i < len; i++) {
            msg += String.fromCharCode(dv.getUint8(base + i));
        }
        parentPort.postMessage({ ok: false, error: msg });
    } else {
        const dv = new DataView(e.memory.buffer);
        const len = r[2] >>> 0;
        const base = r[1] >>> 0;
        const out = new Uint8Array(len);
        for (let i = 0; i < len; i++) {
            out[i] = dv.getUint8(base + i);
        }
        writeFileSync(outPath, out);
        parentPort.postMessage({
            ok: true,
            len,
            wasmMem: e.memory.buffer.byteLength,
            maxRssKb: process.resourceUsage().maxRSS,
        });
    }
} catch (e) {
    parentPort.postMessage({ ok: false, error: String(e && e.message ? e.message : e) });
}
