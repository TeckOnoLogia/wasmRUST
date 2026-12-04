import http from 'node:http';
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { writeZipStore } from './selfhost_zip.mjs';
import { toolchainInfo } from './toolchains.mjs';
import { probeCargo } from './cargo_probe.mjs';
import { Worker } from 'node:worker_threads';

const [compilerWasmPath, portArg] = process.argv.slice(2);
if (!compilerWasmPath) {
    console.error('aufruf: node build_server.mjs <compiler.wasm> [port] [--workers n] [--timeout ms]');
    process.exit(2);
}
let port = Number(portArg ?? 8787);
let host = '127.0.0.1';
let workers = 2;
let timeoutMs = 20000;
let cacheLimit = 32;
let rateLimit = 0;
let cliPath = '';
let cacheDir = '';
let builds = 0;
let quota = 0;
let cacheMaxFiles = 256;
for (let i = 2; i < process.argv.length; i++) {
    if (process.argv[i] === '--cli') cliPath = process.argv[++i];
    if (process.argv[i] === '--cache-dir') cacheDir = process.argv[++i];
    if (process.argv[i] === '--quota') quota = Math.max(0, Number(process.argv[++i]));
    if (process.argv[i] === '--cache-max-files') cacheMaxFiles = Math.max(0, Number(process.argv[++i]));
    if (process.argv[i] === '--host') host = process.argv[++i];
    if (process.argv[i] === '--rate-limit') rateLimit = Math.max(0, Number(process.argv[++i]));
    if (process.argv[i] === '--workers') workers = Math.max(1, Number(process.argv[++i]));
    if (process.argv[i] === '--timeout') timeoutMs = Math.max(1, Number(process.argv[++i]));
    if (process.argv[i] === '--cache-limit') cacheLimit = Math.max(0, Number(process.argv[++i]));
}
const cache = new Map();
const quotas = new Map();
const tools = toolchainInfo();
const metrics = {
    requests: 0,
    builds: 0,
    cacheHits: 0,
    diskHits: 0,
    errors: 0,
    rateLimited: 0,
    quotaRejected: 0,
};

function quotaOk(key) {
    if (quota === 0) return true;
    const day = new Date().toISOString().slice(0, 10);
    const rec = quotas.get(key);
    if (rec === undefined || rec.day !== day) {
        quotas.set(key, { day, count: 1 });
        return true;
    }
    if (rec.count >= quota) return false;
    rec.count += 1;
    return true;
}

function rateKey(req) {
    const auth = req.headers['authorization'] ?? '';
    if (token !== '' && auth.startsWith('Bearer ')) {
        return 'tok:' + auth.slice(7);
    }
    return req.socket.remoteAddress ?? 'unknown';
}
const rate = new Map();

function rateOk(ip) {
    if (rateLimit === 0) {
        return true;
    }
    const now = Date.now();
    const rec = rate.get(ip);
    if (rec === undefined || now - rec.start >= 60000) {
        rate.set(ip, { start: now, count: 1 });
        return true;
    }
    if (rec.count >= rateLimit) {
        return false;
    }
    rec.count += 1;
    return true;
}

function rateRetry(ip) {
    const rec = rate.get(ip);
    if (rec === undefined) return 60;
    const left = 60000 - (Date.now() - rec.start);
    return Math.max(1, Math.ceil(left / 1000));
}

function cacheKey(body, name) {
    return createHash('sha256').update(body).digest('hex') + ':' + name;
}

function cacheGet(key) {
    const hit = cache.get(key);
    if (hit === undefined) return null;
    cache.delete(key);
    cache.set(key, hit);
    return hit;
}

function cachePut(key, value) {
    if (cacheLimit === 0) return;
    cache.set(key, value);
    while (cache.size > cacheLimit) {
        const oldest = cache.keys().next().value;
        cache.delete(oldest);
    }
}

function diskPaths(key) {
    const base = key.replace(/[^A-Za-z0-9._-]/g, '_');
    return { zip: join(cacheDir, base + '.zip'), meta: join(cacheDir, base + '.json') };
}

function diskGet(key) {
    if (cacheDir === '') return null;
    const p = diskPaths(key);
    if (!existsSync(p.zip) || !existsSync(p.meta)) return null;
    try {
        const meta = JSON.parse(readFileSync(p.meta, 'utf8'));
        return { zip: readFileSync(p.zip), name: meta.name };
    } catch {
        return null;
    }
}

function diskCount() {
    if (cacheDir === '' || !existsSync(cacheDir)) return 0;
    return readdirSync(cacheDir).filter((n) => n.endsWith('.zip')).length;
}

function diskPrune() {
    if (cacheDir === '' || cacheMaxFiles <= 0 || !existsSync(cacheDir)) return;
    const zips = readdirSync(cacheDir).filter((n) => n.endsWith('.zip'));
    if (zips.length <= cacheMaxFiles) return;
    const rows = zips
        .map((n) => ({ n, t: statSync(join(cacheDir, n)).mtimeMs }))
        .sort((a, b) => a.t - b.t);
    const remove = rows.slice(0, rows.length - cacheMaxFiles);
    for (const r of remove) {
        try {
            rmSync(join(cacheDir, r.n), { force: true });
            rmSync(join(cacheDir, r.n.slice(0, -4) + '.json'), { force: true });
        } catch {
            // ignorieren
        }
    }
}

function diskPut(key, msg) {
    if (cacheDir === '') return;
    try {
        mkdirSync(cacheDir, { recursive: true });
        const p = diskPaths(key);
        const suffix = '.tmp-' + process.pid + '-' + Math.random().toString(36).slice(2);
        writeFileSync(p.zip + suffix, msg.zip);
        writeFileSync(p.meta + suffix, JSON.stringify({ name: msg.name, bytes: msg.zip.length }));
        renameSync(p.zip + suffix, p.zip);
        renameSync(p.meta + suffix, p.meta);
        diskPrune();
    } catch {
        // cache-fehler duerfen builds nicht blockieren
    }
}
const token = process.env.WASMRUSTWASM_TOKEN ?? '';
const MAX_BODY = 32 * 1024 * 1024;
const workerUrl = new URL('./build_worker.mjs', import.meta.url);

let active = 0;
const queue = [];

function json(res, status, value) {
    const body = Buffer.from(JSON.stringify(value), 'utf8');
    res.writeHead(status, {
        'content-type': 'application/json; charset=utf-8',
        'content-length': body.length,
    });
    res.end(body);
}

function runBuild(job) {
    builds += 1;
    metrics.builds += 1;
    return new Promise((resolve, reject) => {
        const worker = new Worker(workerUrl, {
            workerData: { compilerWasm: compilerWasmPath },
        });
        let done = false;
        const timer = setTimeout(() => {
            if (done) return;
            done = true;
            worker.terminate();
            reject(new Error('timeout: build überschritt ' + timeoutMs + ' ms'));
        }, timeoutMs);
        worker.once('message', (msg) => {
            if (done) return;
            done = true;
            clearTimeout(timer);
            worker.terminate();
            if (msg.ok) resolve(msg);
            else reject(new Error(msg.error));
        });
        worker.once('error', (err) => {
            if (done) return;
            done = true;
            clearTimeout(timer);
            worker.terminate();
            reject(err);
        });
        worker.postMessage({ id: job.id, body: job.body, name: job.name });
    });
}

function pump() {
    while (active < workers && queue.length > 0) {
        const job = queue.shift();
        active += 1;
        runBuild(job)
            .then((msg) => {
                if (job.res.headersSent) return;
                cachePut(job.key, msg);
                diskPut(job.key, msg);
                job.res.writeHead(200, {
                    'content-type': 'application/zip',
                    'content-length': msg.zip.length,
                    'x-artifact-name': msg.name,
                    'x-cache': 'miss',
                });
                job.res.end(msg.zip);
            })
            .catch((err) => {
                metrics.errors += 1;
                if (job.res.headersSent) {
                    job.res.end();
                } else {
                    const status = String(err && err.message).startsWith('timeout:') ? 504 : 400;
                    json(job.res, status, { error: String(err && err.message ? err.message : err) });
                }
            })
            .finally(() => {
                active -= 1;
                pump();
            });
    }
}

const server = http.createServer((req, res) => {
    metrics.requests += 1;
    if (req.method === 'GET' && req.url === '/metrics') {
        const lines = [
            'wasmrustwasm_requests_total ' + metrics.requests,
            'wasmrustwasm_builds_total ' + metrics.builds,
            'wasmrustwasm_cache_hits_total ' + metrics.cacheHits,
            'wasmrustwasm_disk_cache_hits_total ' + metrics.diskHits,
            'wasmrustwasm_errors_total ' + metrics.errors,
            'wasmrustwasm_rate_limited_total ' + metrics.rateLimited,
            'wasmrustwasm_quota_rejected_total ' + metrics.quotaRejected,
        ];
        const body = Buffer.from(lines.join('\n') + '\n', 'utf8');
        res.writeHead(200, {
            'content-type': 'text/plain; version=0.0.4',
            'content-length': body.length,
        });
        res.end(body);
        return;
    }
    if (req.method === 'GET' && (req.url === '/' || req.url === '/health')) {
        json(res, 200, {
            ok: true,
            service: 'wasmrustwasm-build-server',
            workers,
            active,
            queued: queue.length,
            cache: cache.size,
            cacheDir,
            diskCache: cacheDir !== '',
            diskFiles: diskCount(),
            cacheMaxFiles,
            builds,
            quota,
        });
        return;
    }
    if (req.method === 'GET' && req.url === '/capabilities') {
        json(res, 200, {
            service: 'wasmrustwasm-build-server',
            targets: ['wasm32-unknown-unknown'],
            outputs: ['wasm', 'js', 'd.ts', 'html'],
            backend: 'wasmrustwasm',
            maxBody: MAX_BODY,
            workers,
            timeoutMs,
            cacheLimit,
            rateLimit,
            diskCache: cacheDir !== '',
            diskFiles: diskCount(),
            cacheMaxFiles,
            quota,
            native: cliPath !== '',
            host: { platform: tools.platform, arch: tools.arch },
            toolchains: tools,
            nativeTargets: tools.targets,
        });
        return;
    }
    if (token !== '') {
        const auth = req.headers['authorization'] ?? '';
        if (auth !== 'Bearer ' + token) {
            json(res, 401, { error: 'nicht autorisiert' });
            return;
        }
    }
    if (req.method === 'POST' && req.url === '/probe') {
        const chunks = [];
        let size = 0;
        req.on('data', (c) => {
            size += c.length;
            if (size <= 1024 * 1024) chunks.push(c);
        });
        req.on('end', () => {
            if (size > 1024 * 1024) {
                json(res, 413, { error: 'manifest zu groß (max 1 MiB)' });
                return;
            }
            const dir = mkdtempSync(join(tmpdir(), 'wasmrustwasm-probe-'));
            try {
                writeFileSync(join(dir, 'Cargo.toml'), Buffer.concat(chunks));
                json(res, 200, probeCargo(dir));
            } catch (e) {
                json(res, 400, { error: String(e && e.message ? e.message : e) });
            } finally {
                rmSync(dir, { recursive: true, force: true });
            }
        });
        return;
    }
    if (req.method === 'POST' && req.url !== null && req.url.startsWith('/build-native')) {
        if (cliPath === '') {
            json(res, 400, { error: 'build-native: server ohne --cli gestartet' });
            return;
        }
        const ip = rateKey(req);
        if (!rateOk(ip)) {
            metrics.rateLimited += 1;
            const body = Buffer.from(
                JSON.stringify({ error: 'rate-limit: zu viele builds' }),
                'utf8'
            );
            res.writeHead(429, {
                'content-type': 'application/json; charset=utf-8',
                'content-length': body.length,
                'retry-after': String(rateRetry(ip)),
            });
            res.end(body);
            return;
        }
        if (!quotaOk(ip)) {
            metrics.quotaRejected += 1;
            json(res, 429, { error: 'quota: tageslimit erreicht' });
            return;
        }
        const chunks = [];
        let size = 0;
        let tooLarge = false;
        req.on('data', (c) => {
            if (tooLarge) return;
            size += c.length;
            if (size > MAX_BODY) {
                tooLarge = true;
                json(res, 413, { error: 'projekt zu groß (max 32 MiB)' });
                return;
            }
            chunks.push(c);
        });
        req.on('end', async () => {
            if (tooLarge) return;
            const url = new URL(req.url, 'http://localhost');
            const name = (url.searchParams.get('name') ?? 'native').replace(/[^A-Za-z0-9._-]/g, '_');
            const main = url.searchParams.get('main') ?? 'run';
            const wantApp = url.searchParams.get('app') === '1';
            const target = url.searchParams.get('target') ?? '';
            const dir = mkdtempSync(join(tmpdir(), 'wasmrustwasm-native-server-'));
            try {
                const zipPath = join(dir, 'in.zip');
                writeFileSync(zipPath, Buffer.concat(chunks));
                const outDir = join(dir, 'out');
                const args = ['build-native', zipPath, '-o', outDir, '--binary', main];
                if (wantApp) args.push('--app');
                if (target !== '') {
                    args.push('--target', target);
                }
                const result = await new Promise((resolve) => {
                    const child = spawn(cliPath, args, { stdio: ['ignore', 'pipe', 'pipe'] });
                    let stderr = '';
                    let settled = false;
                    const timer = setTimeout(() => {
                        if (settled) return;
                        settled = true;
                        try { child.kill('SIGKILL'); } catch {}
                        resolve({ code: -1, stderr, timedOut: true });
                    }, timeoutMs);
                    child.stderr.on('data', (c) => { stderr += c.toString(); });
                    child.on('close', (code) => {
                        if (settled) return;
                        settled = true;
                        clearTimeout(timer);
                        resolve({ code, stderr });
                    });
                });
                if (result.timedOut) {
                    json(res, 504, {
                        error: 'timeout: build-native überschritt ' + timeoutMs + ' ms',
                    });
                    return;
                }
                if (result.code !== 0) {
                    json(res, 400, { error: 'build-native: ' + result.stderr.slice(-2000) });
                    return;
                }
                const entries = [];
                const walk = (root, base) => {
                    for (const entry of readdirSync(join(root, base))) {
                        const rel = base === '' ? entry : base + '/' + entry;
                        const full = join(root, rel);
                        const st = statSync(full);
                        if (st.isDirectory()) walk(root, rel);
                        else entries.push({ name: rel, data: readFileSync(full) });
                    }
                };
                walk(outDir, '');
                const zip = writeZipStore(entries);
                res.writeHead(200, {
                    'content-type': 'application/zip',
                    'content-length': zip.length,
                    'x-artifact-name': name,
                    'x-native-files': String(entries.length),
                });
                res.end(zip);
            } catch (e) {
                json(res, 400, { error: String(e && e.message ? e.message : e) });
            } finally {
                rmSync(dir, { recursive: true, force: true });
            }
        });
        return;
    }
    if (req.method === 'POST' && req.url !== null && req.url.startsWith('/build')) {
        const ip = rateKey(req);
        if (!rateOk(ip)) {
            metrics.rateLimited += 1;
            const body = Buffer.from(
                JSON.stringify({ error: 'rate-limit: zu viele builds' }),
                'utf8'
            );
            res.writeHead(429, {
                'content-type': 'application/json; charset=utf-8',
                'content-length': body.length,
                'retry-after': String(rateRetry(ip)),
            });
            res.end(body);
            return;
        }
        if (!quotaOk(ip)) {
            metrics.quotaRejected += 1;
            json(res, 429, { error: 'quota: tageslimit erreicht' });
            return;
        }
        const isSource = req.url.startsWith('/build-source');
        const MAX_SOURCE = 1024 * 1024;
        const chunks = [];
        let size = 0;
        let tooLarge = false;
        req.on('data', (chunk) => {
            if (tooLarge) return;
            size += chunk.length;
            if (size > MAX_BODY) {
                tooLarge = true;
                json(res, 413, { error: 'projekt zu groß (max 32 MiB)' });
                return;
            }
            chunks.push(chunk);
        });
        req.on('end', () => {
            if (tooLarge) return;
            let body = Buffer.concat(chunks);
            const name = new URL(req.url, 'http://localhost').searchParams.get('name') ?? '';
            if (isSource) {
                if (body.length > MAX_SOURCE) {
                    json(res, 413, { error: 'quelle zu groß (max 1 MiB)' });
                    return;
                }
                const crate = (name === '' ? 'demo' : name).replace(/[^A-Za-z0-9_]/g, '_');
                const source = Buffer.from(body.toString('utf8'), 'utf8');
                body = writeZipStore([
                    {
                        name: 'Cargo.toml',
                        data: Buffer.from(
                            '[package]\nname = "' + crate + '"\nversion = "0.1.0"\nedition = "2021"\n'
                        ),
                    },
                    { name: 'src/lib.rs', data: source },
                ]);
            }
            const key = cacheKey(body, name);
            const hit = cacheGet(key);
            if (hit !== null) {
                metrics.cacheHits += 1;
                res.writeHead(200, {
                    'content-type': 'application/zip',
                    'content-length': hit.zip.length,
                    'x-artifact-name': hit.name,
                    'x-cache': 'hit',
                });
                res.end(hit.zip);
                return;
            }
            const dhit = diskGet(key);
            if (dhit !== null) {
                metrics.diskHits += 1;
                cachePut(key, dhit);
                res.writeHead(200, {
                    'content-type': 'application/zip',
                    'content-length': dhit.zip.length,
                    'x-artifact-name': dhit.name,
                    'x-cache': 'disk',
                });
                res.end(dhit.zip);
                return;
            }
            queue.push({ id: String(Date.now()) + ':' + Math.random(), body, name, key, res });
            pump();
        });
        return;
    }
    json(res, 404, { error: 'nicht gefunden' });
});

server.listen(port, host, () => {
    console.log(
        'build-server: http://' + host + ':' + port +
        ' (workers=' + workers + ', timeout=' + timeoutMs + 'ms, cache=' + cacheLimit + ')'
    );
});

process.on('SIGINT', () => {
    server.close(() => process.exit(0));
});
