import { spawn } from 'node:child_process';
import { writeZipStore } from './selfhost_zip.mjs';

const compilerWasm = process.argv[2] ?? 'target/wasmrustwasm/compiler.wasm';
const port = Number(process.argv[3] ?? 18830);
const base = 'http://127.0.0.1:' + port;
const token = 'quota-test-token';
const projectZip = writeZipStore([
    { name: 'Cargo.toml', data: Buffer.from('[package]\nname="q"\nversion="0.1.0"\n') },
    { name: 'src/lib.rs', data: Buffer.from('#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n }\n') },
]);
const child = spawn(
    process.execPath,
    ['scripts/build_server.mjs', compilerWasm, String(port), '--quota', '1'],
    {
        stdio: ['ignore', 'pipe', 'inherit'],
        env: { ...process.env, WASMRUSTWASM_TOKEN: token },
    }
);
async function waitReady() {
    for (let i = 0; i < 100; i++) {
        try {
            const r = await fetch(base + '/health');
            if (r.ok) return await r.json();
        } catch {
            // warte
        }
        await new Promise((r) => setTimeout(r, 50));
    }
    throw new Error('server nicht bereit');
}
try {
    const h = await waitReady();
    if (h.quota !== 1) throw new Error('health quota falsch: ' + h.quota);
    const headers = { 'content-type': 'application/zip', authorization: 'Bearer ' + token };
    const r1 = await fetch(base + '/build?name=q', { method: 'POST', headers, body: projectZip });
    if (!r1.ok) throw new Error('erster build fehlgeschlagen: ' + r1.status);
    const r2 = await fetch(base + '/build?name=q', { method: 'POST', headers, body: projectZip });
    if (r2.status !== 429) throw new Error('quota nicht erzwungen: ' + r2.status);
    const text = await r2.text();
    if (!text.includes('quota')) throw new Error('quota-fehlertext fehlt: ' + text);
    console.log('quota=ok');
} finally {
    child.kill('SIGINT');
}
