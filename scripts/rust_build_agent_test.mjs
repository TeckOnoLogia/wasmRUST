import { spawn } from 'node:child_process';
import { writeZipStore, readZip } from './selfhost_zip.mjs';

const port = Number(process.argv[2] ?? 18790);
const base = 'http://127.0.0.1:' + port;
const project = writeZipStore([
    {
        name: 'Cargo.toml',
        data: Buffer.from('[package]\nname = "agentdemo"\nversion = "0.1.0"\nedition = "2021"\n'),
    },
    {
        name: 'src/lib.rs',
        data: Buffer.from('#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n'),
    },
]);
const child = spawn(process.execPath, ['scripts/rust_build_agent.mjs', '--port', String(port)], {
    stdio: ['ignore', 'pipe', 'inherit'],
    env: process.env,
});
async function waitReady() {
    for (let i = 0; i < 200; i++) {
        try {
            const r = await fetch(base + '/health');
            if (r.ok) return;
        } catch {
            // noch nicht bereit
        }
        await new Promise((r) => setTimeout(r, 50));
    }
    throw new Error('agent not ready');
}
try {
    await waitReady();
    const caps = await fetch(base + '/capabilities');
    if (!caps.ok) throw new Error('capabilities fehlgeschlagen: ' + caps.status);
    const cap = await caps.json();
    if (!cap.host || !cap.host.platform) throw new Error('capabilities host missing');
    if (!cap.toolchains || cap.toolchains.cargo !== true) {
        throw new Error('capabilities toolchains.cargo missing');
    }
    if (typeof cap.targets.tauri !== 'boolean') throw new Error('capabilities targets.tauri missing');
    console.log('agent-capabilities=ok');
    const r = await fetch(base + '/build-rust', {
        method: 'POST',
        headers: { 'content-type': 'application/zip' },
        body: project,
    });
    if (!r.ok) throw new Error('build fehlgeschlagen: ' + r.status + ' ' + (await r.text()));
    const outZip = Buffer.from(await r.arrayBuffer());
    const files = readZip(outZip);
    const wasm = files.get('agentdemo.wasm');
    if (!wasm) throw new Error('agentdemo.wasm missing');
    if (!WebAssembly.validate(wasm)) throw new Error('wasm invalid');
    const inst = await WebAssembly.instantiate(wasm, {});
    const value = inst.instance.exports.run(5);
    console.log('ok run(5)=' + value + ' bytes=' + wasm.length);
    if (value !== 6) process.exit(1);
} finally {
    child.kill('SIGINT');
}
