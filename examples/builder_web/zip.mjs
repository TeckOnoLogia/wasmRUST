// Store-only ZIP (Methode 0) fuer Projekt-Import/-Export im Browser.
const CRC_TABLE = (() => {
    const t = new Uint32Array(256);
    for (let n = 0; n < 256; n++) {
        let c = n;
        for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
        t[n] = c >>> 0;
    }
    return t;
})();

export function crc32(bytes) {
    let c = 0xffffffff;
    for (let i = 0; i < bytes.length; i++) c = CRC_TABLE[(c ^ bytes[i]) & 0xff] ^ (c >>> 8);
    return (c ^ 0xffffffff) >>> 0;
}

function u16(v) {
    return new Uint8Array([v & 0xff, (v >>> 8) & 0xff]);
}

function u32(v) {
    return new Uint8Array([v & 0xff, (v >>> 8) & 0xff, (v >>> 16) & 0xff, (v >>> 24) & 0xff]);
}

function utf8(s) {
    return new TextEncoder().encode(s);
}

export function zipStore(files) {
    const chunks = [];
    const central = [];
    let offset = 0;
    for (const f of files) {
        const name = utf8(f.path);
        const data = f.data instanceof Uint8Array ? f.data : utf8(String(f.data ?? ''));
        const crc = crc32(data);
        const head = [
            u32(0x04034b50), u16(20), u16(0), u16(0), u16(0), u16(0x21),
            u32(crc), u32(data.length), u32(data.length), u16(name.length), u16(0),
        ];
        chunks.push(...head, name, data);
        central.push({
            name,
            crc,
            size: data.length,
            offset,
        });
        offset += 30 + name.length + data.length;
    }
    const cdStart = offset;
    for (const e of central) {
        chunks.push(
            u32(0x02014b50), u16(20), u16(20), u16(0), u16(0), u16(0), u16(0x21),
            u32(e.crc), u32(e.size), u32(e.size), u16(e.name.length), u16(0), u16(0),
            u16(0), u16(0), u32(0), u32(e.offset), e.name
        );
        offset += 46 + e.name.length;
    }
    chunks.push(
        u32(0x06054b50), u16(0), u16(0), u16(central.length), u16(central.length),
        u32(offset - cdStart), u32(cdStart), u16(0)
    );
    let total = 0;
    for (const c of chunks) total += c.length;
    const out = new Uint8Array(total);
    let p = 0;
    for (const c of chunks) {
        out.set(c, p);
        p += c.length;
    }
    return out;
}

export function unzipStore(buf) {
    const b = buf instanceof Uint8Array ? buf : new Uint8Array(buf);
    const dv = new DataView(b.buffer, b.byteOffset, b.byteLength);
    let eocd = -1;
    const min = Math.max(0, b.length - 65557);
    for (let i = b.length - 22; i >= min; i--) {
        if (dv.getUint32(i, true) === 0x06054b50) {
            eocd = i;
            break;
        }
    }
    if (eocd < 0) throw new Error('zip: EOCD fehlt');
    const count = dv.getUint16(eocd + 10, true);
    let p = dv.getUint32(eocd + 16, true);
    const out = {};
    for (let i = 0; i < count; i++) {
        if (dv.getUint32(p, true) !== 0x02014b50) throw new Error('zip: central-header ungueltig');
        const method = dv.getUint16(p + 10, true);
        if (method !== 0) throw new Error('zip: nur store (methode 0) unterstuetzt');
        const crc = dv.getUint32(p + 16, true);
        const size = dv.getUint32(p + 20, true);
        const nameLen = dv.getUint16(p + 28, true);
        const extraLen = dv.getUint16(p + 30, true);
        const commentLen = dv.getUint16(p + 32, true);
        const localOff = dv.getUint32(p + 42, true);
        const name = new TextDecoder().decode(b.subarray(p + 46, p + 46 + nameLen));
        if (name.startsWith('/') || name.includes('..')) throw new Error('zip: unsicherer pfad: ' + name);
        p += 46 + nameLen + extraLen + commentLen;
        if (dv.getUint32(localOff, true) !== 0x04034b50) throw new Error('zip: local-header ungueltig');
        const lName = dv.getUint16(localOff + 26, true);
        const lExtra = dv.getUint16(localOff + 28, true);
        const start = localOff + 30 + lName + lExtra;
        const data = b.subarray(start, start + size);
        if (crc32(data) !== crc) throw new Error('zip: CRC falsch fuer ' + name);
        out[name] = data;
    }
    return out;
}
