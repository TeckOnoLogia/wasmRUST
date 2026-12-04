// B3a: Browser-Build-Client mit Progress und Abbruch.
// Der Worker kompiliert synchron; cancel() beendet den Worker hart (Terminate),
// laufende Auftraege werden mit 'abgebrochen' abgelehnt, danach wird ein
// frischer Worker erzeugt.
export class BuildAbortError extends Error {
    constructor(msg) {
        super(msg || 'abgebrochen');
        this.name = 'BuildAbortError';
    }
}

export function createBrowserBuilder(workerUrl = '/build_worker.mjs') {
    let worker = null;
    let seq = 0;
    const pending = new Map();

    function spawn() {
        const w = new Worker(workerUrl, { type: 'module' });
        w.onmessage = (ev) => {
            const msg = ev.data || {};
            const ent = pending.get(msg.id);
            if (!ent) return;
            if (msg.type === 'progress') {
                if (ent.onProgress) ent.onProgress(msg.phase);
                return;
            }
            pending.delete(msg.id);
            if (msg.type === 'done' && msg.ok) {
                ent.resolve({
                    wasm: msg.wasm,
                    compileMs: msg.compileMs,
                    guestMemoryBytes: msg.guestMemoryBytes,
                    initialMemoryBytes: msg.initialMemoryBytes,
                    peakMemoryBytes: msg.peakMemoryBytes,
                });
            } else {
                ent.reject(new Error(msg.error || 'worker-build fehlgeschlagen'));
            }
        };
        w.onerror = (ev) => {
            const err = new Error('worker: ' + String((ev && ev.message) || ev));
            for (const [, ent] of pending) ent.reject(err);
            pending.clear();
        };
        return w;
    }

    function ensure() {
        if (!worker) worker = spawn();
        return worker;
    }

    return {
        build(source, onProgress) {
            const w = ensure();
            const id = ++seq;
            return new Promise((resolve, reject) => {
                pending.set(id, { resolve, reject, onProgress });
                w.postMessage({ type: 'build', id, source });
            });
        },
        cancel() {
            const w = worker;
            worker = null;
            if (w) w.terminate();
            for (const [, ent] of pending) ent.reject(new BuildAbortError('abgebrochen'));
            pending.clear();
        },
        terminate() {
            if (worker) worker.terminate();
            worker = null;
            pending.clear();
        },
        get busy() {
            return pending.size > 0;
        },
    };
}
