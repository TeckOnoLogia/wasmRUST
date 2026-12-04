import { createRunner } from '/rust_runner.mjs';

let runner = null;
let ready = null;
let initialMemoryBytes = 0;

function post(msg, transfer) {
    if (transfer) {
        self.postMessage(msg, transfer);
    } else {
        self.postMessage(msg);
    }
}

async function ensureRunner(id) {
    if (!ready) {
        ready = (async () => {
            post({ type: 'progress', id, phase: 'loading-compiler' });
            const resp = await fetch('/compiler.wasm');
            if (!resp.ok) throw new Error('compiler.wasm: HTTP ' + resp.status);
            const bytes = await resp.arrayBuffer();
            runner = await createRunner(new Uint8Array(bytes));
            initialMemoryBytes = runner.instance.exports.memory
                ? runner.instance.exports.memory.buffer.byteLength
                : 0;
            return runner;
        })();
    }
    return ready;
}

self.onmessage = async (ev) => {
    const msg = ev.data || {};
    if (msg.type !== 'build') {
        post({ type: 'error', id: msg.id, ok: false, error: 'unbekannter auftrag' });
        return;
    }
    try {
        const r = await ensureRunner(msg.id);
        post({ type: 'progress', id: msg.id, phase: 'compiling' });
        const t0 = performance.now();
        const wasm = r.compile(msg.source);
        const ms = performance.now() - t0;
        const mem = r.instance.exports.memory ? r.instance.exports.memory.buffer.byteLength : 0;
        post(
            {
                type: 'done',
                id: msg.id,
                ok: true,
                wasm,
                compileMs: ms,
                guestMemoryBytes: mem,
                peakMemoryBytes: mem,
                initialMemoryBytes,
            },
            [wasm.buffer]
        );
    } catch (e) {
        post({ type: 'error', id: msg.id, ok: false, error: String((e && e.stack) || e) });
    }
};
