import { parentPort, workerData } from 'node:worker_threads';
import { readFileSync } from 'node:fs';
import { createRunner } from './rust_runner.mjs';
import { buildProjectFromZip } from './selfhost_build.mjs';

const runner = await createRunner(new Uint8Array(readFileSync(workerData.compilerWasm)));

parentPort.on('message', async (msg) => {
    try {
        const out = await buildProjectFromZip(runner, msg.body, { name: msg.name });
        parentPort.postMessage({
            id: msg.id,
            ok: true,
            zip: out.zip,
            name: out.name,
            bytes: out.wasm.length,
        });
    } catch (e) {
        parentPort.postMessage({
            id: msg.id,
            ok: false,
            error: String(e && e.message ? e.message : e),
        });
    }
});
