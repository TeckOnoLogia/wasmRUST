import { Worker } from 'node:worker_threads';

const argv = process.argv.slice(2);
if (argv.length < 3) {
    console.error(
        'aufruf: node selfhost_compile_worker.mjs <compiler.wasm> <in.rs> <out.wasm> [--stack-mb n]'
    );
    process.exit(2);
}
const [compilerWasm, srcPath, outPath] = argv;
let stackMb = 64;
for (let i = 3; i < argv.length; i++) {
    if (argv[i] === '--stack-mb') {
        stackMb = Math.max(1, Number(argv[++i]));
    }
}

export function compileInWorker(wasm, source, out, stack) {
    return new Promise((resolve, reject) => {
        const worker = new Worker(new URL('./selfhost_worker.mjs', import.meta.url), {
            workerData: { compilerWasm: wasm, srcPath: source, outPath: out },
            resourceLimits: { stackSizeMb: stack },
        });
        worker.once('message', (msg) => {
            worker.terminate();
            if (msg.ok) resolve(msg);
            else reject(new Error(msg.error));
        });
        worker.once('error', (err) => {
            worker.terminate();
            reject(err);
        });
    });
}

const isMain = import.meta.url === new URL('file://' + process.argv[1]).href;
if (isMain) {
    try {
        const st = await compileInWorker(compilerWasm, srcPath, outPath, stackMb);
        const mem = Math.round(st.wasmMem / (1024 * 1024));
        const rss = Math.round(st.maxRssKb / 1024);
        console.log(
            'OK ' + st.len + ' bytes -> ' + outPath +
            ' (wasm-mem=' + mem + ' MiB, maxRSS=' + rss + ' MiB)'
        );
    } catch (e) {
        console.error(String(e && e.message ? e.message : e));
        process.exit(1);
    }
}
