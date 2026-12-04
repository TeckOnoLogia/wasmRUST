#!/usr/bin/env node
import { readFileSync, writeFileSync, mkdtempSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const cli = process.argv[2] ?? join(root, 'target', 'debug', 'wasmrustwasm');
const dir = mkdtempSync(join(tmpdir(), 'wasmrustwasm-arena-stage-'));

function read(name) {
    return readFileSync(join(root, 'crates', 'compiler', 'src', name), 'utf8');
}

const parts = [
    'ast.rs',
    'wasmenc.rs',
    'lexer.rs',
    'parser.rs',
    'typecheck.rs',
    'ir.rs',
    'irmit.rs',
    'wasmmeta.rs',
    'lib.rs',
];
let source = '';
for (const p of parts) source += read(p) + '\n';

source += `
#[no_mangle]
pub extern "C" fn stage_parse(ptr: i32, len: i32) -> Result<i32, TError> {
    let src: String = str_from_raw(ptr, len);
    let prog = parse(&src).map_err(|e: ParseError| TError { msg: e.msg })?;
    Ok(prog.funcs.len() as i32)
}

#[no_mangle]
pub extern "C" fn stage_check(ptr: i32, len: i32) -> Result<i32, TError> {
    let src: String = str_from_raw(ptr, len);
    let prog = prepare(&src).map_err(|e: ParseError| TError { msg: e.msg })?;
    let checked = check(prog)?;
    Ok(checked.funcs.len() as i32)
}

#[no_mangle]
pub extern "C" fn stage_emit(ptr: i32, len: i32) -> Result<i32, TError> {
    let src: String = str_from_raw(ptr, len);
    let bytes = compile(&src).map_err(|e: CompileError| TError { msg: e.msg })?;
    Ok(bytes.len() as i32)
}
`;

const srcPath = join(dir, 'arena_probe.rs');
const wasmPath = join(dir, 'arena_probe.wasm');
writeFileSync(srcPath, source);
execFileSync(cli, ['ir-emit', srcPath, '-o', wasmPath], { stdio: 'inherit' });

const wasm = readFileSync(wasmPath);
const srcBytes = Buffer.from(source);

function decode(memory, r) {
    const dv = new DataView(memory.buffer);
    if (r[0] === 1) return { ok: true, value: r[1] };
    for (const [bp, ln] of [[2, 3], [4, 5]]) {
        const base = r[bp] >>> 0;
        const n = r[ln] >>> 0;
        if (n > 0 && n < 4000 && base + n <= memory.buffer.byteLength) {
            let s = '';
            for (let k = 0; k < n; k++) s += String.fromCharCode(dv.getUint8(base + k));
            return { ok: false, error: s };
        }
    }
    return { ok: false, error: JSON.stringify(Array.from(r)) };
}

const stages = {};
async function run(name) {
    const { instance } = await WebAssembly.instantiate(wasm, {});
    const e = instance.exports;
    const p = e.alloc(srcBytes.length);
    new Uint8Array(e.memory.buffer, p, srcBytes.length).set(srcBytes);
    const before = Math.round(e.memory.buffer.byteLength / 1048576);
    try {
        const r = e[name](p, srcBytes.length);
        const d = decode(e.memory, r);
        const after = Math.round(e.memory.buffer.byteLength / 1048576);
        stages[name] = { ok: d.ok, value: d.ok ? d.value : 0, memMiB: after, delta: after - before };
        if (!d.ok) stages[name].error = d.error;
        console.log(
            name +
                ' ok=' +
                d.ok +
                ' value=' +
                (d.ok ? d.value : d.error) +
                ' memMiB=' +
                after +
                ' (delta ' +
                (after - before) +
                ')'
        );
    } catch (err) {
        const after = Math.round(e.memory.buffer.byteLength / 1048576);
        stages[name] = { ok: false, value: 0, memMiB: after, delta: after - before, trap: String(err && err.message ? err.message : err) };
        console.log(
            name +
                ' trap=' +
                String(err && err.message ? err.message : err) +
                ' memMiB=' +
                after +
                ' (delta ' +
                (after - before) +
                ')'
        );
    }
}

for (const name of ['stage_parse', 'stage_check', 'stage_emit']) {
    await run(name);
}

let peak = 0;
let allOk = true;
for (const st of Object.values(stages)) {
    if (st.memMiB > peak) peak = st.memMiB;
    if (!st.ok) allOk = false;
}
const report = {
    schema: 1,
    kind: 'arena-stage',
    generated: new Date().toISOString(),
    node_stack_kb: Number(process.env.WASMRUSTWASM_NODE_STACK_KB ?? 4000),
    stages,
    peak_mib: peak,
    all_ok: allOk,
};
writeFileSync(join(root, 'compat', 'arena-stage.json'), JSON.stringify(report, null, 2) + '\n');
console.log('arena-stage: peak ' + peak + ' MiB, alle stufen ' + (allOk ? 'ok' : 'FEHLER') + ' -> compat/arena-stage.json');
