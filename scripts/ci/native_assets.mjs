#!/usr/bin/env node
// REL-5: Native Release-Assets (Demo-Paket) für Host + Cross-Ziele.
// Erzeugt release/native/<label>/... inkl. Paketmanifest und index.json.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { writeZipStore } from '../selfhost_zip.mjs';
import {
    ensureSourceDateEpoch,
    exists,
    hasTool,
    parseArgs,
    relPosix,
    resolveCli,
    writeJson,
} from './lib.mjs';

const opts = parseArgs(process.argv.slice(2));
const outRoot = String(opts.out ?? 'release/native');
const cli = resolveCli(String(opts.cli ?? ''));
const epoch = ensureSourceDateEpoch();

const targets = [
    { label: 'host', triple: '' },
    { label: 'x86_64-unknown-linux-gnu', triple: 'x86_64-unknown-linux-gnu' },
    { label: 'aarch64-unknown-linux-gnu', triple: 'aarch64-unknown-linux-gnu' },
    { label: 'x86_64-unknown-linux-musl', triple: 'x86_64-unknown-linux-musl' },
    { label: 'aarch64-unknown-linux-musl', triple: 'aarch64-unknown-linux-musl' },
    { label: 'x86_64-pc-windows-msvc', triple: 'x86_64-pc-windows-msvc' },
    { label: 'aarch64-pc-windows-msvc', triple: 'aarch64-pc-windows-msvc' },
    { label: 'x86_64-pc-windows-gnu', triple: 'x86_64-pc-windows-gnu' },
    { label: 'aarch64-apple-darwin', triple: 'aarch64-apple-darwin' },
    { label: 'x86_64-apple-darwin', triple: 'x86_64-apple-darwin' },
];

function safeLabel(label) {
    return label.replace(/[^a-z0-9\-_.]/gi, '_');
}

const index = {
    schema: 1,
    kind: 'native-assets',
    ok: false,
    skipped: false,
    reason: '',
    sourceDateEpoch: epoch,
    entries: [],
};

function skipAll(reason) {
    index.skipped = true;
    index.reason = reason;
    writeJson(join(outRoot, 'index.json'), index);
    console.log('REL-5 native-assets: skip (' + reason + ')');
    process.exit(0);
}

if (!exists(cli)) skipAll('cli missing: ' + cli + ' (cargo build --workspace)');
if (!hasTool('clang')) skipAll('clang missing');
if (!hasTool('ar') && !hasTool('llvm-ar')) skipAll('ar/llvm-ar missing');

const work = mkdtempSync(join(tmpdir(), 'wasmrust-native-assets-'));
const zip = join(work, 'demo.zip');
writeFileSync(
    zip,
    writeZipStore([
        {
            name: 'Cargo.toml',
            data: Buffer.from('[package]\nname = "demo"\nversion = "0.1.0"\nedition = "2021"\n'),
        },
        {
            name: 'src/lib.rs',
            data: Buffer.from('#[no_mangle]\npub extern "C" fn run(n: i32) -> i32 { n + 1 }\n'),
        },
    ]),
);

let hostOk = false;
try {
    for (const t of targets) {
        const label = safeLabel(t.label);
        const dir = join(outRoot, label);
        const args = ['build-native', zip, '-o', dir];
        if (t.triple !== '') args.push('--target', t.triple);
        if (t.label === 'host') {
            args.push('--binary', 'run', '--run', '5');
            if (process.platform === 'darwin') args.push('--app');
        }
        const entry = {
            label: t.label,
            target: t.triple === '' ? 'host' : t.triple,
            status: 'ok',
            manifest: '',
            artifacts: [],
            runValue: null,
        };
        try {
            const stdout = execFileSync(cli, args, {
                encoding: 'utf8',
                stdio: ['ignore', 'pipe', 'pipe'],
                env: { ...process.env, SOURCE_DATE_EPOCH: String(epoch) },
            });
            const mf = join(dir, 'demo.native.json');
            if (!exists(mf)) throw new Error('manifest missing: ' + mf);
            const manifest = JSON.parse(readFileSync(mf, 'utf8'));
            entry.manifest = relPosix(outRoot, mf);
            entry.artifacts = (manifest.artifacts ?? []).map((a) => ({
                kind: a.kind,
                path: relPosix(outRoot, join(dir, a.path)),
                bytes: a.bytes,
                sha256: a.sha256,
            }));
            entry.artifacts.sort((a, b) => a.path.localeCompare(b.path));
            if (t.label === 'host') {
                const m = stdout.match(/wert=(-?\d+)/);
                entry.runValue = m ? Number(m[1]) : null;
                if (entry.runValue !== 6) throw new Error('host run(5)=' + entry.runValue + ' instead of 6');
                hostOk = true;
            }
        } catch (e) {
            const msg = String(e.stderr ?? e.message ?? e).slice(0, 300);
            entry.status = t.label === 'host' ? 'fail' : 'skip';
            entry.error = msg;
        }
        index.entries.push(entry);
    }
} finally {
    rmSync(work, { recursive: true, force: true });
}

index.ok = hostOk && index.entries.every((e) => e.status !== 'fail');
index.entries.sort((a, b) => a.label.localeCompare(b.label));
writeJson(join(outRoot, 'index.json'), index);
const ok = index.entries.filter((e) => e.status === 'ok').length;
const skip = index.entries.filter((e) => e.status === 'skip').length;
console.log(
    'REL-5 native-assets: ' + ok + '/' + index.entries.length + ' ok, ' + skip +
    ' skip, ' + index.entries.reduce((n, e) => n + e.artifacts.length, 0) +
    ' artifacts -> ' + join(outRoot, 'index.json'),
);
if (!index.ok) process.exit(1);
