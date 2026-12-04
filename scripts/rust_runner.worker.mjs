import { createRunner } from './rust_runner.mjs';

let runner = null;

self.onmessage = async (event) => {
    const msg = event.data;
    try {
        if (msg.type === 'init') {
            runner = await createRunner(new Uint8Array(msg.wasm));
            self.postMessage({ type: 'ready' });
            return;
        }
        if (runner === null) {
            throw new Error('runner nicht initialisiert');
        }
        if (msg.type === 'compile') {
            const bytes = runner.compile(msg.source);
            self.postMessage({ type: 'compiled', id: msg.id, bytes });
            return;
        }
        if (msg.type === 'run') {
            const value = await runner.run(msg.source, msg.exportName ?? 'run', msg.args ?? []);
            self.postMessage({ type: 'result', id: msg.id, value });
            return;
        }
        if (msg.type === 'eval') {
            const value = await runner.evalNumber(msg.body, msg.n ?? 0);
            self.postMessage({ type: 'result', id: msg.id, value });
            return;
        }
        throw new Error('unbekannter befehl: ' + msg.type);
    } catch (e) {
        self.postMessage({
            type: 'error',
            id: msg.id,
            error: String(e && e.message ? e.message : e),
        });
    }
};
