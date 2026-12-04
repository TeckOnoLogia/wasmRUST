// B3b: Browser-VFS-Mount ueber die wasmrustwasm-VFS-ABI
// (Kopfzeiger bei Adresse 1000, Knoten = 20 Bytes
//  [next, name_ptr, name_len, data_ptr, data_len]; Daten im Modul-Speicher).
// Backends: OPFS (navigator.storage.getDirectory) oder In-Memory.
const HEAD = 1000;
const NODE_SIZE = 20;
const enc = new TextEncoder();
const dec = new TextDecoder();

function memU8(e) {
    return new Uint8Array(e.memory.buffer);
}

function readU32(e, addr) {
    return new DataView(e.memory.buffer).getUint32(addr, true);
}

function writeU32(e, addr, value) {
    new DataView(e.memory.buffer).setUint32(addr, value >>> 0, true);
}

export function seedVfs(instance, entries) {
    const e = instance.exports;
    if (!e.memory) throw new Error('vfs: modul exportiert kein memory');
    if (typeof e.alloc !== 'function') throw new Error('vfs: modul exportiert kein alloc');
    let seeded = 0;
    for (const ent of entries) {
        const path = String(ent.path || '');
        if (!path || path.indexOf('..') >= 0 || path.startsWith('/')) {
            throw new Error('vfs: unsicherer pfad: ' + path);
        }
        const data = ent.data instanceof Uint8Array ? ent.data : new Uint8Array(ent.data || []);
        const nb = enc.encode(path);
        const np = e.alloc(nb.length) >>> 0;
        memU8(e).set(nb, np);
        const dp = e.alloc(Math.max(data.length, 1)) >>> 0;
        memU8(e).set(data, dp);
        const node = e.alloc(NODE_SIZE) >>> 0;
        const head = readU32(e, HEAD);
        writeU32(e, node + 0, head);
        writeU32(e, node + 4, np);
        writeU32(e, node + 8, nb.length);
        writeU32(e, node + 12, dp);
        writeU32(e, node + 16, data.length);
        writeU32(e, HEAD, node);
        seeded += 1;
    }
    return seeded;
}

export function flushVfs(instance) {
    const e = instance.exports;
    if (!e.memory) throw new Error('vfs: modul exportiert kein memory');
    const out = [];
    let node = readU32(e, HEAD);
    let guard = 0;
    while (node !== 0 && guard < 100000) {
        const next = readU32(e, node + 0);
        const np = readU32(e, node + 4);
        const nl = readU32(e, node + 8);
        const dp = readU32(e, node + 12);
        const dl = readU32(e, node + 16);
        const path = dec.decode(memU8(e).slice(np, np + nl));
        if (!path || path.indexOf('..') >= 0 || path.startsWith('/')) {
            throw new Error('vfs: unsicherer pfad im speicher: ' + path);
        }
        const data = new Uint8Array(dl);
        data.set(memU8(e).slice(dp, dp + dl));
        out.push({ path, data });
        node = next;
        guard += 1;
    }
    if (guard >= 100000) throw new Error('vfs: knotenliste zu lang (zyklus?)');
    return out;
}

function splitPath(path) {
    return String(path)
        .split('/')
        .filter((p) => p.length > 0);
}

export function opfsAvailable() {
    return !!(typeof navigator !== 'undefined' && navigator.storage && navigator.storage.getDirectory);
}

async function opfsRoot(prefix) {
    if (!opfsAvailable()) throw new Error('OPFS nicht verfuegbar');
    let dir = await navigator.storage.getDirectory();
    for (const part of splitPath(prefix || '')) {
        dir = await dir.getDirectoryHandle(part, { create: true });
    }
    return dir;
}

export async function loadOpfs(prefix) {
    const root = await opfsRoot(prefix);
    const out = [];
    async function walk(dir, rel) {
        for await (const [name, handle] of dir.entries()) {
            const path = rel ? rel + '/' + name : name;
            if (handle.kind === 'file') {
                const file = await handle.getFile();
                out.push({ path, data: new Uint8Array(await file.arrayBuffer()) });
            } else {
                await walk(handle, path);
            }
        }
    }
    await walk(root, '');
    return out;
}

export async function saveOpfs(entries, prefix) {
    const root = await opfsRoot(prefix);
    let written = 0;
    for (const ent of entries) {
        const parts = splitPath(ent.path);
        if (parts.length === 0) continue;
        let dir = root;
        for (let i = 0; i + 1 < parts.length; i++) {
            dir = await dir.getDirectoryHandle(parts[i], { create: true });
        }
        const fh = await dir.getFileHandle(parts[parts.length - 1], { create: true });
        const w = await fh.createWritable();
        const data = ent.data instanceof Uint8Array ? ent.data : new Uint8Array(ent.data || []);
        await w.write(data);
        await w.close();
        written += 1;
    }
    return written;
}
