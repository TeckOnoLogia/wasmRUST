// Serverloser Build-Worker: laedt compiler.wasm einmal, kompiliert Quelltext
// im Worker (kein Node-/Build-Server). Meldet Fortschritt, Dauer und Speicher.
let cfg = null;
let runner = null;
let runnerPromise = null;
let initialMemoryBytes = 0;

function post(msg, transfer) {
    if (transfer) self.postMessage(msg, transfer);
    else self.postMessage(msg);
}

async function importRunner(urls) {
    let lastErr = null;
    for (const u of urls) {
        try {
            const mod = await import(u);
            return { mod, url: u };
        } catch (e) {
            lastErr = e;
        }
    }
    throw lastErr || new Error('kein runner-modul gefunden');
}

async function ensureRunner(id) {
    if (!runnerPromise) {
        runnerPromise = (async () => {
            if (!cfg) throw new Error('worker nicht initialisiert (init fehlt)');
            post({ type: 'progress', id, phase: 'loading-compiler' });
            const picked = await importRunner(cfg.runnerUrls);
            runner = await picked.mod.createRunner(new Uint8Array(cfg.compilerBytes));
            initialMemoryBytes = memoryBytes();
            post({ type: 'ready', id, initialMemoryBytes, runnerUrl: picked.url });
            return runner;
        })();
    }
    return runnerPromise;
}

function memoryBytes() {
    if (runner && runner.instance && runner.instance.exports.memory) {
        return runner.instance.exports.memory.buffer.byteLength;
    }
    return 0;
}

self.onmessage = async (ev) => {
    const msg = ev.data || {};
    if (msg.type === 'init') {
        cfg = {
            runnerUrls: Array.isArray(msg.runnerUrls)
                ? msg.runnerUrls.map(String).filter((u) => u.length > 0)
                : [String(msg.runnerUrl || '')].filter((u) => u.length > 0),
            compilerBytes: msg.compilerBytes,
        };
        runner = null;
        runnerPromise = null;
        initialMemoryBytes = 0;
        return;
    }
    if (msg.type !== 'build') {
        post({ type: 'error', id: msg.id, ok: false, error: 'unbekannter auftrag' });
        return;
    }
    try {
        await ensureRunner(msg.id);
        post({ type: 'progress', id: msg.id, phase: 'compiling' });
        const t0 = performance.now();
        const wasm = runner.compile(String(msg.source || ''));
        const compileMs = performance.now() - t0;
        const peakMemoryBytes = memoryBytes();
        post(
            {
                type: 'done',
                id: msg.id,
                ok: true,
                wasm,
                compileMs,
                initialMemoryBytes,
                peakMemoryBytes,
                inputBytes: String(msg.source || '').length,
            },
            [wasm.buffer]
        );
    } catch (e) {
        runnerPromise = null;
        post({ type: 'error', id: msg.id, ok: false, error: String((e && e.stack) || e) });
    }
};
