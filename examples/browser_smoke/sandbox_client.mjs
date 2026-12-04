// H2: sandboxed iframe + Capability-Grant-Test.
export async function runSandboxTests(source) {
    const iframe = document.createElement('iframe');
    iframe.setAttribute('sandbox', 'allow-scripts');
    iframe.src = '/sandbox_frame.html';
    iframe.style.width = '1px';
    iframe.style.height = '1px';
    iframe.style.border = '0';
    document.body.appendChild(iframe);

    const pending = new Map();
    let readyResolve = null;
    const ready = new Promise((r) => (readyResolve = r));
    let seq = 0;

    function onMsg(ev) {
        if (ev.source !== iframe.contentWindow) return;
        const m = ev.data || {};
        if (m.type === 'ready') {
            if (readyResolve) readyResolve(true);
            return;
        }
        const ent = pending.get(m.reqId);
        if (!ent) return;
        if (m.type === 'done') {
            pending.delete(m.reqId);
            ent.resolve(m);
        } else if (m.type === 'error') {
            pending.delete(m.reqId);
            ent.reject(new Error(m.error || 'sandbox-fehler'));
        }
    }
    window.addEventListener('message', onMsg);

    function send(msg) {
        iframe.contentWindow.postMessage(msg, '*');
    }
    function request(msg) {
        return new Promise((resolve, reject) => {
            const reqId = ++seq;
            pending.set(reqId, { resolve, reject });
            send({ ...msg, reqId });
        });
    }

    try {
        const readyOk = await Promise.race([
            ready,
            new Promise((_, reject) => setTimeout(() => reject(new Error('sandbox: kein ready')), 15000)),
        ]);
        let capDenied = false;
        let deniedError = '';
        try {
            await request({ type: 'build', token: 'falsch', source });
        } catch (e) {
            deniedError = String((e && e.message) || e);
            capDenied = deniedError.indexOf('capability') >= 0;
        }
        send({ type: 'grant', token: 'secret-token' });
        const built = await request({ type: 'build', token: 'secret-token', source });
        let run5 = null;
        let valid = false;
        if (built.wasm) {
            valid = WebAssembly.validate(built.wasm);
            const m = await WebAssembly.instantiate(built.wasm, {});
            run5 = m.instance.exports.run(5);
        }
        let isolated = false;
        try {
            const d = iframe.contentWindow.document;
            isolated = !d;
        } catch (e) {
            isolated = true;
        }
        const ok =
            readyOk === true && capDenied && !!built.wasm && run5 === 36 && valid && isolated;
        return {
            ok,
            readyOk: readyOk === true,
            capDenied,
            deniedError,
            run5,
            valid,
            isolated,
            compileMs: built.compileMs,
        };
    } finally {
        window.removeEventListener('message', onMsg);
        iframe.remove();
    }
}
