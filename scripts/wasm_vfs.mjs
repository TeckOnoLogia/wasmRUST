#!/usr/bin/env node
// Mountet ein Verzeichnis in den In-Memory-VFS eines wasmrustwasm-Moduls,
// ruft einen Export auf und schreibt den VFS-Stand zurueck.
//
//   node scripts/wasm_vfs.mjs <modul.wasm> --mount <dir> [--out <dir>]
//        [--call run] [--arg N] [--quiet]
//
// VFS-ABI (vom Compiler emittiert): Kopfzeiger bei Adresse 1000 (i32);
// Knoten = 20 Bytes [next, name_ptr, name_len, data_ptr, data_len].
// `alloc` ist im Modul exportiert; der Treiber legt Knoten/Name/Daten
// selbst an und klinkt sie in die Liste ein (kein Host-Import noetig).
import { readFileSync, writeFileSync, readdirSync, statSync, mkdirSync } from 'node:fs';
import { join, dirname } from 'node:path';

const HEAD = 1000;
const NODE_SIZE = 20;

const argv = process.argv.slice(2);
let wasmPath = '';
let mountDir = '';
let outDir = '';
let callName = 'run';
let argN = 0;
let quiet = false;
for (let i = 0; i < argv.length; i++) {
    const a = argv[i];
    if (a === '--mount') { mountDir = argv[++i]; }
    else if (a === '--out') { outDir = argv[++i]; }
    else if (a === '--call') { callName = argv[++i]; }
    else if (a === '--arg') { argN = Number(argv[++i]); }
    else if (a === '--quiet') { quiet = true; }
    else if (!wasmPath) { wasmPath = a; }
}
if (!wasmPath) {
    console.error('gebrauch: node scripts/wasm_vfs.mjs <modul.wasm> --mount <dir> [--out <dir>] [--call run] [--arg N]');
    process.exit(2);
}

const bytes = readFileSync(wasmPath);
const { instance } = await WebAssembly.instantiate(bytes, {});
const e = instance.exports;
if (!e.memory) { console.error('modul exportiert kein memory'); process.exit(2); }
if (typeof e.alloc !== 'function') { console.error('modul exportiert kein alloc'); process.exit(2); }

const enc = new TextEncoder();

function memU8() { return new Uint8Array(e.memory.buffer); }
function memDV() { return new DataView(e.memory.buffer); }

function filesIn(dir, prefix) {
    const out = [];
    for (const name of readdirSync(dir)) {
        const full = join(dir, name);
        const rel = prefix ? prefix + '/' + name : name;
        const st = statSync(full);
        if (st.isDirectory()) {
            out.push(...filesIn(full, rel));
        } else {
            out.push([rel, full]);
        }
    }
    return out;
}

function seed(name, data) {
    const nb = enc.encode(name);
    const np = e.alloc(nb.length);
    memU8().set(nb, np);
    const dp = e.alloc(data.length);
    memU8().set(data, dp);
    const node = e.alloc(NODE_SIZE);
    const dv = memDV();
    const head = dv.getUint32(HEAD, true);
    dv.setUint32(node + 0, head, true);
    dv.setUint32(node + 4, np, true);
    dv.setUint32(node + 8, nb.length, true);
    dv.setUint32(node + 12, dp, true);
    dv.setUint32(node + 16, data.length, true);
    dv.setUint32(HEAD, node, true);
}

function flush(dir) {
    let count = 0;
    let node = memDV().getUint32(HEAD, true);
    while (node !== 0) {
        const dv = memDV();
        const next = dv.getUint32(node + 0, true);
        const np = dv.getUint32(node + 4, true);
        const nl = dv.getUint32(node + 8, true);
        const dp = dv.getUint32(node + 12, true);
        const dl = dv.getUint32(node + 16, true);
        const name = Buffer.from(memU8().slice(np, np + nl)).toString('utf8');
        const data = Buffer.from(memU8().slice(dp, dp + dl));
        if (name.indexOf('..') >= 0 || name.startsWith('/')) {
            console.error('vfs: unsicherer name verworfen: ' + name);
        } else {
            const dst = join(dir, name);
            mkdirSync(dirname(dst), { recursive: true });
            writeFileSync(dst, data);
            count++;
        }
        node = next;
    }
    return count;
}

let seeded = 0;
if (mountDir) {
    for (const [rel, full] of filesIn(mountDir, '')) {
        seed(rel, readFileSync(full));
        seeded++;
    }
}
if (!quiet) { console.log('vfs: ' + seeded + ' datei(en) gemountet'); }

if (typeof e[callName] !== 'function') {
    console.error("export '" + callName + "' fehlt im modul");
    process.exit(2);
}
const result = e[callName](argN);
console.log('RESULT ' + result);

if (outDir) {
    const n = flush(outDir);
    if (!quiet) { console.log('vfs: ' + n + ' datei(en) zurueckgeschrieben nach ' + outDir); }
}
