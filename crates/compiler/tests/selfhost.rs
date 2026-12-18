use std::fs;
use std::path::Path;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

fn read(parts: &[&str]) -> String {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = String::new();
    for p in parts {
        out.push_str(&fs::read_to_string(root.join(p)).expect("quelle lesen"));
        out.push('\n');
    }
    out
}

fn validate(bytes: &[u8]) -> String {
    let dir = std::env::temp_dir().join("wasmrustwasm_selfhost");
    fs::create_dir_all(&dir).expect("tmp-verzeichnis");
    let wasm_path = dir.join("selfhost.wasm");
    fs::write(&wasm_path, bytes).expect("wasm schreiben");
    let js_path = dir.join("validate.mjs");
    let js = "import * as fs from 'node:fs';\n\
              const b = fs.readFileSync(process.argv[2]);\n\
              try { new WebAssembly.Module(b); console.log('valid'); }\n\
              catch (e) { console.log('invalid: ' + e.message); }\n";
    fs::write(&js_path, js).expect("script schreiben");
    let out = std::process::Command::new("node")
        .arg(js_path.to_str().unwrap())
        .arg(wasm_path.to_str().unwrap())
        .output();
    match out {
        Ok(o) => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        Err(_) => "validierung: node fehlt".to_string(),
    }
}

fn wall(label: &str, parts: &[&str]) {
    let src = read(parts);
    let lbl = label.to_string();
    let handle = std::thread::Builder::new()
        .stack_size(128 * 1024 * 1024)
        .spawn(move || match compiler::compile(&src) {
            Ok(bytes) => format!(
                "{lbl}: OK ({} bytes, {})",
                bytes.len(),
                validate(&bytes)
            ),
            Err(e) => format!("{lbl}: ERR [{}] {}:{} {}", e.phase, e.line, e.col, e.msg),
        })
        .expect("thread");
    println!("{}", handle.join().expect("join"));
}

#[test]
#[ignore]
fn selfhost_core_wall() {
    wall(
        "core",
        &["ast.rs", "lexer.rs", "parser.rs", "typecheck.rs", "ir.rs"],
    );
}

const SMOKE_ENTRY: &str = r#"
fn smoke_run(src: &str) -> Result<(), TError> {
    let prog = parse(src).map_err(|e: ParseError| TError {
        msg: e.msg,
    })?;
    let checked = check(prog)?;
    let _n: usize = checked.funcs.len();
    Ok(())
}

#[no_mangle]
pub extern "C" fn selfhost_parse_ok() -> Result<(), ParseError> {
    let src = "fn add(a: i32, b: i32) -> i32 { a + b }";
    let prog = parse(src)?;
    let n: usize = prog.funcs.len();
    if n == 1 {
        Ok(())
    } else {
        Err(ParseError { msg: String::new(), line: 0, col: 0 })
    }
}

#[no_mangle]
pub extern "C" fn selfhost_check_ok() -> Result<(), TError> {
    smoke_run("fn add(a: i32, b: i32) -> i32 { a + b }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_let() -> Result<(), TError> {
    smoke_run("fn f(a: i32) -> i32 { let s = a + 1; s }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_while() -> Result<(), TError> {
    smoke_run("fn f(n: i32) -> i32 { let mut s = 0; let mut i = 0; while i < n { s = s + i; i += 1; } s }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_if() -> Result<(), TError> {
    smoke_run("fn f(n: i32) -> i32 { if n > 0 { n } else { 0 - n } }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_for() -> Result<(), TError> {
    smoke_run("fn f(n: i32) -> i32 { let mut s = 0; for i in 0..n { s = s + i; } s }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_vec() -> Result<(), TError> {
    smoke_run("fn f(n: i32) -> i32 { let mut v: Vec<i32> = Vec::new(); v.push(n); v.push(n + 1); v.len() as i32 }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_iflet() -> Result<(), TError> {
    smoke_run("fn g(n: i32) -> Option<i32> { Some(n) } fn f(n: i32) -> i32 { if let Some(v) = g(n) { v } else { 0 } }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_struct() -> Result<(), TError> {
    smoke_run("struct P { x: i32 } fn f(n: i32) -> i32 { let p: P = P { x: n }; p.x + 1 }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_enum() -> Result<(), TError> {
    smoke_run("enum E { A, B(i32) } fn f(n: i32) -> i32 { let e: E = E::B(n); match e { E::A => 0, E::B(v) => v + 1 } }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_vecstruct() -> Result<(), TError> {
    smoke_run("struct P { x: i32 } fn f(n: i32) -> i32 { let mut v: Vec<P> = Vec::new(); v.push(P { x: n }); let p: P = v[0]; p.x + 1 }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_rev() -> Result<(), TError> {
    smoke_run("fn f(n: i32) -> i32 { let mut v: Vec<i32> = Vec::new(); v.push(1); v.push(2); let mut s = 0; for a in v.iter().rev() { s = s * 10 + a; } s }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_enumstr() -> Result<(), TError> {
    smoke_run("enum E { A, B(String) } fn f(n: i32) -> i32 { let e: E = E::B(\"xy\".to_string()); match e { E::A => 0, E::B(s) => s.len() as i32 + n } }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_strfield() -> Result<(), TError> {
    smoke_run("struct S { s: String, n: i32 } fn f(n: i32) -> i32 { let r: S = S { s: \"ab\".to_string(), n: n }; r.s.len() as i32 + r.n }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_vecenum() -> Result<(), TError> {
    smoke_run("enum E { A, B(i32) } fn f(n: i32) -> i32 { let mut v: Vec<E> = Vec::new(); v.push(E::B(n)); let e: E = v[0]; match e { E::A => 0, E::B(x) => x + 1 } }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_tuple() -> Result<(), TError> {
    smoke_run("fn g(n: i32) -> (i32, i32) { (n, n + 1) } fn f(n: i32) -> i32 { let (a, b) = g(n); a + b }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_fmt() -> Result<(), TError> {
    smoke_run("fn f(n: i32) -> i32 { let s: String = format!(\"x{}\", n); s.len() as i32 }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_meth() -> Result<(), TError> {
    smoke_run("struct C { n: i32 } impl C { fn bump(&self, d: i32) -> i32 { self.n + d } } fn f(n: i32) -> i32 { let c: C = C { n: n }; c.bump(2) }")
}

#[no_mangle]
pub extern "C" fn selfhost_check_nestediflet() -> Result<(), TError> {
    smoke_run("fn g(n: i32) -> Option<i32> { Some(n) } fn f(n: i32) -> i32 { let mut r = 0; if let Some(a) = g(n) { if let Some(b) = g(a) { r = b + 1; } } r }")
}
"#;

#[test]
#[ignore]
fn selfhost_run_smoke() {
    let mut src = read(&["ast.rs", "lexer.rs", "parser.rs", "typecheck.rs", "ir.rs"]);
    src.push_str(SMOKE_ENTRY);
    let handle = std::thread::Builder::new()
        .stack_size(128 * 1024 * 1024)
        .spawn(move || match compiler::compile(&src) {
            Ok(bytes) => {
                let dir = std::env::temp_dir().join("wasmrustwasm_selfhost");
                fs::create_dir_all(&dir).expect("tmp-verzeichnis");
                let wasm_path = dir.join("smoke.wasm");
                fs::write(&wasm_path, &bytes).expect("wasm schreiben");
                let js_path = dir.join("smoke.mjs");
                let js = "import * as fs from 'node:fs';\n\
                          const b = fs.readFileSync(process.argv[2]);\n\
                          const m = await WebAssembly.instantiate(b, {});\n\
                          const e = m.instance.exports;\n\
                          const ks = ['parse_ok','check_ok','check_let','check_while','check_if','check_for','check_vec','check_iflet','check_struct','check_enum','check_vecstruct','check_rev','check_enumstr','check_strfield','check_vecenum','check_tuple','check_fmt','check_meth','check_nestediflet'];\n\
                          for (const k of ks) {\n\
                            const v = e['selfhost_' + k]();\n\
                            console.log(k + '_tag=' + v[0]);\n\
                            if (v[0] === 0) { console.log(k + '_slots=' + JSON.stringify(v)); }\n\
                          }\n";
                fs::write(&js_path, js).expect("script schreiben");
                let out = std::process::Command::new("node")
                    .arg(js_path.to_str().unwrap())
                    .arg(wasm_path.to_str().unwrap())
                    .output();
                match out {
                    Ok(o) => format!(
                        "run: {} bytes\n{}{}",
                        bytes.len(),
                        String::from_utf8_lossy(&o.stdout),
                        String::from_utf8_lossy(&o.stderr)
                    ),
                    Err(_) => "run: node fehlt".to_string(),
                }
            }
            Err(e) => format!("run: ERR [{}] {}:{} {}", e.phase, e.line, e.col, e.msg),
        })
        .expect("thread");
    let out = handle.join().expect("join");
    println!("{}", out);
    assert!(out.contains("parse_ok_tag=1"), "stdout: {out}");
    assert!(out.contains("check_ok_tag=1"), "stdout: {out}");
    assert!(out.contains("check_let_tag=1"), "stdout: {out}");
    assert!(out.contains("check_while_tag=1"), "stdout: {out}");
    assert!(out.contains("check_if_tag=1"), "stdout: {out}");
    assert!(out.contains("check_for_tag=1"), "stdout: {out}");
    assert!(out.contains("check_vec_tag=1"), "stdout: {out}");
    assert!(out.contains("check_iflet_tag=1"), "stdout: {out}");
    assert!(out.contains("check_struct_tag=1"), "stdout: {out}");
    assert!(out.contains("check_enum_tag=1"), "stdout: {out}");
    assert!(out.contains("check_vecstruct_tag=1"), "stdout: {out}");
    assert!(out.contains("check_rev_tag=1"), "stdout: {out}");
    assert!(out.contains("check_enumstr_tag=1"), "stdout: {out}");
    assert!(out.contains("check_strfield_tag=1"), "stdout: {out}");
    assert!(out.contains("check_vecenum_tag=1"), "stdout: {out}");
    assert!(out.contains("check_tuple_tag=1"), "stdout: {out}");
    assert!(out.contains("check_fmt_tag=1"), "stdout: {out}");
    assert!(out.contains("check_meth_tag=1"), "stdout: {out}");
    assert!(out.contains("check_nestediflet_tag=1"), "stdout: {out}");
}

const BOOTSTRAP_ENTRY: &str = r##"
fn bootstrap_run(src: &str) -> Result<(), TError> {
    let bytes = compile(src).map_err(|e: CompileError| TError { msg: e.msg })?;
    let n: usize = bytes.len();
    if n > 0 {
        Ok(())
    } else {
        Err(TError { msg: String::from("leer") })
    }
}

fn texpr_tag(t: &TExpr) -> i32 {
    let mut tg: i32 = -1;
    if let TExpr::IntLit(_, _) = t {
        tg = 0;
    }
    if let TExpr::FloatLit(_, _) = t {
        tg = 1;
    }
    if let TExpr::BoolLit(_) = t {
        tg = 2;
    }
    if let TExpr::Var { .. } = t {
        tg = 3;
    }
    if let TExpr::Unary { .. } = t {
        tg = 4;
    }
    if let TExpr::Bin { .. } = t {
        tg = 5;
    }
    if let TExpr::Call { .. } = t {
        tg = 6;
    }
    if let TExpr::Cast { .. } = t {
        tg = 7;
    }
    if let TExpr::Bits { .. } = t {
        tg = 8;
    }
    if let TExpr::FieldGet { .. } = t {
        tg = 9;
    }
    if let TExpr::Load { .. } = t {
        tg = 10;
    }
    if let TExpr::LoadAt { .. } = t {
        tg = 11;
    }
    if let TExpr::LoadByte { .. } = t {
        tg = 12;
    }
    if let TExpr::If { .. } = t {
        tg = 13;
    }
    if let TExpr::Unreachable(_) = t {
        tg = 14;
    }
    if let TExpr::Unit = t {
        tg = 15;
    }
    tg
}

fn probe_run_code(f0: &TFn) -> i32 {
    let body: Vec<TStmt> = f0.body.clone();
    let nb: usize = body.len();
    let mut code: i32 = -1;
    if nb > 0 {
        let last: TStmt = body[nb - 1].clone();
        let mut vals: Vec<TExpr> = Vec::new();
        if let TStmt::Return { value, has } = last {
            if has {
                let v0: TExpr = *value;
                vals.push(v0);
            }
        }
        if let TStmt::MultiReturn(vs0) = last {
            vals = vs0;
        }
        {
            let nv: usize = vals.len();
            let mut v0t: i32 = -1;
            let mut lt: i32 = -1;
            let mut rt: i32 = -1;
            let mut na: i32 = -1;
            if nv > 0 {
                let v0: TExpr = vals[0].clone();
                v0t = texpr_tag(&v0);
                if let TExpr::Bin { lhs, rhs, .. } = v0 {
                    let l: TExpr = *lhs;
                    let r: TExpr = *rhs;
                    lt = texpr_tag(&l);
                    rt = texpr_tag(&r);
                    if let TExpr::Call { func, rets, args, .. } = l {
                        na = args.len() as i32;
                        code = func as i32 * 1000 + rets.len() as i32 * 100;
                    }
                }
            }
            code = nv as i32 * 1000000 + v0t * 100000 + lt * 10000 + rt * 1000 + na * 100 + code % 100;
        }
    }
    code
}

#[no_mangle]
pub extern "C" fn bootstrap_ok() -> Result<(), TError> {
    bootstrap_run("fn add(a: i32, b: i32) -> i32 { a + b }")
}

#[no_mangle]
pub extern "C" fn bootstrap_codegen() -> Result<(), TError> {
    bootstrap_run("struct P { x: i32 } fn f(n: i32) -> i32 { let p: P = P { x: n }; p.x + 1 }")
}

#[no_mangle]
pub extern "C" fn bootstrap_gap_a() -> Result<(), TError> {
    bootstrap_run("enum K { KA, KB } struct R { k: K } fn f(n: i32) -> i32 { let r: R = R { k: K::KA }; match r.k { K::KA => 1, K::KB => 2 } }")
}

#[no_mangle]
pub extern "C" fn bootstrap_gap_b() -> Result<(), TError> {
    bootstrap_run("fn f(n: i32) -> i32 { let mut v: Vec<String> = Vec::new(); if n > 0 { v.push(String::from(\"aa\")); } else { v.push(String::from(\"b\")); } let s: String = v[0].clone(); s.len() as i32 }")
}

fn bootstrap_program(id: i32) -> String {
    let mut src: String = String::new();
    if id == 0 {
        src = String::from("#[no_mangle] pub extern \"C\" fn run(n: i32) -> i32 { n * 2 + 1 }");
    } else if id == 1 {
        src = String::from("struct P { x: i32 } #[no_mangle] pub extern \"C\" fn run(n: i32) -> i32 { let p: P = P { x: n }; p.x + 1 }");
    } else if id == 2 {
        src = String::from("enum K { A, B } #[no_mangle] pub extern \"C\" fn run(n: i32) -> i32 { let k: K = K::B; match k { K::A => 0, K::B => n } }");
    } else if id == 3 {
        src = String::from("fn f(n: i32) -> i32 { let mut v: Vec<String> = Vec::new(); if n > 0 { v.push(String::from(\"aa\")); } else { v.push(String::from(\"b\")); } let s: String = v[0].clone(); s.len() as i32 } #[no_mangle] pub extern \"C\" fn run(n: i32) -> i32 { f(n) }");
    } else if id == 4 {
        src = String::from("fn g(n: i32) -> Option<i32> { if n > 0 { Some(n) } else { None } } #[no_mangle] pub extern \"C\" fn run(n: i32) -> i32 { if let Some(v) = g(n) { v + 1 } else { 0 - 1 } }");
    } else if id == 5 {
        src = String::from("fn opt(v: i32) -> Option<i32> { if v >= 0 { Some(v) } else { None } } #[no_mangle] pub extern \"C\" fn run(n: i32) -> i32 { let mut s: i32 = 0; let mut g: i32 = 0; for i in 0..n { g += 1; if g > 100 { break; } if let Some(v) = opt(i) { if v == 0 { continue; } s += 1; } s += 10; } s }");
    }
    src
}

#[no_mangle]
pub extern "C" fn compile_source(ptr: i32, len: i32) -> Result<Vec<u8>, TError> {
    let src: String = str_from_raw(ptr, len);
    let bytes = compile(&src).map_err(|e: CompileError| TError { msg: e.msg })?;
    Ok(bytes)
}

#[no_mangle]
pub extern "C" fn bootstrap_emit(id: i32) -> Result<Vec<u8>, TError> {
    let src: String = bootstrap_program(id);
    let bytes = compile(&src).map_err(|e: CompileError| TError { msg: e.msg })?;
    Ok(bytes)
}
"##;

#[test]
#[ignore]
fn selfhost_bootstrap_smoke() {
    let parts: &[&str] = &[
        "ast.rs",
        "wasmenc.rs",
        "lexer.rs",
        "parser.rs",
        "typecheck.rs",
        "ir.rs", "irmit.rs",
        "wasmmeta.rs",
        "lib.rs",
    ];
    let mut src = read(parts);
    src.push_str(BOOTSTRAP_ENTRY);
    let handle = std::thread::Builder::new()
        .stack_size(128 * 1024 * 1024)
        .spawn(move || match compiler::compile(&src) {
            Ok(bytes) => {
                let dir = std::env::temp_dir().join("wasmrustwasm_selfhost");
                fs::create_dir_all(&dir).expect("tmp");
                let wp = dir.join("bootstrap.wasm");
                fs::write(&wp, &bytes).expect("wasm schreiben");
                let js = dir.join("bootstrap.cjs");
                let script = "(async()=>{\n\
                    const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n\
                    const r=await WebAssembly.instantiate(b,{});const e=r.instance.exports;\n\
                    const ks=['bootstrap_ok','bootstrap_codegen','bootstrap_gap_a','bootstrap_gap_b'];\n\
                    for(const k of ks){try{console.log(k+'='+e[k]()[0]);}catch(err){console.log(k+'=trap');}}\n\
                    const exp=[11,6,5,2,6,22];\n\
                    for(let id=0;id<exp.length;id++){\n\
                    try{\n\
                    const v=e.bootstrap_emit(id);\n\
                    if(v[0]!==1){console.log('emit'+id+'=err');continue;}\n\
                    const ptr=v[1],len=v[2];\n\
                    const dv=new DataView(e.memory.buffer);\n\
                    const bytes=new Uint8Array(len);\n\
                    for(let i=0;i<len;i++){bytes[i]=dv.getUint8(ptr+i);}\n\
                    const mm=await WebAssembly.instantiate(bytes.buffer,{});\n\
                    const val=mm.instance.exports.run(id===5?3:5);\n\
                    console.log('emit'+id+'='+val+' want='+exp[id]);\n\
                    }catch(err){console.log('emit'+id+'=trap');}\n\
                    }\n\
                    const compileExternal=async(text,arg)=>{\n\
                    try{\n\
                    const tb=new TextEncoder().encode(text);\n\
                    const ip=e.alloc(tb.length);\n\
                    new Uint8Array(e.memory.buffer,ip,tb.length).set(tb);\n\
                    const cr=e.compile_source(ip,tb.length);\n\
                    if(cr[0]!==1){return -999;}\n\
                    const dv2=new DataView(e.memory.buffer);\n\
                    const eb=new Uint8Array(cr[2]);\n\
                    for(let i=0;i<cr[2];i++){eb[i]=dv2.getUint8(cr[1]+i);}\n\
                    const em=await WebAssembly.instantiate(eb.buffer,{});\n\
                    return em.instance.exports.run(arg);\n\
                    }catch(err){return -998;}\n\
                    };\n\
                    console.log('external1='+await compileExternal('struct P { x: i32 } fn g(n: i32) -> i32 { let p: P = P { x: n }; p.x + 1 } #[no_mangle] pub extern \\\"C\\\" fn run(n: i32) -> i32 { let mut v: Vec<String> = Vec::new(); if n > 0 { v.push(String::from(\\\"aa\\\")); } let s: String = v[0].clone(); g(n) + s.len() as i32 }',5)+' want=8');\n\
                    console.log('external2='+await compileExternal('#[no_mangle] pub extern \\\"C\\\" fn run(n: i32) -> i32 { let mut s: i32 = 0; for i in 0..n { s += i; } s }',5)+' want=10');\n\
                    })();";
                fs::write(&js, script).expect("js schreiben");
                let out = std::process::Command::new("node")
                    .arg(js.to_str().unwrap())
                    .arg(wp.to_str().unwrap())
                    .output()
                    .expect("node");
                format!(
                    "bootstrap: {} bytes | {} | {}",
                    bytes.len(),
                    String::from_utf8_lossy(&out.stdout).trim(),
                    String::from_utf8_lossy(&out.stderr).trim()
                )
            }
            Err(e) => format!("bootstrap: ERR [{}] {}:{} {}", e.phase, e.line, e.col, e.msg),
        })
        .expect("thread");
    let line = handle.join().expect("join");
    assert!(line.contains("bootstrap_ok=1"), "{line}");
    assert!(line.contains("bootstrap_codegen=1"), "{line}");
    assert!(line.contains("bootstrap_gap_a=1"), "{line}");
    assert!(line.contains("bootstrap_gap_b=1"), "{line}");
    assert!(line.contains("emit0=11 want=11"), "{line}");
    assert!(line.contains("emit1=6 want=6"), "{line}");
    assert!(line.contains("emit2=5 want=5"), "{line}");
    assert!(line.contains("emit3=2 want=2"), "{line}");
    assert!(line.contains("emit4=6 want=6"), "{line}");
    assert!(line.contains("emit5=22 want=22"), "{line}");
    assert!(line.contains("external1=8 want=8"), "{line}");
    assert!(line.contains("external2=10 want=10"), "{line}");
    println!("{line}");
}

#[test]
#[ignore]
fn selfhost_whole_wall() {
    wall(
        "whole",
        &[
            "ast.rs",
            "wasmenc.rs",
            "lexer.rs",
            "parser.rs",
            "typecheck.rs",
        "ir.rs", "irmit.rs",
            "wasmmeta.rs",
            "lib.rs",
        ],
    );
}

#[test]
#[ignore]
fn selfhost_cli_compile() {
    let parts: &[&str] = &[
        "ast.rs",
        "wasmenc.rs",
        "lexer.rs",
        "parser.rs",
        "typecheck.rs",
        "ir.rs", "irmit.rs",
        "wasmmeta.rs",
        "lib.rs",
    ];
    let mut src = read(parts);
    src.push_str(BOOTSTRAP_ENTRY);
    let handle = std::thread::Builder::new()
        .stack_size(128 * 1024 * 1024)
        .spawn(move || compiler::compile(&src))
        .expect("thread");
    let module = handle.join().expect("join").expect("selfhost-modul");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = root.join("target/wasmrustwasm");
    fs::create_dir_all(&dir).expect("target-dir");
    let compiler_wasm = dir.join("compiler_cli.wasm");
    fs::write(&compiler_wasm, &module).expect("compiler_cli.wasm");
    let sample = dir.join("sample.rs");
    fs::write(
        &sample,
        "struct P { x: i32 }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let p: P = P { x: n };\n    p.x + 2\n}\n",
    )
    .expect("sample.rs");
    let out_wasm = dir.join("sample.wasm");
    let script = root.join("scripts/selfhost_compile.mjs");
    let out = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(compiler_wasm.to_str().unwrap())
        .arg(sample.to_str().unwrap())
        .arg(out_wasm.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert!(
        stdout.starts_with("OK "),
        "stdout: {stdout}\nstderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let js = dir.join("sample_run.cjs");
    let run_script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                      WebAssembly.instantiate(b,{}).then(r=>{console.log('run='+r.instance.exports.run(5));});";
    fs::write(&js, run_script).expect("js");
    let out2 = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(out_wasm.to_str().unwrap())
        .output()
        .expect("node");
    let stdout2 = String::from_utf8_lossy(&out2.stdout).trim().to_string();
    assert_eq!(stdout2, "run=7", "stderr: {}", String::from_utf8_lossy(&out2.stderr));
    println!("cli: {stdout} | {stdout2}");
}

#[test]
#[ignore]
fn selfhost_project_zip() {
    let parts: &[&str] = &[
        "ast.rs",
        "wasmenc.rs",
        "lexer.rs",
        "parser.rs",
        "typecheck.rs",
        "ir.rs", "irmit.rs",
        "wasmmeta.rs",
        "lib.rs",
    ];
    let mut src = read(parts);
    src.push_str(BOOTSTRAP_ENTRY);
    let handle = std::thread::Builder::new()
        .stack_size(128 * 1024 * 1024)
        .spawn(move || compiler::compile(&src))
        .expect("thread");
    let module = handle.join().expect("join").expect("selfhost-modul");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let dir = root.join("target/wasmrustwasm");
    fs::create_dir_all(&dir).expect("target-dir");
    let compiler_wasm = dir.join("compiler_project.wasm");
    fs::write(&compiler_wasm, &module).expect("compiler_project.wasm");
    let proj = dir.join("proj");
    fs::create_dir_all(proj.join("src")).expect("proj/src");
    if proj.join("wasmrustwasm.toml").exists() {
        fs::remove_file(proj.join("wasmrustwasm.toml")).expect("altes manifest entfernen");
    }
    fs::write(
        proj.join("Cargo.toml"),
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    )
    .expect("Cargo.toml");
    fs::write(
        proj.join("src/lib.rs"),
        "mod util;\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    helper(n) + 1\n}\n",
    )
    .expect("lib.rs");
    fs::write(
        proj.join("src/util.rs"),
        "fn helper(n: i32) -> i32 {\n    n * 2\n}\n",
    )
    .expect("util.rs");
    let script = root.join("scripts/selfhost_build.mjs");
    let out_zip = dir.join("demo-out.zip");
    let out_dir = dir.join("demo-out");
    let out = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(compiler_wasm.to_str().unwrap())
        .arg(proj.to_str().unwrap())
        .arg(out_zip.to_str().unwrap())
        .arg("--outdir")
        .arg(out_dir.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert!(
        stdout.contains("OK ") && stdout.contains("name=demo"),
        "stdout: {stdout}\nstderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let zip_bytes = fs::read(&out_zip).expect("out zip");
    assert_eq!(&zip_bytes[0..4], b"PK\x03\x04");
    let zip_text = String::from_utf8_lossy(&zip_bytes).to_string();
    assert!(zip_text.contains("demo.wasm"), "zip ohne demo.wasm");
    assert!(zip_text.contains("demo.js"), "zip ohne demo.js");
    let glue = fs::read_to_string(out_dir.join("demo.js")).expect("glue");
    assert!(glue.contains("export const EXPORTS"), "glue: {glue}");
    assert!(glue.contains("\"run\""), "glue ohne run: {glue}");
    let dts = fs::read_to_string(out_dir.join("demo.d.ts")).expect("demo.d.ts");
    assert!(dts.contains("interface DemoExports"), "d.ts: {dts}");
    assert!(dts.contains("run(arg0: number): number;"), "d.ts ohne signatur: {dts}");
    assert!(dts.contains("Promise<DemoExports>"), "d.ts ohne load: {dts}");
    let html = fs::read_to_string(out_dir.join("index.html")).expect("index.html");
    assert!(html.contains("<title>demo</title>"), "html: {html}");
    assert!(html.contains("\"name\":\"run\""), "html ohne meta: {html}");
    assert!(html.contains("./demo.js"), "html ohne glue-import: {html}");
    assert!(zip_text.contains("demo.d.ts"), "zip ohne demo.d.ts");
    assert!(zip_text.contains("index.html"), "zip ohne index.html");
    let js = dir.join("demo_run.cjs");
    let run_script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                      WebAssembly.instantiate(b,{}).then(r=>{console.log('run='+r.instance.exports.run(5));});";
    fs::write(&js, run_script).expect("js");
    let out2 = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(out_dir.join("demo.wasm").to_str().unwrap())
        .output()
        .expect("node");
    let stdout2 = String::from_utf8_lossy(&out2.stdout).trim().to_string();
    assert_eq!(stdout2, "run=11", "stderr: {}", String::from_utf8_lossy(&out2.stderr));

    let zip_helper = root.join("scripts/selfhost_zip.mjs");
    let pack = dir.join("pack.mjs");
    let pack_script = format!(
        "import {{ writeZipStore }} from {:?};\n\
         import {{ readFileSync, readdirSync, statSync, writeFileSync }} from 'node:fs';\n\
         import {{ join }} from 'node:path';\n\
         const root=process.argv[2];const out=process.argv[3];const files=[];\n\
         function walk(base){{for(const n of readdirSync(join(root,base))){{\n\
         const rel=base?base+'/'+n:n;const full=join(root,rel);\n\
         if(statSync(full).isDirectory())walk(rel);\n\
         else files.push({{name:rel,data:readFileSync(full)}});}}}}\n\
         walk('');writeFileSync(out,writeZipStore(files));\n",
        zip_helper.to_str().unwrap()
    );
    fs::write(&pack, pack_script).expect("pack.mjs");
    let in_zip = dir.join("demo-in.zip");
    let out_pack = std::process::Command::new("node")
        .arg(pack.to_str().unwrap())
        .arg(proj.to_str().unwrap())
        .arg(in_zip.to_str().unwrap())
        .output()
        .expect("node pack");
    assert!(
        out_pack.status.success(),
        "pack stderr: {}",
        String::from_utf8_lossy(&out_pack.stderr)
    );
    let out_zip2 = dir.join("demo-out2.zip");
    let out_dir2 = dir.join("demo-out2");
    let out3 = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(compiler_wasm.to_str().unwrap())
        .arg(in_zip.to_str().unwrap())
        .arg(out_zip2.to_str().unwrap())
        .arg("--outdir")
        .arg(out_dir2.to_str().unwrap())
        .output()
        .expect("node");
    let stdout3 = String::from_utf8_lossy(&out3.stdout).trim().to_string();
    assert!(
        stdout3.contains("OK ") && stdout3.contains("name=demo"),
        "zip-in stdout: {stdout3}\nstderr: {}",
        String::from_utf8_lossy(&out3.stderr)
    );
    let out4 = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(out_dir2.join("demo.wasm").to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out4.stdout).trim(),
        "run=11",
        "zip-in stderr: {}",
        String::from_utf8_lossy(&out4.stderr)
    );
    fs::write(
        proj.join("wasmrustwasm.toml"),
        "[glue]\nmode = \"minimal\"\nname = \"demo2\"\n",
    )
    .expect("manifest");
    let out_zip3 = dir.join("demo-out3.zip");
    let out_dir3 = dir.join("demo-out3");
    let out5 = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(compiler_wasm.to_str().unwrap())
        .arg(proj.to_str().unwrap())
        .arg(out_zip3.to_str().unwrap())
        .arg("--outdir")
        .arg(out_dir3.to_str().unwrap())
        .output()
        .expect("node");
    let stdout5 = String::from_utf8_lossy(&out5.stdout).trim().to_string();
    assert!(
        stdout5.contains("OK ") && stdout5.contains("name=demo2"),
        "manifest stdouth: {stdout5}\nstderr: {}",
        String::from_utf8_lossy(&out5.stderr)
    );
    assert!(out_dir3.join("demo2.js").exists(), "manifest ohne demo2.js");
    assert!(out_dir3.join("demo2.d.ts").exists(), "manifest ohne demo2.d.ts");
    let out6 = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(out_dir3.join("demo2.wasm").to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out6.stdout).trim(),
        "run=11",
        "manifest stderr: {}",
        String::from_utf8_lossy(&out6.stderr)
    );
    fs::write(
        proj.join("wasmrustwasm.toml"),
        "[glue]\nmode = \"bindgen\"\nname = \"demo2\"\n",
    )
    .expect("manifest bindgen");
    let out7 = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(compiler_wasm.to_str().unwrap())
        .arg(proj.to_str().unwrap())
        .arg(dir.join("demo-out4.zip").to_str().unwrap())
        .output()
        .expect("node");
    assert!(
        !out7.status.success(),
        "bindgen-modus muss im selfhost-treiber abgelehnt werden"
    );
    let err7 = String::from_utf8_lossy(&out7.stderr);
    assert!(
        err7.contains("not supported"),
        "bindgen stderr: {err7}"
    );
    println!("project: {stdout} | zip-in: {stdout3} | manifest: {stdout5}");
}

#[test]
#[ignore]
fn selfhost_fixpoint() {
    let t0: Instant = Instant::now();
    let parts: &[&str] = &[
        "ast.rs",
        "wasmenc.rs",
        "lexer.rs",
        "parser.rs",
        "typecheck.rs",
        "ir.rs", "irmit.rs",
        "wasmmeta.rs",
        "lib.rs",
    ];
    let mut src = read(parts);
    src.push_str(BOOTSTRAP_ENTRY);
    let tn: Instant = Instant::now();
    let handle = std::thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(move || compiler::compile(&src))
        .expect("thread");
    let compiler1 = handle.join().expect("join").expect("compiler1");
    let native_ms: u128 = tn.elapsed().as_millis();
    let v1 = validate(&compiler1);
    assert_eq!(v1, "valid", "compiler1 invalid: {v1}");
    let dir = std::env::temp_dir().join("wasmrustwasm_selfhost");
    fs::create_dir_all(&dir).expect("tmp");
    let c1 = dir.join("fix_compiler1.wasm");
    let c2 = dir.join("fix_compiler2.wasm");
    let sp = dir.join("fix_src.txt");
    fs::write(&c1, &compiler1).expect("c1");
    let mut full = read(parts);
    full.push_str(BOOTSTRAP_ENTRY);
    fs::write(&sp, &full).expect("src");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let script = root.join("scripts").join("selfhost_fixpoint.mjs");
    let out = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(c1.to_str().unwrap())
        .arg(c2.to_str().unwrap())
        .arg(sp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "fixpoint node: {stderr}");
    assert!(stdout.contains("FIXPOINT=1"), "fixpoint stdout: {stdout}\nstderr: {stderr}");
    let c2_len: u64 = fs::metadata(&c2).map(|m| m.len()).unwrap_or(0);
    let secs: u64 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let ms: u128 = t0.elapsed().as_millis();
    let mut guest1_ms: u128 = 0;
    let mut guest2_ms: u128 = 0;
    let mut wasm_mem_mib: u128 = 0;
    let mut max_rss_mib: u128 = 0;
    for tok in stdout.split_whitespace() {
        if let Some(v) = tok.strip_prefix("guest1_ms=") {
            guest1_ms = v.parse::<u128>().unwrap_or(0);
        }
        if let Some(v) = tok.strip_prefix("guest2_ms=") {
            guest2_ms = v.parse::<u128>().unwrap_or(0);
        }
        if let Some(v) = tok.strip_prefix("wasm_mem_mib=") {
            wasm_mem_mib = v.parse::<u128>().unwrap_or(0);
        }
        if let Some(v) = tok.strip_prefix("max_rss_mib=") {
            max_rss_mib = v.parse::<u128>().unwrap_or(0);
        }
    }
    let compat_dir = root.join("compat");
    fs::create_dir_all(&compat_dir).expect("compat dir");
    let report = format!(
        "{{\n  \"schema\": 1,\n  \"kind\": \"selfhost-fixpoint\",\n  \"generated_unix\": {},\n  \"c1_bytes\": {},\n  \"c2_bytes\": {},\n  \"equal\": true,\n  \"duration_ms\": {},\n  \"native_ms\": {},\n  \"guest1_ms\": {},\n  \"guest2_ms\": {},\n  \"wasm_mem_mib\": {},\n  \"max_rss_mib\": {}\n}}\n",
        secs,
        compiler1.len(),
        c2_len,
        ms,
        native_ms,
        guest1_ms,
        guest2_ms,
        wasm_mem_mib,
        max_rss_mib
    );
    fs::write(compat_dir.join("fixpoint.json"), report).expect("fixpoint json");
    println!("fixpoint: {}", stdout.trim());
}

#[test]
#[ignore]
fn selfhost_runner_api() {
    let parts: &[&str] = &[
        "ast.rs",
        "wasmenc.rs",
        "lexer.rs",
        "parser.rs",
        "typecheck.rs",
        "ir.rs", "irmit.rs",
        "wasmmeta.rs",
        "lib.rs",
    ];
    let mut src = read(parts);
    src.push_str(BOOTSTRAP_ENTRY);
    let handle = std::thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(move || compiler::compile(&src))
        .expect("thread");
    let module = handle.join().expect("join").expect("runner-compiler");
    let dir = std::env::temp_dir().join("wasmrustwasm_selfhost");
    fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("runner_compiler.wasm");
    fs::write(&wp, &module).expect("wasm");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let script = root.join("scripts").join("rust_runner_test.mjs");
    let out = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "runner fehlgeschlagen: {stdout}\n{stderr}"
    );
    assert!(stdout.contains("direct=6"), "stdout: {stdout}");
    assert!(stdout.contains("eval5=16"), "stdout: {stdout}");
    assert!(stdout.contains("evalneg=3"), "stdout: {stdout}");
    assert!(stdout.contains("OK"), "stdout: {stdout}");
    println!("runner: {}", stdout.trim().replace('\n', " | "));
}

#[test]
#[ignore]
fn selfhost_build_server() {
    let parts: &[&str] = &[
        "ast.rs",
        "wasmenc.rs",
        "lexer.rs",
        "parser.rs",
        "typecheck.rs",
        "ir.rs", "irmit.rs",
        "wasmmeta.rs",
        "lib.rs",
    ];
    let mut src = read(parts);
    src.push_str(BOOTSTRAP_ENTRY);
    let handle = std::thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(move || compiler::compile(&src))
        .expect("thread");
    let module = handle.join().expect("join").expect("server-compiler");
    let dir = std::env::temp_dir().join("wasmrustwasm_selfhost");
    fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("server_compiler.wasm");
    fs::write(&wp, &module).expect("wasm");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let script = root.join("scripts").join("build_server_test.mjs");
    let port = "18789";
    let out = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .arg(port)
        .current_dir(&root)
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "build-server fehlgeschlagen: {stdout}\n{stderr}"
    );
    assert!(stdout.contains("run(5)=6"), "stdout: {stdout}");
    assert!(stdout.contains("errorpath=400"), "stdout: {stdout}");
    println!("build-server: {}", stdout.trim().replace('\n', " | "));
}

#[test]
#[ignore]
fn native_rust_build_agent() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let script = root.join("scripts").join("rust_build_agent_test.mjs");
    let out = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg("18791")
        .current_dir(&root)
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        out.status.success(),
        "rust-build-agent fehlgeschlagen: {stdout}\n{stderr}"
    );
    assert!(stdout.contains("ok run(5)=6"), "stdout: {stdout}");
    println!("rust-build-agent: {}", stdout.trim());
}
