use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn link_extra() -> &'static [&'static str] {
    if cfg!(target_os = "linux") {
        &["-lm"]
    } else {
        &[]
    }
}

fn tool_ok(cmd: &str) -> bool {
    matches!(Command::new(cmd).arg("--version").output(), Ok(o) if o.status.success())
}

fn build_c(prog: &compiler::typecheck::Program, dir: &Path) -> PathBuf {
    let mut c = backend_c::emit_c(prog).expect("emit c");
    c.push_str("#include <stdint.h>\n#include <stdio.h>\n#include <stdlib.h>\n");
    c.push_str("extern int32_t run(int32_t);\n");
    c.push_str("int main(int argc, char **argv) {\n");
    c.push_str("    int32_t n = argc > 1 ? (int32_t)atoi(argv[1]) : 0;\n");
    c.push_str("    printf(\"%d\\n\", run(n));\n    return 0;\n}\n");
    let cs = dir.join("diff.c");
    let bin = dir.join("diff-bin");
    fs::write(&cs, c).expect("c");
    let out = Command::new("clang")
        .arg("-std=c11")
        .arg("-O1")
    .args(link_extra())
        .arg("-o")
        .arg(&bin)
        .arg(&cs)
        .output()
        .expect("clang");
    assert!(
        out.status.success(),
        "clang: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    bin
}

fn run_c(bin: &Path, arg: i32) -> (bool, String) {
    let out = Command::new(bin)
        .arg(arg.to_string())
        .output()
        .expect("c-bin");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).trim().to_string(),
    )
}

fn run_wasm(wasm: &[u8], arg: i32, dir: &Path) -> (bool, String) {
    let wp = dir.join("diff.wasm");
    fs::write(&wp, wasm).expect("wasm");
    let js = dir.join("diff.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  const n=Number(process.argv[3]);WebAssembly.instantiate(b,{}).then(r=>{\
                  console.log(r.instance.exports.run(n));});";
    fs::write(&js, script).expect("js");
    let out = Command::new("node")
        .arg(&js)
        .arg(&wp)
        .arg(arg.to_string())
        .output()
        .expect("node");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).trim().to_string(),
    )
}

fn check_program(src: &str, label: &str, dir: &Path, args: &[i32]) {
    let wasm = compiler::compile(src).expect("wasm");
    let ast = compiler::parser::parse(src).expect("parse");
    let prog = compiler::typecheck::check(ast).expect("check");
    let bin = build_c(&prog, dir);
    for a in args {
        let w = run_wasm(&wasm, *a, dir);
        let c = run_c(&bin, *a);
        assert_eq!(
            w.0, c.0,
            "{label} arg {a}: trap-parität C={} wasm={} (C: {})",
            c.0, w.0, c.1
        );
        if w.0 {
            assert_eq!(c.1, w.1, "{label} arg {a}: ausgaben C vs WASM");
        }
    }
}

#[test]
fn c_und_wasm_gleiche_ausgaben() {
    if !tool_ok("clang") || !tool_ok("node") {
        return;
    }
    let dir = std::env::temp_dir().join(format!(
        "wasmrustwasm_native_diff_{}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("tmp");
    let args: &[i32] = &[0, 3, 7, 42, -4];
    let programs: &[&str] = &[
        r#"
fn fib(n: i32) -> i32 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    while i <= n { s += i; i += 1; }
    fib(if n > 10 { 10 } else { n }) + s
}
"#,
        r#"
struct P { x: i32, y: i64 }
enum K { A, B(i32) }
fn make(n: i32) -> P { P { x: n, y: (n as i64) * 3 } }
fn pick(n: i32) -> K { let mut k: K = K::A; if n > 0 { k = K::B(n); } k }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = make(n);
    let mut v: Vec<i32> = Vec::new();
    v.push(p.x);
    v.push(p.y as i32);
    let k: K = pick(n);
    let m: i32 = match k { K::B(x) => x * 2, K::A => 7 };
    let s: String = String::from("ab");
    let sl: i32 = s.len() as i32;
    v[0] + v[1] + m + sl
}
"#,
        r#"
fn bump(x: &mut i32) { *x += 2; }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: i32 = n;
    bump(&mut a);
    bump(&mut a);
    let mut v: Vec<i32> = Vec::new();
    v.push(a);
    v.push(a * 2);
    v[0] + v[1]
}
"#,
        r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: f64 = n as f64 / 2.0;
    let y: i32 = x as i32;
    let mut z: i64 = n as i64;
    z = z * 3 - 1;
    y + z as i32
}
"#,
    ];
    for (idx, src) in programs.iter().enumerate() {
        check_program(src, &format!("programm{idx}"), &dir, args);
    }

    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/rust100");
    let files = [
        "asserts.rs",
        "enums.rs",
        "float_cast.rs",
        "loops.rs",
        "never_if.rs",
        "never_loop.rs",
        "never_match.rs",
        "options.rs",
        "rpn.rs",
        "sorting.rs",
        "state_machine.rs",
        "strings.rs",
        "toggle.rs",
        "tokenizer.rs",
        "tuple.rs",
        "unreachable_arm.rs",
        "vec_struct.rs",
        "while_let.rs",
        "enum_nested_payload_eq.rs",
        "enum_nested_payload_var_eq.rs",
        "matches_payload_lit.rs",
        "vec_named_eq_nested.rs",
        "vec_struct_in_struct_eq.rs",
        "cfg_attr_params_variants.rs",
        "iter_count_adapters.rs",
        "struct_box_fields.rs",
        "char_patterns.rs",
        "iter_rposition.rs",
        "macro_rules_literal_repetition.rs",
        "matches_nested_wildcard.rs",
        "iter_filter_minmax.rs",
        "option_filter.rs",
        "vec_push_veclit.rs",
        "index_len.rs",
        "vec_index2.rs",
        "vec_store2.rs",
        "iter_filter_position.rs",
        "vec_index_len.rs",
        "lines_filter_position.rs",
        "iter_filter_anyall.rs",
        "iter_filter_find.rs",
        "iter_filter_last_sum.rs",
        "write_append.rs",
        "set_remove_bool.rs",
        "int_mod_trap.rs",
        "question_option_var.rs",
        "refcell_writeback.rs",
        "vec_param_nested.rs",
        "result_local_methods.rs",
        "result_annotation_match.rs",
        "result_payloads.rs",
        "vec_struct_enum_eq.rs",
        "vec_vec_eq_nested.rs",
        "vec_named_get.rs",
        "vec_named_get_mut.rs",
        "vec_field_get_mut.rs",
        "vec_scalar_get_mut.rs",
        "vec_named_find.rs",
        "vec_scalar_find.rs",
        "float_literal_long_decimals.rs",
        "format_float_mid_range.rs",
    ];
    println!("c-differential: {} examples x args {:?}", files.len(), args);
    for name in files {
        let src = fs::read_to_string(examples.join(name)).expect("beispiel lesen");
        let ast = compiler::parser::parse(&src).expect("beispiel parse");
        let prog = compiler::typecheck::check(ast).expect("beispiel check");
        if backend_c::emit_c(&prog).is_err() {
            println!("skip {name}: c-backend");
            continue;
        }
        check_program(&src, name, &dir, args);
    }
}

#[test]
fn c_und_wasm_i64() {
    if !tool_ok("clang") || !tool_ok("node") {
        return;
    }
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/rust100");
    let src = fs::read_to_string(examples.join("i64_math.rs")).expect("i64_math");
    let wasm = compiler::compile(&src).expect("wasm");
    let ast = compiler::parser::parse(&src).expect("parse");
    let prog = compiler::typecheck::check(ast).expect("check");
    let mut c = backend_c::emit_c(&prog).expect("emit c");
    c.push_str("#include <stdint.h>\n#include <stdio.h>\n#include <stdlib.h>\n");
    c.push_str("extern int64_t run(int32_t);\n");
    c.push_str("int main(int argc, char **argv) {\n");
    c.push_str("    int32_t n = argc > 1 ? (int32_t)atoi(argv[1]) : 0;\n");
    c.push_str("    printf(\"%lld\\n\", (long long)run(n));\n    return 0;\n}\n");
    let dir = std::env::temp_dir().join(format!(
        "wasmrustwasm_native_diff_i64_{}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("tmp");
    let cs = dir.join("i64.c");
    let bin = dir.join("i64-bin");
    fs::write(&cs, c).expect("c");
    let out = Command::new("clang")
        .arg("-std=c11")
        .arg("-O1")
    .args(link_extra())
        .arg("-o")
        .arg(&bin)
        .arg(&cs)
        .output()
        .expect("clang");
    assert!(out.status.success(), "clang: {}", String::from_utf8_lossy(&out.stderr));
    let wp = dir.join("i64.wasm");
    fs::write(&wp, &wasm).expect("wasm");
    let js = dir.join("i64.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  const n=Number(process.argv[3]);WebAssembly.instantiate(b,{}).then(r=>{\
                  console.log(String(r.instance.exports.run(n)));});";
    fs::write(&js, script).expect("js");
    for arg in [0, 3, 7, 42, -4] {
        let c_out = Command::new(&bin).arg(arg.to_string()).output().expect("bin");
        let w_out = Command::new("node")
            .arg(&js)
            .arg(&wp)
            .arg(arg.to_string())
            .output()
            .expect("node");
        assert_eq!(
            String::from_utf8_lossy(&c_out.stdout).trim(),
            String::from_utf8_lossy(&w_out.stdout).trim(),
            "i64 arg {arg}"
        );
    }
}
