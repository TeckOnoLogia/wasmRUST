import http from 'node:http';
import { spawn } from 'node:child_process';
import { mkdtempSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join, normalize } from 'node:path';
import { readZip, writeZipStore } from './selfhost_zip.mjs';
import { toolchainInfo } from './toolchains.mjs';

const args = process.argv.slice(2);
let port = 8790;
let timeoutMs = 180000;
let cliIn = '';
let cliOut = '';
for (let i = 0; i < args.length; i++) {
    if (args[i] === '--port') port = Number(args[++i]);
    else if (args[i] === '--timeout') timeoutMs = Number(args[++i]);
    else if (!cliIn) cliIn = args[i];
    else if (!cliOut) cliOut = args[i];
}
const token = process.env.WASMRUSTWASM_TOKEN ?? '';
const tools = toolchainInfo();
const MAX_BODY = 32 * 1024 * 1024;

function safeRel(name) {
    const n = normalize(name).replace(/\\/g, '/');
    if (n.startsWith('../') || n.startsWith('/') || n.includes('/../')) {
        throw new Error('verbotener pfad: ' + name);
    }
    return n;
}

function crateName(bytes) {
    const text = bytes.toString('utf8');
    const m = text.match(/name\s*=\s*"([^"]+)"/);
    return m ? m[1] : 'app';
}

function json(res, status, value) {
    const body = Buffer.from(JSON.stringify(value), 'utf8');
    res.writeHead(status, {
        'content-type': 'application/json; charset=utf-8',
        'content-length': body.length,
    });
    res.end(body);
}

async function buildWithCargo(zipBytes) {
    const project = readZip(zipBytes);
    if (!project.has('Cargo.toml')) throw new Error('Cargo.toml fehlt');
    const dir = mkdtempSync(join(tmpdir(), 'wasmrustwasm-agent-'));
    try {
        for (const [name, data] of project) {
            const rel = safeRel(name);
            const path = join(dir, rel);
            mkdirSync(dirname(path), { recursive: true });
            writeFileSync(path, data);
        }
        const manifestPath = join(dir, 'Cargo.toml');
        const manifestText = readFileSync(manifestPath, 'utf8');
        if (!manifestText.includes('[lib]')) {
            writeFileSync(
                manifestPath,
                manifestText + '\n[lib]\ncrate-type = ["cdylib"]\n'
            );
        }
        const cargo = process.env.CARGO || 'cargo';
        const result = await new Promise((resolve) => {
            const child = spawn(cargo, [
                'build',
                '--target',
                'wasm32-unknown-unknown',
                '--release',
                '--manifest-path',
                join(dir, 'Cargo.toml'),
            ], {
                cwd: dir,
                env: { ...process.env, CARGO_TERM_COLOR: 'never' },
                stdio: ['ignore', 'pipe', 'pipe'],
            });
            let stdout = '';
            let stderr = '';
            const timer = setTimeout(() => {
                child.kill('SIGKILL');
            }, timeoutMs);
            child.stdout.on('data', (c) => { stdout += c.toString(); });
            child.stderr.on('data', (c) => { stderr += c.toString(); });
            child.on('close', (code) => {
                clearTimeout(timer);
                resolve({ code, stdout, stderr });
            });
        });
        if (result.code !== 0) {
            throw new Error('cargo: ' + result.stderr.slice(-4000));
        }
        const outDir = join(dir, 'target', 'wasm32-unknown-unknown', 'release');
        const wasmFiles = readdirSync(outDir).filter((n) => n.endsWith('.wasm'));
        if (wasmFiles.length === 0) throw new Error('cargo: kein wasm-artefakt gefunden');
        wasmFiles.sort((a, b) => a.length - b.length);
        const name = crateName(project.get('Cargo.toml'));
        const wasm = readFileSync(join(outDir, wasmFiles[0]));
        return {
            zip: writeZipStore([{ name: name + '.wasm', data: wasm }]),
            name,
            bytes: wasm.length,
        };
    } finally {
        rmSync(dir, { recursive: true, force: true });
    }
}

async function handleBuild(req, res) {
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
        try {
            const out = await buildWithCargo(Buffer.concat(chunks));
            res.writeHead(200, {
                'content-type': 'application/zip',
                'content-length': out.zip.length,
                'x-artifact-name': out.name,
            });
            res.end(out.zip);
        } catch (e) {
            json(res, 400, { error: String(e && e.message ? e.message : e) });
        }
    });
}

if (cliIn !== '' && cliOut !== '') {
    const out = await buildWithCargo(readFileSync(cliIn));
    writeFileSync(cliOut, out.zip);
    console.log('OK ' + out.bytes + ' bytes, name=' + out.name + ' -> ' + cliOut);
} else {
    let active = 0;
    const server = http.createServer((req, res) => {
        if (req.method === 'GET' && (req.url === '/' || req.url === '/health')) {
            json(res, 200, { ok: true, service: 'wasmrustwasm-rust-build-agent', active });
            return;
        }
        if (req.method === 'GET' && req.url === '/capabilities') {
            json(res, 200, {
                service: 'wasmrustwasm-rust-build-agent',
                host: { platform: tools.platform, arch: tools.arch },
                toolchains: tools,
                targets: tools.targets,
                active,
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
        if (req.method === 'POST' && req.url !== null && req.url.startsWith('/build-rust')) {
            active += 1;
            handleBuild(req, res).finally(() => { active -= 1; });
            return;
        }
        json(res, 404, { error: 'nicht gefunden' });
    });
    server.listen(port, '127.0.0.1', () => {
        console.log('rust-build-agent: http://127.0.0.1:' + port + ' (timeout=' + timeoutMs + 'ms)');
    });
    process.on('SIGINT', () => server.close(() => process.exit(0)));
}
