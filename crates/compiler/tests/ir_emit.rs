use std::fs;
use std::path::Path;
use std::process::Command;

fn run_wasm(wasm: &[u8], dir: &Path, tag: &str, arg: i32) -> String {
    let wp = dir.join(format!("{tag}.wasm"));
    fs::write(&wp, wasm).expect("wasm schreiben");
    let js = dir.join(format!("{tag}.cjs"));
    let script = "const fs=require('fs');\
                  const n=Number(process.argv[3]);\
                  WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{}).then(r=>{\
                    try { console.log(String(r.instance.exports.run(n))); }\
                    catch(e) { console.log('TRAP'); }\
                  });";
    fs::write(&js, script).expect("js schreiben");
    let out = Command::new("node")
        .arg(&js)
        .arg(&wp)
        .arg(arg.to_string())
        .output()
        .expect("node");
    assert!(
        out.status.success(),
        "node: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn compare_program(src: &str, dir: &Path, args: &[i32]) {
    let ast = compiler::parser::parse(src).expect("parse");
    let mut irs: Vec<compiler::ir::IrFn> = Vec::new();
    let prog = compiler::typecheck::check_with_ir(ast, &mut irs).expect("check_with_ir");
    let ir_wasm = compiler::irmit::emit_ir(&prog, &irs).expect("ir-emit");
    let old_wasm = compiler::compile(src).expect("compile");
    assert_eq!(&ir_wasm[0..4], b"\0asm");
    for arg in args {
        let old = run_wasm(&old_wasm, dir, "old", *arg);
        let new = run_wasm(&ir_wasm, dir, "new", *arg);
        assert_eq!(new, old, "IR-Emitter weicht bei run({arg}) ab: new={new} old={old}");
    }
}

#[test]
fn ir_emitter_fib_und_schleife() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_emit_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
fn fib(n: i32) -> i32 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    while i <= n {
        s += fib(i);
        i += 1;
    }
    s
}
"#;
    compare_program(src, &dir, &[0, 1, 5, 10, 15]);
}

#[test]
fn ir_emitter_casts_und_bool() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_cast_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: f64 = n as f64 / 2.0;
    let y: i32 = x as i32;
    let b: bool = n > 3 && n < 100;
    let mut z: i32 = y;
    if b { z = z + 10; } else { z = z - 1; }
    z
}
"#;
    compare_program(src, &dir, &[0, 3, 7, 42, -4]);
}

#[test]
fn ir_emitter_strings() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_str_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
fn label(n: i32) -> String {
    if n > 0 { String::from("pos") } else { String::from("neg") }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = label(n);
    let t: String = String::from("abc");
    let mut r: i32 = s.len() as i32 + t.len() as i32;
    if s == t { r = r + 100; }
    r
}
"#;
    compare_program(src, &dir, &[0, 3, 7]);
}

#[test]
fn ir_emitter_vec_string_push() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_vecstr_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<String> = Vec::new();
    v.push("ab");
    v.push("cde");
    let a: String = v[0];
    let b: String = v[1];
    a.len() as i32 + b.len() as i32 + n
}
"#;
    compare_program(src, &dir, &[0, 3, 7]);
}

#[test]
fn ir_emitter_vec_struct_push_und_extend() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_vecst_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
struct P { x: i32, y: i32 }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<P> = Vec::new();
    v.push(P { x: n, y: 2 });
    let mut w: Vec<P> = Vec::new();
    w.push(P { x: 3, y: 4 });
    v.extend(w);
    v[0].x + v[0].y + v[1].x + v[1].y
}
"#;
    compare_program(src, &dir, &[0, 3, 7]);
}

#[test]
fn ir_emitter_string_push_char() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_strpush_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = String::from("ab");
    s.push('c');
    s.push('d');
    s.len() as i32 + n
}
"#;
    compare_program(src, &dir, &[0, 3, 7]);
}

#[test]
fn ir_emitter_enums_und_match() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_enum_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
enum K { A, B(i32), C(i32, i32) }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut k: K = K::A;
    if n > 0 {
        k = K::B(n);
    }
    if n > 10 {
        k = K::C(n, 2);
    }
    match k {
        K::A => 7,
        K::B(x) => x * 2,
        K::C(a, b) => a + b,
    }
}
"#;
    compare_program(src, &dir, &[0, 3, 7, 20]);
}

#[test]
fn ir_emitter_struct_parameter_und_return() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_struct_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
struct P { x: i32, y: i32 }

fn make(n: i32) -> P {
    P { x: n, y: n + 1 }
}

fn sum(p: P) -> i32 {
    p.x * 2 + p.y
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = make(n);
    sum(p)
}
"#;
    compare_program(src, &dir, &[0, 3, 7, 20]);
}

#[test]
fn ir_emitter_tupel_rueckgabe() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_tuple_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
fn pair(n: i32) -> (i32, i32) {
    (n, n + 1)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = pair(n);
    a + b * 2
}
"#;
    compare_program(src, &dir, &[0, 3, 7, 20]);
}

#[test]
fn ir_emitter_vec_push_und_index() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_vec_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < n {
        v.push(i * 2);
        i += 1;
    }
    let mut s: i32 = 0;
    let mut j: i32 = 0;
    while j < v.len() as i32 {
        s += v[j];
        j += 1;
    }
    s + v.len() as i32
}
"#;
    compare_program(src, &dir, &[0, 1, 5, 10]);
}

#[test]
fn ir_emitter_mut_copy_back() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_mut_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
fn bump(x: &mut i32) {
    *x += 2;
}

struct P { x: i32, y: i32 }

fn bump_p(p: &mut P) {
    p.x += 1;
    p.y += 3;
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: i32 = n;
    bump(&mut a);
    bump(&mut a);
    let mut p: P = P { x: 1, y: 2 };
    bump_p(&mut p);
    a + p.x + p.y
}
"#;
    compare_program(src, &dir, &[0, 3, 7]);
}

#[test]
fn ir_emitter_boxed_parameter() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_boxp_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let mut fields = String::new();
    let mut init = String::new();
    let mut i = 0;
    while i < 70 {
        fields.push_str(&format!("f{i}: i32, "));
        if i == 0 {
            init.push_str("f0: n, ");
        } else if i == 69 {
            init.push_str("f69: 2, ");
        } else {
            init.push_str(&format!("f{i}: 0, "));
        }
        i += 1;
    }
    let src = format!(
        "struct Big {{ {fields} }}\n\
         fn sum(p: Big) -> i32 {{ p.f0 + p.f17 + p.f69 }}\n\
         #[no_mangle]\n\
         pub extern \"C\" fn run(n: i32) -> i32 {{\n\
             let b: Big = Big {{ {init} }};\n\
             sum(b)\n\
         }}\n"
    );
    compare_program(&src, &dir, &[0, 3, 7]);
}

#[test]
fn ir_emitter_boxed_return() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ir_boxr_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let mut fields = String::new();
    let mut init = String::new();
    let mut i = 0;
    while i < 513 {
        fields.push_str(&format!("f{i}: i32, "));
        if i == 0 {
            init.push_str("f0: n, ");
        } else if i == 512 {
            init.push_str("f512: 3, ");
        } else {
            init.push_str(&format!("f{i}: 0, "));
        }
        i += 1;
    }
    let src = format!(
        "struct Big {{ {fields} }}\n\
         fn make(n: i32) -> Big {{ Big {{ {init} }} }}\n\
         #[no_mangle]\n\
         pub extern \"C\" fn run(n: i32) -> i32 {{\n\
             let b: Big = make(n);\n\
             b.f0 + b.f512\n\
         }}\n"
    );
    compare_program(&src, &dir, &[0, 3, 7]);
}

#[test]
fn check_with_ir_leert_tstmt_baume() {
    let src = "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n + 1 }\n";
    let ast = compiler::parser::parse(src).expect("parse");
    let mut irs: Vec<compiler::ir::IrFn> = Vec::new();
    let prog = compiler::typecheck::check_with_ir(ast, &mut irs).expect("check");
    assert_eq!(irs.len(), prog.funcs.len());
    for f in prog.funcs.iter() {
        assert!(f.body.is_empty(), "TFn.body muss geleert sein: {}", f.name);
    }
    assert!(!irs[0].stmts.is_empty() || !irs[0].exprs.is_empty());
}

#[test]
fn stream_pfad_byte_identisch_zu_collect() {
    let cases = [
        "fn fib(n: i32) -> i32 { if n < 2 { n } else { fib(n - 1) + fib(n - 2) } } #[no_mangle] pub extern \"C\" fn run(n: i32) -> i32 { fib(n) }",
        "struct P { x: i32, y: i32 } #[no_mangle] pub extern \"C\" fn run(n: i32) -> i32 { let mut v: Vec<P> = Vec::new(); v.push(P { x: n, y: 2 }); v[0].x + v[0].y }",
        "enum K { A, B(i32) } #[no_mangle] pub extern \"C\" fn run(n: i32) -> i32 { let mut k: K = K::A; if n > 0 { k = K::B(n); } match k { K::A => 7, K::B(x) => x * 2 } }",
    ];
    for src in cases {
        let ast = compiler::parser::parse(src).expect("parse");
        let mut irs: Vec<compiler::ir::IrFn> = Vec::new();
        let prog = compiler::typecheck::check_with_ir(ast, &mut irs).expect("check");
        let collect = compiler::irmit::emit_ir(&prog, &irs).expect("emit_ir");
        let streamed = compiler::compile(src).expect("compile");
        assert_eq!(
            collect, streamed,
            "Streaming-Pfad weicht vom Collect-Pfad ab ({src})"
        );
    }
}
