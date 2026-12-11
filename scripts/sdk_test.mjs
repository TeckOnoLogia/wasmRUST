#!/usr/bin/env node
// B5: E2E for the SDK (build server + daemon) and the protocol schema.
// Writes compat/b5-sdk.json. No external network; local server only.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { tmpdir } from 'node:os';
import { writeZipStore, readZip } from './selfhost_zip.mjs';
import { BuildServerClient, DaemonClient } from '../sdk/wasmrustwasm_client.mjs';

const compilerWasm = process.argv[2] ?? 'target/wasmrustwasm/compiler.wasm';
const cliPath = process.env.WASMRUSTWASM_CLI ?? 'target/debug/wasmrustwasm';
const port = Number(process.argv[3] ?? 18860);
const base = 'http://127.0.0.1:' + port;
const hasCli = existsSync(cliPath);

const checks = [];
function check(name, ok, detail) {
    checks.push({ name, ok: !!ok, ...(detail === undefined ? {} : { detail: String(detail) }) });
    if (!ok) console.error('FAIL ' + name + (detail ? ': ' + detail : ''));
}

let server = null;
let serverErr = '';
const projectZip = writeZipStore([
    {
        name: 'Cargo.toml',
        data: Buffer.from('[package]\nname = "sdemo"\nversion = "0.1.0"\nedition = "2021"\n'),
    },
    {
        name: 'src/lib.rs',
        data: Buffer.from('#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n'),
    },
]);

async function waitHealth(client) {
    for (let i = 0; i < 120; i++) {
        try {
            return await client.health();
        } catch {
            await new Promise((r) => setTimeout(r, 50));
        }
    }
    throw new Error('build server not ready: ' + serverErr.slice(0, 200));
}

try {
    if (!existsSync(compilerWasm)) throw new Error('compiler.wasm fehlt: ' + compilerWasm);
    const schema = JSON.parse(readFileSync('sdk/protocol.schema.json', 'utf8'));
    check('schema: $defs', schema.$defs && schema.$defs.BuildServerHealth && schema.$defs.BuildServerCapabilities);
    check('schema: daemon', schema.$defs.DaemonRequest && schema.$defs.DaemonResponse);
    check(
        'schema: required health',
        Array.isArray(schema.$defs.BuildServerHealth.required) &&
            schema.$defs.BuildServerHealth.required.includes('service')
    );

    const args = ['scripts/build_server.mjs', compilerWasm, String(port)];
    if (hasCli) args.push('--cli', cliPath);
    server = spawn(process.execPath, args, { stdio: ['ignore', 'ignore', 'pipe'] });
    server.stderr.on('data', (c) => {
        serverErr += String(c);
    });
    const client = new BuildServerClient(base);
    const health = await waitHealth(client);
    check('server: health', health.ok === true && health.service === 'wasmrustwasm-build-server');
    const caps = await client.capabilities();
    check('server: capabilities', caps.backend === 'wasmrustwasm' && caps.targets.includes('wasm32-unknown-unknown'));
    check('server: native flag', caps.native === hasCli, 'native=' + caps.native);

    const probeManifest = '[package]\nname = "sdemo"\nversion = "0.1.0"\nedition = "2021"\n';
    const probe = await client.probe(probeManifest);
    check('server: probe', typeof probe.tier === 'string' && probe.tier.length > 0, probe.tier);

    const src = await client.buildSource('#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n * 2 }\n', {
        name: 'sdemo_src',
    });
    const srcFiles = readZip(src.zip);
    const srcWasm = srcFiles.get('sdemo_src.wasm');
    check('server: build-source zip', !!srcWasm && src.artifactName === 'sdemo_src');
    if (srcWasm) {
        const inst = await WebAssembly.instantiate(srcWasm, {});
        check('server: build-source run(5)=10', inst.instance.exports.run(5) === 10);
    }

    const first = await client.build(projectZip, { name: 'sdemo' });
    const files = readZip(first.zip);
    const wasm = files.get('sdemo.wasm');
    check('server: build zip', !!wasm && files.has('sdemo.js') && files.has('sdemo.d.ts') && files.has('index.html'));
    check('server: build cache miss', first.cache === 'miss', first.cache);
    if (wasm) {
        const inst = await WebAssembly.instantiate(wasm, {});
        check('server: build run(5)=6', inst.instance.exports.run(5) === 6);
    }
    const second = await client.build(projectZip, { name: 'sdemo' });
    check('server: build cache hit', second.cache === 'hit', second.cache);
    check('server: cache same size', second.zip.length === first.zip.length);

    if (hasCli) {
        const daemon = new DaemonClient(cliPath);
        await daemon.start();
        try {
            const pong = await daemon.ping();
            check('daemon: ping', pong.ok === true && pong.result === 'pong');
            const dir = mkdtempSync(join(tmpdir(), 'wasmrustwasm-b5-'));
            try {
                const zipPath = join(dir, 'daemon_probe.zip');
                writeFileSync(
                    zipPath,
                    writeZipStore([
                        {
                            name: 'Cargo.toml',
                            data: Buffer.from(
                                '[package]\nname = "dprobe"\nversion = "0.1.0"\nedition = "2021"\n'
                            ),
                        },
                        {
                            name: 'src/lib.rs',
                            data: Buffer.from(
                                '#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 2 }\n'
                            ),
                        },
                    ])
                );
                const chk = await daemon.check(zipPath);
                check('daemon: check', chk.ok === true && Number(chk.wasm_bytes) > 0, chk.wasm_bytes);
                const pr = await daemon.probe(zipPath);
                check(
                    'daemon: probe',
                    pr.ok === true && pr.result && typeof pr.result.tier === 'string',
                    pr.result && pr.result.tier
                );
            } finally {
                rmSync(dir, { recursive: true, force: true });
            }
        } finally {
            daemon.close();
        }
    }
} catch (e) {
    check('sdk: exception', false, e && e.message ? e.message : e);
} finally {
    if (server) server.kill();
}

const ok = checks.every((c) => c.ok);
const report = {
    schema: 1,
    kind: 'b5-sdk',
    generated: new Date().toISOString(),
    ok,
    port,
    cli: hasCli,
    checks,
};
writeFileSync('compat/b5-sdk.json', JSON.stringify(report, null, 2) + '\n');
const passed = checks.filter((c) => c.ok).length;
console.log('B5: SDK checks ' + passed + '/' + checks.length + ' ok=' + ok + ' -> compat/b5-sdk.json');
if (!ok) process.exit(1);
