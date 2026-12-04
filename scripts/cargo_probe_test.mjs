import { mkdtempSync, mkdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { probeCargo } from './cargo_probe.mjs';

const dir = mkdtempSync(join(tmpdir(), 'wasmrustwasm-cargo-probe-'));
function make(name, text, files = {}) {
    const d = join(dir, name);
    mkdirSync(d, { recursive: true });
    writeFileSync(join(d, 'Cargo.toml'), text);
    for (const [k, v] of Object.entries(files)) {
        writeFileSync(join(d, k), v);
    }
    return d;
}

const t0 = make('t0', '[package]\nname = "t0"\nversion = "0.1.0"\nedition = "2021"\n');
const t1 = make(
    't1',
    '[package]\nname = "t1"\nversion = "0.1.0"\n\n[dependencies]\nutil = { path = "../util" }\n'
);
const t3 = make('t3', '[package]\nname = "t3"\nversion = "0.1.0"\n\n[dependencies]\nserde = "1"\n');
const t4a = make('t4a', '[package]\nname = "t4a"\nversion = "0.1.0"\n', { 'build.rs': 'fn main() {}\n' });
const t4b = make('t4b', '[package]\nname = "t4b"\nversion = "0.1.0"\n\n[dependencies]\nserde_derive = "1"\n');

const rows = [t0, t1, t3, t4a, t4b].map((d) => probeCargo(d));
const got = rows.map((r) => r.tier).join(',');
if (got !== 'T0,T1,T3,T4,T4') {
    console.error('tiers falsch: ' + got);
    process.exit(1);
}
if (!rows[0].ownCompiler || rows[2].ownCompiler) {
    console.error('ownCompiler-Klassifikation falsch');
    process.exit(1);
}
console.log('cargo-probe ok: ' + got);
