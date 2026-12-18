import { readFileSync, writeFileSync } from 'node:fs';
import { compileInWorker } from './selfhost_compile_worker.mjs';

const [c1, c2, src, stackArg] = process.argv.slice(2);
if (!c1 || !c2 || !src) {
    console.error(
        'usage: node selfhost_fixpoint.mjs <c1.wasm> <c2.wasm> <source.rs> [stack-mb]'
    );
    process.exit(2);
}
const stackMb = Number(stackArg ?? 64);
try {
    const t1 = Date.now();
    const st2 = await compileInWorker(c1, src, c2, stackMb);
    const guest1Ms = Date.now() - t1;
    const t2 = Date.now();
    const st3 = await compileInWorker(c2, src, c2 + '.3', stackMb);
    const guest2Ms = Date.now() - t2;
    const len2 = st2.len;
    const len3 = st3.len;
    const wasmMemMiB = Math.round(Math.max(st2.wasmMem, st3.wasmMem) / (1024 * 1024));
    const maxRssMiB = Math.round(Math.max(st2.maxRssKb, st3.maxRssKb) / 1024);
    const b2 = readFileSync(c2);
    const b3 = readFileSync(c2 + '.3');
    const same = b2.length === b3.length && b2.equals(b3);
    console.log(
        'len2=' + len2 + ' len3=' + len3 + ' FIXPOINT=' + (same ? 1 : 0) +
        ' guest1_ms=' + guest1Ms + ' guest2_ms=' + guest2Ms +
        ' wasm_mem_mib=' + wasmMemMiB + ' max_rss_mib=' + maxRssMiB
    );
    if (!same) {
        writeFileSync(c2, b2);
        process.exit(1);
    }
} catch (e) {
    console.error('fixpoint error: ' + (e && e.message ? e.message : e));
    process.exit(1);
}
