import { inflateRawSync } from 'node:zlib';

const CRC_TABLE = (() => {
    const t = new Uint32Array(256);
    for (let n = 0; n < 256; n++) {
        let c = n;
        for (let k = 0; k < 8; k++) {
            c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
        }
        t[n] = c >>> 0;
    }
    return t;
})();

export function crc32(data) {
    let c = 0xffffffff;
    for (let i = 0; i < data.length; i++) {
        c = CRC_TABLE[(c ^ data[i]) & 0xff] ^ (c >>> 8);
    }
    return (c ^ 0xffffffff) >>> 0;
}

function u16(v) {
    const b = Buffer.alloc(2);
    b.writeUInt16LE(v & 0xffff);
    return b;
}

function u32(v) {
    const b = Buffer.alloc(4);
    b.writeUInt32LE(v >>> 0);
    return b;
}

export function writeZipStore(entries) {
    const locals = [];
    const centrals = [];
    let offset = 0;
    for (const e of entries) {
        const name = Buffer.from(e.name, 'utf8');
        const data = Buffer.from(e.data);
        const crc = crc32(data);
        const local = Buffer.concat([
            u32(0x04034b50),
            u16(20),
            u16(0),
            u16(0),
            u16(0),
            u16(0),
            u32(crc),
            u32(data.length),
            u32(data.length),
            u16(name.length),
            u16(0),
            name,
            data,
        ]);
        locals.push(local);
        centrals.push(
            Buffer.concat([
                u32(0x02014b50),
                u16(20),
                u16(20),
                u16(0),
                u16(0),
                u16(0),
                u16(0),
                u32(crc),
                u32(data.length),
                u32(data.length),
                u16(name.length),
                u16(0),
                u16(0),
                u16(0),
                u16(0),
                u32(0),
                u32(offset),
                name,
            ]),
        );
        offset += local.length;
    }
    const central = Buffer.concat(centrals);
    const eocd = Buffer.concat([
        u32(0x06054b50),
        u16(0),
        u16(0),
        u16(entries.length),
        u16(entries.length),
        u32(central.length),
        u32(offset),
        u16(0),
    ]);
    return Buffer.concat([...locals, central, eocd]);
}

function readU16(buf, p) {
    return buf.readUInt16LE(p);
}

function readU32(buf, p) {
    return buf.readUInt32LE(p);
}

function readU64(buf, p) {
    return Number(buf.readBigUInt64LE(p));
}

export function readZip(bytes) {
    const buf = Buffer.from(bytes);
    let eocd = -1;
    for (let i = buf.length - 22; i >= 0; i--) {
        if (readU32(buf, i) === 0x06054b50) {
            eocd = i;
            break;
        }
    }
    if (eocd < 0) {
        throw new Error('zip: EOCD fehlt');
    }
    const count = readU16(buf, eocd + 10);
    let p = readU32(buf, eocd + 16);
    const out = new Map();
    for (let i = 0; i < count; i++) {
        if (readU32(buf, p) !== 0x02014b50) {
            throw new Error('zip: central-header ungueltig');
        }
        const method = readU16(buf, p + 10);
        let csize = readU32(buf, p + 20);
        let usize = readU32(buf, p + 24);
        const nameLen = readU16(buf, p + 28);
        const extraLen = readU16(buf, p + 30);
        const commentLen = readU16(buf, p + 32);
        let localOff = readU32(buf, p + 42);
        const name = buf.toString('utf8', p + 46, p + 46 + nameLen);
        if (csize === 0xffffffff || usize === 0xffffffff || localOff === 0xffffffff) {
            let e = p + 46 + nameLen;
            const end = e + extraLen;
            while (e + 4 <= end) {
                const id = readU16(buf, e);
                const size = readU16(buf, e + 2);
                if (id === 0x0001) {
                    let q = e + 4;
                    if (usize === 0xffffffff) {
                        usize = readU64(buf, q);
                        q += 8;
                    }
                    if (csize === 0xffffffff) {
                        csize = readU64(buf, q);
                        q += 8;
                    }
                    if (localOff === 0xffffffff) {
                        localOff = readU64(buf, q);
                        q += 8;
                    }
                    break;
                }
                e += 4 + size;
            }
        }
        const lNameLen = readU16(buf, localOff + 26);
        const lExtraLen = readU16(buf, localOff + 28);
        const dataStart = localOff + 30 + lNameLen + lExtraLen;
        const raw = buf.subarray(dataStart, dataStart + csize);
        let data;
        if (method === 0) {
            data = Buffer.from(raw);
        } else if (method === 8) {
            data = inflateRawSync(raw);
        } else {
            throw new Error('zip: methode ' + method + ' nicht unterstuetzt');
        }
        if (data.length !== usize && method === 0) {
            throw new Error('zip: groesse passt nicht fuer ' + name);
        }
        out.set(name, data);
        p += 46 + nameLen + extraLen + commentLen;
    }
    return out;
}
