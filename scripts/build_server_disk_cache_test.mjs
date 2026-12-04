import { spawn } from 'node:child_process';
import { mkdtempSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { writeZipStore } from './selfhost_zip.mjs';

const compilerWasm = process.argv[2] ?? 'target/wasmrustwasm/compiler.wasm';
const port1 = Number(process.argv[3] ?? 18816);
const port2 = Number(process.argv[4] ?? 18817);
const cacheDir = mkdtempSync(join(tmpdir(), 'wasmrustwasm-disk-cache-'));
const projectZip = writeZipStore([
    {
        name: 'Cargo.toml',
        data: Buffer.from('[package]\nname = "diskdemo"\nversion = "0.1.0"\nedition = "2021"\n'),
    },
    {
        name: 'src/lib.rs',
        data: Buffer.from('#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 2 }\n'),
    },
]);

function start(port) {
    return spawn(
        process.execPath,
        [
            'scripts/build_server.mjs',
            compilerWasm,
            String(port),
            '--cache-dir',
            cacheDir,
            '--cache-max-files',
            '1',
        ],
        { stdio: ['ignore', 'pipe', 'inherit'] }
    );
}

async function waitReady(port) {
    for (let i = 0; i < 100; i++) {
        try {
            const r = await fetch('http://127.0.0.1:' + port + '/health');
            if (r.ok) return await r.json();
        } catch {
            // noch nicht bereit
        }
        await new Promise((r) => setTimeout(r, 50));
    }
    throw new Error('server nicht bereit: ' + port);
}

async function build(port) {
    const r = await fetch('http://127.0.0.1:' + port + '/build?name=diskdemo', {
        method: 'POST',
        headers: { 'content-type': 'application/zip' },
        body: projectZip,
    });
    if (!r.ok) throw new Error('build fehlgeschlagen: ' + r.status + ' ' + (await r.text()));
    return { cache: r.headers.get('x-cache'), zip: Buffer.from(await r.arrayBuffer()) };
}

function stop(child) {
    return new Promise((resolve) => {
        child.once('close', resolve);
        child.kill('SIGINT');
    });
}

let server = start(port1);
try {
    const h1 = await waitReady(port1);
    if (h1.diskCache !== true) throw new Error('diskCache nicht aktiv');
    if (h1.builds !== 0) throw new Error('builds startet nicht bei 0');
    const first = await build(port1);
    if (first.cache !== 'miss') throw new Error('erster build ohne miss: ' + first.cache);
    const h2 = await waitReady(port1);
    if (h2.builds !== 1) throw new Error('builds nach erstem build: ' + h2.builds);
    await stop(server);

    server = start(port2);
    const h3 = await waitReady(port2);
    if (h3.builds !== 0) throw new Error('neuer server hat gebaut: ' + h3.builds);
    const second = await build(port2);
    if (second.cache !== 'disk') throw new Error('kein disk-hit: ' + second.cache);
    if (!first.zip.equals(second.zip)) throw new Error('disk-zip weicht ab');
    const h4 = await waitReady(port2);
    if (h4.builds !== 0) throw new Error('disk-hit hat gebaut: ' + h4.builds);
    const otherZip = writeZipStore([
        { name: 'Cargo.toml', data: Buffer.from('[package]\nname = "other"\nversion = "0.1.0"\n') },
        { name: 'src/lib.rs', data: Buffer.from('#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 3 }\n') },
    ]);
    const other = await fetch('http://127.0.0.1:' + port2 + '/build?name=other', {
        method: 'POST',
        headers: { 'content-type': 'application/zip' },
        body: otherZip,
    });
    if (!other.ok) throw new Error('zweiter build fehlgeschlagen: ' + other.status);
    const h5 = await waitReady(port2);
    if (h5.diskFiles !== 1) throw new Error('cache-prune: diskFiles=' + h5.diskFiles);
    console.log('disk-cache=ok bytes=' + second.zip.length + ' prune=' + h5.diskFiles);
} finally {
    await stop(server);
}
