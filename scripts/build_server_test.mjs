import { spawn } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { writeZipStore, readZip } from './selfhost_zip.mjs';

const compilerWasm = process.argv[2] ?? 'target/wasmrustwasm/compiler.wasm';
const port = Number(process.argv[3] ?? 18787);
const cliPath = process.env.WASMRUSTWASM_CLI ?? 'target/debug/wasmrustwasm';
const hasCli = existsSync(cliPath);
const base = 'http://127.0.0.1:' + port;

const projectZip = writeZipStore([
    {
        name: 'Cargo.toml',
        data: Buffer.from('[package]\nname = "demo"\nversion = "0.1.0"\nedition = "2021"\n'),
    },
    {
        name: 'src/lib.rs',
        data: Buffer.from('#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n'),
    },
]);

const serverArgs = ['scripts/build_server.mjs', compilerWasm, String(port), '--rate-limit', '6'];
if (hasCli) serverArgs.push('--cli', cliPath);
const child = spawn(process.execPath, serverArgs, {
    stdio: ['ignore', 'pipe', 'inherit'],
});

async function waitReady() {
    for (let i = 0; i < 100; i++) {
        try {
            const r = await fetch(base + '/health');
            if (r.ok) return;
        } catch {
            // noch nicht bereit
        }
        await new Promise((r) => setTimeout(r, 50));
    }
    throw new Error('build-server nicht bereit');
}

try {
    await waitReady();
    const caps = await fetch(base + '/capabilities');
    if (!caps.ok) throw new Error('capabilities fehlgeschlagen: ' + caps.status);
    const cap = await caps.json();
    if (cap.backend !== 'wasmrustwasm') throw new Error('capabilities backend falsch');
    if (!Array.isArray(cap.targets) || cap.targets[0] !== 'wasm32-unknown-unknown') {
        throw new Error('capabilities targets falsch');
    }
    if (!(cap.cacheLimit >= 0)) throw new Error('capabilities cacheLimit fehlt');
    if (cap.rateLimit !== 6) throw new Error('capabilities rateLimit falsch');
    if (!cap.host || !cap.host.platform) throw new Error('capabilities host fehlt');
    if (!cap.toolchains || cap.toolchains.clang !== true) {
        throw new Error('capabilities toolchains.clang fehlt');
    }
    if (!cap.nativeTargets || cap.nativeTargets.wasm32 !== true) {
        throw new Error('capabilities nativeTargets fehlt');
    }
    console.log('capabilities=ok');
    const r = await fetch(base + '/build?name=demo', {
        method: 'POST',
        headers: { 'content-type': 'application/zip' },
        body: projectZip,
    });
    if (!r.ok) {
        throw new Error('build fehlgeschlagen: ' + r.status + ' ' + (await r.text()));
    }
    const outZip = Buffer.from(await r.arrayBuffer());
    const files = readZip(outZip);
    const wasm = files.get('demo.wasm');
    if (!wasm) throw new Error('demo.wasm fehlt');
    if (!files.get('demo.js') || !files.get('demo.d.ts') || !files.get('index.html')) {
        throw new Error('glue-dateien fehlen');
    }
    if (!WebAssembly.validate(wasm)) throw new Error('wasm ungültig');
    const inst = await WebAssembly.instantiate(wasm, {});
    const value = inst.instance.exports.run(5);
    console.log('ok name=' + r.headers.get('x-artifact-name') + ' run(5)=' + value + ' files=' + files.size);
    if (value !== 6) process.exit(1);
    if (r.headers.get('x-cache') !== 'miss') throw new Error('erster build ohne x-cache=miss');
    const again = await fetch(base + '/build?name=demo', {
        method: 'POST',
        headers: { 'content-type': 'application/zip' },
        body: projectZip,
    });
    if (!again.ok) throw new Error('cache-build fehlgeschlagen: ' + again.status);
    if (again.headers.get('x-cache') !== 'hit') throw new Error('zweiter build ohne cache-treffer');
    const againZip = Buffer.from(await again.arrayBuffer());
    if (againZip.length !== outZip.length) throw new Error('cache-zip weicht ab');
    console.log('cache=hit');
    const srcResp = await fetch(base + '/build-source?name=src_demo', {
        method: 'POST',
        headers: { 'content-type': 'text/plain' },
        body: '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n * 2 }\n',
    });
    if (!srcResp.ok) throw new Error('build-source fehlgeschlagen: ' + srcResp.status + ' ' + (await srcResp.text()));
    const srcZip = readZip(Buffer.from(await srcResp.arrayBuffer()));
    const srcWasm = srcZip.get('src_demo.wasm');
    if (!srcWasm) throw new Error('build-source: src_demo.wasm fehlt');
    const srcInst = await WebAssembly.instantiate(srcWasm, {});
    const srcValue = srcInst.instance.exports.run(5);
    if (srcValue !== 10) throw new Error('build-source run(5)=' + srcValue);
    console.log('build-source=10');
    if (hasCli) {
        const nat = await fetch(base + '/build-native?name=demo&main=run', {
            method: 'POST',
            headers: { 'content-type': 'application/zip' },
            body: projectZip,
        });
        if (!nat.ok) throw new Error('build-native fehlgeschlagen: ' + nat.status + ' ' + (await nat.text()));
        const natZip = readZip(Buffer.from(await nat.arrayBuffer()));
        if (!natZip.get('demo.c')) throw new Error('build-native: demo.c fehlt');
        const bin = natZip.get('demo');
        if (!bin) throw new Error('build-native: binary fehlt');
        const libName = [...natZip.keys()].find((n) => n.startsWith('libdemo.'));
        if (!libName) throw new Error('build-native: shared library fehlt');
        const tmpBin = '/tmp/wasmrustwasm_native_server_check';
        const { writeFileSync, chmodSync } = await import('node:fs');
        writeFileSync(tmpBin, bin);
        chmodSync(tmpBin, 0o755);
        const { execFileSync } = await import('node:child_process');
        const value = Number(execFileSync(tmpBin, ['5']).toString().trim());
        if (value !== 6) throw new Error('build-native run(5)=' + value);
        console.log('build-native=6');
    } else {
        console.log('build-native=skip (cli fehlt)');
    }
    const probeResp = await fetch(base + '/probe', {
        method: 'POST',
        headers: { 'content-type': 'text/plain' },
        body: '[package]\nname = "p"\nversion = "0.1.0"\n',
    });
    if (!probeResp.ok) throw new Error('probe fehlgeschlagen: ' + probeResp.status);
    const probe = await probeResp.json();
    if (probe.tier !== 'T0' || probe.ownCompiler !== true) {
        throw new Error('probe tier falsch: ' + JSON.stringify(probe));
    }
    console.log('probe=T0');
    if (hasCli) {
        const cross = await fetch(base + '/build-native?name=demo&main=run&target=x86_64-pc-windows-gnu', {
            method: 'POST',
            headers: { 'content-type': 'application/zip' },
            body: projectZip,
        });
        if (!cross.ok) throw new Error('cross-native fehlgeschlagen: ' + cross.status + ' ' + (await cross.text()));
        const crossZip = readZip(Buffer.from(await cross.arrayBuffer()));
        const obj = [...crossZip.keys()].find((n) => n.endsWith('.o'));
        if (!obj) throw new Error('cross-native: objekt fehlt');
        const bytes = crossZip.get(obj);
        if (bytes[0] !== 0x64 || bytes[1] !== 0x86) {
            throw new Error('cross-native: COFF-magic falsch');
        }
        console.log('build-native-target=coff');
    const met = await fetch(base + '/metrics');
    if (!met.ok) throw new Error('metrics fehlgeschlagen: ' + met.status);
    const metText = await met.text();
    if (!metText.includes('wasmrustwasm_builds_total')) {
        throw new Error('metrics builds_total fehlt');
    }
    const buildsLine = metText.split('\n').find((l) => l.startsWith('wasmrustwasm_builds_total'));
    const buildsValue = Number(buildsLine.split(' ')[1]);
    if (!(buildsValue >= 1)) throw new Error('metrics builds_total=' + buildsValue);
    if (!metText.includes('wasmrustwasm_cache_hits_total')) {
        throw new Error('metrics cache_hits_total fehlt');
    }
    console.log('metrics=ok builds=' + buildsValue);
    }
    const bad = await fetch(base + '/build', {
        method: 'POST',
        headers: { 'content-type': 'text/plain' },
        body: 'kein zip',
    });
    if (bad.status !== 400) throw new Error('fehlerpfad lieferte ' + bad.status);
    console.log('fehlerpfad=400');
    const limited = await fetch(base + '/build', {
        method: 'POST',
        headers: { 'content-type': 'application/zip' },
        body: projectZip,
    });
    if (limited.status !== 429) throw new Error('rate-limit lieferte ' + limited.status);
    console.log('rate-limit=429');
} finally {
    child.kill('SIGINT');
}
