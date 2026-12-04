// B3c: Chunked Upload + Preview des Build-Ergebnisses im Browser.
export async function readFileChunked(file, chunkSize, onProgress) {
    const total = file.size >>> 0;
    const size = Math.max(1, chunkSize | 0);
    const parts = [];
    let offset = 0;
    let chunks = 0;
    while (offset < total) {
        const end = Math.min(offset + size, total);
        const buf = await file.slice(offset, end).arrayBuffer();
        parts.push(new Uint8Array(buf));
        offset = end;
        chunks += 1;
        if (onProgress) onProgress({ chunks, offset, total });
    }
    const out = new Uint8Array(total);
    let at = 0;
    for (const p of parts) {
        out.set(p, at);
        at += p.length;
    }
    return { bytes: out, chunks, total };
}

export async function previewWasm(wasmBytes, downloadName = 'result.wasm') {
    const blob = new Blob([wasmBytes], { type: 'application/wasm' });
    const url = URL.createObjectURL(blob);
    const resp = await fetch(url);
    const back = new Uint8Array(await resp.arrayBuffer());
    const magic =
        back.length >= 4 &&
        back[0] === 0x00 &&
        back[1] === 0x61 &&
        back[2] === 0x73 &&
        back[3] === 0x6d;
    const valid = magic && WebAssembly.validate(back);
    let instance = null;
    if (valid) {
        const m = await WebAssembly.instantiate(back, {});
        instance = m.instance;
    }
    return {
        url,
        downloadName,
        bytes: back.length,
        magic,
        valid,
        instance,
    };
}
