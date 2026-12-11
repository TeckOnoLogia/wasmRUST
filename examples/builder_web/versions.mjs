// Lokale Projektversionen fuer den Browser-Builder (localStorage, keine Cloud).
// Maximal 8 Snapshots, harte Groessengrenze gegen Quota-Fehler.
const KEY = 'wasmrust.builder.versions.v1';
const MAX_VERSIONS = 8;
const MAX_BYTES = 4 * 1024 * 1024;

function store() {
    try {
        return typeof localStorage !== 'undefined' ? localStorage : null;
    } catch {
        return null;
    }
}

function safeFiles(files) {
    const out = {};
    if (!files || typeof files !== 'object') return out;
    for (const k of Object.keys(files)) {
        const p = String(k || '');
        if (!p || p.startsWith('/') || p.includes('..') || p.includes('\\')) continue;
        out[p] = String(files[k] ?? '');
    }
    return out;
}

export function listVersions() {
    const s = store();
    if (!s) return [];
    try {
        const raw = s.getItem(KEY);
        const a = raw ? JSON.parse(raw) : [];
        if (!Array.isArray(a)) return [];
        return a
            .filter((v) => v && typeof v === 'object' && typeof v.id === 'string' && v.files)
            .map((v) => ({
                id: String(v.id),
                at: String(v.at || ''),
                name: String(v.name || 'demo'),
                active: String(v.active || ''),
                files: safeFiles(v.files),
            }));
    } catch {
        return [];
    }
}

function writeVersions(versions) {
    const s = store();
    if (!s) throw new Error('localStorage nicht verfuegbar');
    const text = JSON.stringify(versions);
    if (text.length > MAX_BYTES) throw new Error('versionen zu gross (limit ' + MAX_BYTES + ' B)');
    s.setItem(KEY, text);
}

export function saveVersion(snapshot) {
    const files = safeFiles(snapshot && snapshot.files);
    if (Object.keys(files).length === 0) throw new Error('leeres projekt');
    const v = {
        id: 'v' + Date.now().toString(36) + '-' + Math.random().toString(36).slice(2, 7),
        at: new Date().toISOString(),
        name: String((snapshot && snapshot.name) || 'demo'),
        active: String((snapshot && snapshot.active) || Object.keys(files).sort()[0] || ''),
        files,
    };
    const versions = listVersions();
    versions.unshift(v);
    while (versions.length > MAX_VERSIONS) versions.pop();
    try {
        writeVersions(versions);
    } catch (e) {
        // Quota: aelteste Versionen verwerfen und erneut versuchen.
        while (versions.length > 1) {
            versions.pop();
            try {
                writeVersions(versions);
                return v;
            } catch {}
        }
        throw e;
    }
    return v;
}

export function getVersion(id) {
    return listVersions().find((v) => v.id === id) || null;
}

export function deleteVersion(id) {
    const versions = listVersions().filter((v) => v.id !== id);
    writeVersions(versions);
}

export function clearVersions() {
    const s = store();
    if (!s) return;
    try {
        s.removeItem(KEY);
    } catch {}
}

export function importVersions(text) {
    let obj;
    try {
        obj = JSON.parse(text);
    } catch {
        return { ok: false, error: 'json' };
    }
    if (!obj || obj.kind !== 'wasmrust-builder-versions' || !Array.isArray(obj.versions)) {
        return { ok: false, error: 'format' };
    }
    const versions = [];
    for (const v of obj.versions) {
        if (!v || typeof v !== 'object' || !v.files) continue;
        const files = safeFiles(v.files);
        if (Object.keys(files).length === 0) continue;
        versions.push({
            id: String(v.id || 'v' + Date.now().toString(36) + '-' + Math.random().toString(36).slice(2, 7)),
            at: String(v.at || ''),
            name: String(v.name || 'demo'),
            active: String(v.active || Object.keys(files).sort()[0] || ''),
            files,
        });
        if (versions.length >= MAX_VERSIONS) break;
    }
    if (versions.length === 0) return { ok: false, error: 'empty' };
    try {
        writeVersions(versions);
    } catch (e) {
        return { ok: false, error: String((e && e.message) || e) };
    }
    return { ok: true, count: versions.length };
}

export function exportVersions() {
    return JSON.stringify(
        {
            schema: 1,
            kind: 'wasmrust-builder-versions',
            generated: new Date().toISOString(),
            versions: listVersions(),
        },
        null,
        2
    );
}
