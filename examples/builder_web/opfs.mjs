// OPFS-Projektpersistenz fuer den serverlosen Builder (Fallback: localStorage).
export function opfsAvailable() {
    return (
        typeof navigator !== 'undefined' &&
        !!navigator.storage &&
        typeof navigator.storage.getDirectory === 'function'
    );
}

function safeParts(path) {
    const raw = String(path || '').replace(/\\/g, '/');
    if (raw.startsWith('/')) throw new Error('unsicherer pfad: ' + raw);
    const parts = raw.split('/').filter((s) => s.length > 0);
    if (parts.length === 0) throw new Error('leerer pfad');
    for (const p of parts) {
        if (p === '.' || p === '..') throw new Error('unsicherer pfad: ' + raw);
    }
    return parts;
}

async function projectDir(prefix) {
    const root = await navigator.storage.getDirectory();
    const base = await root.getDirectoryHandle('wasmrust-builder', { create: true });
    return base.getDirectoryHandle(prefix, { create: true });
}

async function baseDir() {
    const root = await navigator.storage.getDirectory();
    return root.getDirectoryHandle('wasmrust-builder', { create: true });
}

async function writeText(dir, parts, text) {
    let d = dir;
    for (let i = 0; i < parts.length - 1; i++) {
        d = await d.getDirectoryHandle(parts[i], { create: true });
    }
    const fh = await d.getFileHandle(parts[parts.length - 1], { create: true });
    const w = await fh.createWritable();
    await w.write(text);
    await w.close();
}

async function clearDir(dir) {
    const names = [];
    for await (const name of dir.keys()) names.push(name);
    for (const name of names) await dir.removeEntry(name, { recursive: true });
}

async function readTree(dir, rel, out) {
    for await (const [name, handle] of dir.entries()) {
        const path = rel ? rel + '/' + name : name;
        if (handle.kind === 'directory') {
            await readTree(handle, path, out);
        } else if (name.endsWith('.rs')) {
            const file = await handle.getFile();
            out[path] = await file.text();
        }
    }
}

export async function saveProject(prefix, files, meta) {
    const dir = await projectDir(prefix);
    await clearDir(dir);
    for (const path of Object.keys(files)) {
        await writeText(dir, safeParts(path), String(files[path] ?? ''));
    }
    if (meta) await writeText(dir, ['meta.json'], JSON.stringify(meta));
}

export async function loadProject(prefix) {
    const dir = await projectDir(prefix);
    const files = {};
    await readTree(dir, '', files);
    let meta = null;
    try {
        const fh = await dir.getFileHandle('meta.json');
        meta = JSON.parse(await (await fh.getFile()).text());
    } catch {}
    return { files, meta };
}

export async function deleteProject(prefix) {
    try {
        const base = await baseDir();
        await base.removeEntry(prefix, { recursive: true });
    } catch {}
}
