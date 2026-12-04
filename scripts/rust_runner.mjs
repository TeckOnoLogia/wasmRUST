export class RunnerError extends Error {
    constructor(msg) {
        super(msg);
        this.name = 'RunnerError';
    }
}

export async function loadRunner(
    url = new URL('./compiler.wasm', import.meta.url),
    options = {}
) {
    const res = await fetch(url);
    if (!res.ok) throw new RunnerError('compiler.wasm: HTTP ' + res.status);
    return createRunner(new Uint8Array(await res.arrayBuffer()), options);
}

export async function createRunner(source, options = {}) {
    let bytes;
    if (source instanceof Uint8Array) {
        bytes = source;
    } else if (source instanceof ArrayBuffer) {
        bytes = new Uint8Array(source);
    } else if (source instanceof WebAssembly.Module) {
        bytes = source;
    } else {
        throw new RunnerError('runner: expected wasm bytes, an ArrayBuffer, or a WebAssembly.Module');
    }
    const { instance } = await WebAssembly.instantiate(bytes, options.imports ?? {});
    const e = instance.exports;
    const enc = new TextEncoder();
    const dec = new TextDecoder();
    const maxSourceBytes = options.maxSourceBytes ?? 0;
    const maxWasmBytes = options.maxWasmBytes ?? 0;
    const maxMemoryBytes = options.maxMemoryBytes ?? 0;

    function memBytes() {
        return e.memory ? e.memory.buffer.byteLength : 0;
    }

    function checkMemory() {
        if (maxMemoryBytes > 0 && memBytes() > maxMemoryBytes) {
            throw new RunnerError(
                'wasm memory too large: ' + memBytes() + ' > ' + maxMemoryBytes + ' bytes'
            );
        }
    }

    function readStr(ptr, len) {
        return dec.decode(new Uint8Array(e.memory.buffer, ptr >>> 0, len >>> 0));
    }

    function alloc(size) {
        return e.alloc(Math.max(size, 1) >>> 0) >>> 0;
    }

    function compile(src) {
        const text = enc.encode(src);
        if (maxSourceBytes > 0 && text.length > maxSourceBytes) {
            throw new RunnerError(
                'source too large: ' + text.length + ' > ' + maxSourceBytes + ' bytes'
            );
        }
        const ptr = alloc(text.length);
        new Uint8Array(e.memory.buffer, ptr, text.length).set(text);
        const r = e.compile_source(ptr, text.length);
        if ((r[0] >>> 0) !== 1) {
            throw new RunnerError(readStr(r[4], r[5]));
        }
        const len = r[2] >>> 0;
        const base = r[1] >>> 0;
        const out = new Uint8Array(len);
        out.set(new Uint8Array(e.memory.buffer, base, len));
        if (maxWasmBytes > 0 && out.length > maxWasmBytes) {
            throw new RunnerError(
                'wasm too large: ' + out.length + ' > ' + maxWasmBytes + ' bytes'
            );
        }
        checkMemory();
        return out;
    }

    async function instantiate(wasmBytes, imports = {}) {
        const m = await WebAssembly.instantiate(wasmBytes, imports);
        return m.instance;
    }

    async function run(src, exportName = 'run', args = [], imports = {}) {
        const wasm = compile(src);
        const inst = await instantiate(wasm, imports);
        const f = inst.exports[exportName];
        if (typeof f !== 'function') {
            throw new RunnerError(`export '${exportName}' missing`);
        }
        const value = f(...args);
        checkMemory();
        return value;
    }

    async function evalNumber(body, n = 0) {
        const src = `#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 {\n${body}\n}\n`;
        return run(src, 'run', [n]);
    }

    return { compile, instantiate, run, evalNumber, instance, exports: e };
}
