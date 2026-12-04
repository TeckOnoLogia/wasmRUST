import { readFileSync, writeFileSync } from 'node:fs';
import { compileInWorker } from './selfhost_compile_worker.mjs';

const [c1, c2, src, stackArg] = process.argv.slice(2);
if (!c1 || !c2 || !src) {
    console.error(
        'aufruf: node selfhost_fixpoint.mjs <c1.wasm> <c2.wasm> <source.rs> [stack-mb]'
    );
    process.exit(2);
}
const stackMb = Number(stackArg ?? 64);
try {
    const st2 = await compileInWorker(c1, src, c2, stackMb);
    const st3 = await compileInWorker(c2, src, c2 + '.3', stackMb);
    const len2 = st2.len;
    const len3 = st3.len;
    const b2 = readFileSync(c2);
    const b3 = readFileSync(c2 + '.3');
    const same = b2.length === b3.length && b2.equals(b3);
    console.log('len2=' + len2 + ' len3=' + len3 + ' FIXPOINT=' + (same ? 1 : 0));
    if (!same) {
        writeFileSync(c2, b2);
        process.exit(1);
    }
} catch (e) {
    console.error('fixpoint-fehler: ' + (e && e.message ? e.message : e));
    process.exit(1);
}
