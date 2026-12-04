#!/usr/bin/env node
// Laedt/entpackt eine im Manifest gepinnte Toolchain (Default: zig 0.13.0).
// Keine Netzwerkzugriffe in Standardtests; dieses Skript ist der manuelle /
// CI-Downloader. Rust-CLI und Skript nutzen dasselbe Cache-Layout und dieselben
// SHA256-/Pfadregeln.
import { createHash } from 'node:crypto';
import {
    copyFileSync,
    createReadStream,
    existsSync,
    mkdirSync,
    lstatSync,
    mkdtempSync,
    readFileSync,
    readdirSync,
    renameSync,
    rmSync,
    writeFileSync,
} from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { execFileSync } from 'node:child_process';

function usage() {
    console.error(
        'gebrauch: node scripts/fetch_toolchain.mjs [--manifest toolchains/zig.json]\n' +
            '  [--cache-dir ~/.cache/wasmrustwasm/toolchains] [--host darwin-aarch64]\n' +
            '  [--offline] [--from-file archive] [--force] [--json] [--verify-only]'
    );
}

function opt(args, name, fallback = null) {
    const i = args.indexOf(name);
    if (i >= 0 && i + 1 < args.length) return args[i + 1];
    return fallback;
}

function hostKey() {
    if (process.platform === 'darwin') return process.arch === 'arm64' ? 'darwin-aarch64' : 'darwin-x86_64';
    if (process.platform === 'linux') return process.arch === 'arm64' ? 'linux-aarch64' : 'linux-x86_64';
    if (process.platform === 'win32') return process.arch === 'arm64' ? 'windows-aarch64' : 'windows-x86_64';
    return 'unknown';
}

function defaultCache() {
    if (process.env.WASMRUST_TOOLCHAIN_CACHE) return process.env.WASMRUST_TOOLCHAIN_CACHE;
    if (process.env.WASMRUST_TOOLCHAIN_DIR) return process.env.WASMRUST_TOOLCHAIN_DIR;
    if (process.env.XDG_CACHE_HOME) return join(process.env.XDG_CACHE_HOME, 'wasmrustwasm', 'toolchains');
    if (process.env.LOCALAPPDATA) return join(process.env.LOCALAPPDATA, 'wasmrustwasm', 'toolchains');
    return join(homedir(), '.cache', 'wasmrustwasm', 'toolchains');
}

function sha256File(path) {
    return new Promise((resolvePromise, reject) => {
        const h = createHash('sha256');
        let bytes = 0;
        const s = createReadStream(path);
        s.on('data', (d) => {
            h.update(d);
            bytes += d.length;
        });
        s.on('error', reject);
        s.on('end', () => resolvePromise({ sha256: h.digest('hex'), bytes }));
    });
}

function validateName(name) {
    if (!name || name.includes('\0') || name.includes('\\') || name.startsWith('/')) {
        throw new Error('archiv-name ungueltig: ' + name);
    }
    const parts = name.split('/').filter((p) => p !== '' && p !== '.');
    if (parts.some((p) => p === '..' || p.includes(':'))) {
        throw new Error('archiv-name unsicher: ' + name);
    }
    return parts;
}

function stripName(name, strip) {
    const parts = validateName(name);
    if (parts.length <= strip) return null;
    return parts.slice(strip).join('/');
}

function walk(root, rel = '') {
    const out = [];
    for (const name of readdirSync(join(root, rel)).sort()) {
        const p = join(root, rel, name);
        const r = rel ? rel + '/' + name : name;
        const st = lstatSync(p);
        if (st.isSymbolicLink()) throw new Error('symlink im archiv abgelehnt: ' + r);
        if (st.isDirectory()) out.push(...walk(root, r));
        else out.push({ path: r, bytes: st.size });
    }
    return out;
}

function validateListing(names, strip) {
    let total = 0;
    for (const n of names) {
        const clean = stripName(n, strip);
        if (clean === null) continue;
        total += 1;
        if (total > 100000) throw new Error('archiv zu viele eintraege');
    }
}

function extractZip(archive, dest, strip, root) {
    const names = execFileSync('unzip', ['-Z1', archive], {
        encoding: 'utf8',
        maxBuffer: 64 * 1024 * 1024,
    })
        .split(/\r?\n/)
        .filter(Boolean);
    validateListing(names, strip);
    const raw = mkdtempSync(join(tmpdir(), 'wasmrustwasm-unzip-'));
    try {
        execFileSync('unzip', ['-q', '-o', archive, '-d', raw], { stdio: 'pipe' });
        const entries = walk(raw);
        for (const e of entries) {
            let rel = e.path;
            if (strip > 0) {
                const first = rel.split('/')[0];
                if (root) {
                    // Manifest-root entfernen, sonst erste Komponente.
                    if (rel === root) continue;
                    if (!rel.startsWith(root + '/')) continue;
                    rel = rel.slice(root.length + 1);
                } else {
                    rel = rel.split('/').slice(strip).join('/');
                    if (!rel) continue;
                }
            }
            const target = join(dest, rel);
            mkdirSync(dirname(target), { recursive: true });
            copyFileSync(join(raw, e.path), target);
        }
    } finally {
        rmSync(raw, { recursive: true, force: true });
    }
}

function extractTarXz(archive, dest, strip) {
    const names = execFileSync('tar', ['-tJf', archive], {
        encoding: 'utf8',
        maxBuffer: 64 * 1024 * 1024,
    })
        .split(/\r?\n/)
        .filter(Boolean);
    validateListing(names, strip);
    execFileSync(
        'tar',
        ['-xJf', archive, '-C', dest, '--strip-components', String(strip)],
        { stdio: 'pipe', maxBuffer: 64 * 1024 * 1024 }
    );
}

async function download(url, dest) {
    if (url.startsWith('file://')) {
        copyFileSync(url.slice('file://'.length), dest);
        return;
    }
    if (!url.startsWith('https://')) throw new Error('download-url nicht unterstuetzt: ' + url);
    const res = await fetch(url, { signal: AbortSignal.timeout(900000), redirect: 'follow' });
    if (!res.ok) throw new Error('download ' + url + ': HTTP ' + res.status);
    const data = Buffer.from(await res.arrayBuffer());
    writeFileSync(dest, data);
}

function main() {
    const args = process.argv.slice(2);
    if (args.includes('--help') || args.includes('-h')) {
        usage();
        return 0;
    }
    const manifestPath = opt(args, '--manifest', join('toolchains', 'zig.json'));
    const cacheRoot = opt(args, '--cache-dir', defaultCache());
    const host = opt(args, '--host', hostKey());
    const offline = args.includes('--offline');
    const force = args.includes('--force');
    const json = args.includes('--json');
    const fromFile = opt(args, '--from-file');
    const verifyOnly = args.includes('--verify-only');
    const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));
    if (manifest.schema !== 1) throw new Error('manifest schema != 1');
    if (!manifest.license) throw new Error('manifest license fehlt');
    for (const key of ['kind', 'version']) {
        const v = String(manifest[key] || '');
        if (!/^[A-Za-z0-9._-]+$/.test(v) || v === '.' || v === '..') {
            throw new Error('manifest ' + key + ' unsicher: ' + v);
        }
    }
    if (!/^[a-z0-9-]+$/.test(String(host || ''))) throw new Error('host-key unsicher: ' + host);
    const entry = manifest.urls[host];
    if (!entry) throw new Error('host ' + host + ' nicht im manifest');
    if (!/^[0-9a-f]{64}$/i.test(entry.sha256 || '')) throw new Error('sha256 ungueltig');
    if (!Number.isFinite(entry.bytes) || entry.bytes <= 0 || entry.bytes > 512 * 1024 * 1024) {
        throw new Error('bytes ungueltig');
    }
    if (entry.archive !== 'zip' && entry.archive !== 'tar.xz') throw new Error('archivtyp ungueltig');
    const binParts = String(entry.binary || '').split('/');
    if (
        !entry.binary ||
        entry.binary.startsWith('/') ||
        entry.binary.includes('\\') ||
        binParts.some((p) => p === '..' || p === '')
    ) {
        throw new Error('binary-pfad unsicher');
    }
    const strip = Number(entry.strip_components ?? 1);
    if (!Number.isInteger(strip) || strip < 0 || strip > 4) throw new Error('strip_components ungueltig');
    if (verifyOnly) {
        const src = fromFile ?? opt(args, '--file', null);
        if (!src) throw new Error('--verify-only braucht --from-file');
        return sha256File(src).then((r) => {
            const ok = r.sha256 === entry.sha256.toLowerCase() && r.bytes === entry.bytes;
            const out = { ok, path: src, bytes: r.bytes, sha256: r.sha256, expected: entry };
            if (json) console.log(JSON.stringify(out, null, 2));
            else console.log(ok ? 'OK ' + r.sha256 + ' ' + r.bytes : 'FEHLER ' + JSON.stringify(out));
            return ok ? 0 : 1;
        });
    }
    const installDir = join(cacheRoot, manifest.kind + '-' + manifest.version, host);
    const binPath = join(installDir, entry.binary);
    if (existsSync(binPath) && !force) {
        const out = {
            ok: true,
            cached: true,
            kind: manifest.kind,
            version: manifest.version,
            host,
            path: installDir,
            binary: entry.binary,
            license: manifest.license,
        };
        if (json) console.log(JSON.stringify(out, null, 2));
        else console.log('ok: cached ' + installDir);
        return 0;
    }
    mkdirSync(cacheRoot, { recursive: true });
    const ext = entry.archive === 'zip' ? 'zip' : 'tar.xz';
    const archivePath = fromFile ?? join(cacheRoot, 'downloads', entry.sha256.toLowerCase() + '.' + ext);
    return (async () => {
        if (!fromFile) mkdirSync(dirname(archivePath), { recursive: true });
        if (!existsSync(archivePath)) {
            if (offline) throw new Error('offline: archiv fehlt im cache: ' + archivePath);
            await download(entry.url, archivePath + '.part');
            renameSync(archivePath + '.part', archivePath);
        }
        const got = await sha256File(archivePath);
        if (got.bytes !== entry.bytes || got.sha256 !== entry.sha256.toLowerCase()) {
            throw new Error('sha256/bytes falsch: ' + JSON.stringify(got));
        }
        const tmp = join(cacheRoot, '.tmp-' + manifest.kind + '-' + manifest.version + '-' + process.pid);
        rmSync(tmp, { recursive: true, force: true });
        mkdirSync(tmp, { recursive: true });
        if (entry.archive === 'zip') extractZip(archivePath, tmp, strip, entry.root ?? '');
        else extractTarXz(archivePath, tmp, strip);
        const entries = walk(tmp);
        if (entries.length > 100000) throw new Error('archiv zu gross');
        if (!existsSync(join(tmp, entry.binary))) throw new Error('binary fehlt im archiv: ' + entry.binary);
        rmSync(installDir, { recursive: true, force: true });
        mkdirSync(dirname(installDir), { recursive: true });
        renameSync(tmp, installDir);
        const meta = {
            schema: 1,
            kind: manifest.kind,
            version: manifest.version,
            host,
            binary: entry.binary,
            license: manifest.license,
            url: entry.url,
            sha256: entry.sha256.toLowerCase(),
            bytes: entry.bytes,
            source: fromFile ? 'from-file' : 'download',
        };
        writeFileSync(join(installDir, '.wasmrust-toolchain.json'), JSON.stringify(meta, null, 2) + '\n');
        const out = { ok: true, cached: false, ...meta, path: installDir };
        if (json) console.log(JSON.stringify(out, null, 2));
        else console.log('ok: ' + manifest.kind + ' ' + manifest.version + ' -> ' + installDir);
        return 0;
    })();
}

Promise.resolve()
    .then(main)
    .then((code) => process.exit(code ?? 0))
    .catch((e) => {
        console.error('fetch_toolchain: ' + String((e && e.message) || e));
        process.exit(1);
    });
