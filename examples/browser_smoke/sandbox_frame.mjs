import { createRunner } from '/rust_runner.mjs';

let token = '';
let runner = null;
let ready = null;

async function ensureRunner() {
    if (!ready) {
        ready = (async () => {
            const resp = await fetch('/compiler.wasm');
            if (!resp.ok) throw new Error('compiler.wasm: HTTP ' + resp.status);
            const bytes = await resp.arrayBuffer();
            runner = await createRunner(new Uint8Array(bytes));
            return runner;
        })();
    }
    return ready;
}

function reply(msg, transfer) {
    if (transfer) parent.postMessage(msg, '*', transfer);
    else parent.postMessage(msg, '*');
}

parent.postMessage({ type: 'ready' }, '*');

window.addEventListener('message', async (ev) => {
    const m = ev.data || {};
    if (m.type === 'grant') {
        token = String(m.token || '');
        reply({ type: 'granted' });
        return;
    }
    if (m.type !== 'build') return;
    if (!token || String(m.token || '') !== token) {
        reply({ type: 'error', reqId: m.reqId, error: 'capability verweigert' });
        return;
    }
    try {
        const r = await ensureRunner();
        const t0 = performance.now();
        const wasm = r.compile(String(m.source || ''));
        const ms = performance.now() - t0;
        reply({ type: 'done', reqId: m.reqId, wasm, compileMs: ms }, [wasm.buffer]);
    } catch (e) {
        reply({ type: 'error', reqId: m.reqId, error: String((e && e.message) || e) });
    }
});
