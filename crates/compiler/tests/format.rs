use std::fs;
use std::path::Path;
use std::process::Command;

fn run_wasm(wasm: &[u8], dir: &Path, tag: &str, arg: i32) -> String {
    let wp = dir.join(format!("{tag}.wasm"));
    fs::write(&wp, wasm).expect("wasm schreiben");
    let js = dir.join(format!("{tag}.cjs"));
    let script = "const fs=require('fs');\
                  const n=Number(process.argv[3]);\
                  WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{}) \
                    .then(r=>console.log(String(r.instance.exports.run(n))));";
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

fn assert_run(src: &str, dir: &Path, tag: &str, cases: &[(i32, i32)]) {
    let wasm = compiler::compile(src).expect("compile");
    for (arg, want) in cases {
        let got = run_wasm(&wasm, dir, tag, *arg);
        assert_eq!(got, want.to_string(), "run({arg}) falsch");
    }
}

const SPECS_SRC: &str = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let s0: String = format!("{}", n);
    if s0 == "0" {
        r = r + 1;
    }
    if s0 == "42" {
        r = r + 2;
    }
    if s0 == "-42" {
        r = r + 4;
    }
    let s1: String = format!("{:5}", n);
    if s1 == "    0" {
        r = r + 8;
    }
    if s1 == "   42" {
        r = r + 16;
    }
    if s1 == "  -42" {
        r = r + 32;
    }
    let s2: String = format!("{:05}", n);
    if s2 == "00000" {
        r = r + 64;
    }
    if s2 == "00042" {
        r = r + 128;
    }
    if s2 == "-0042" {
        r = r + 256;
    }
    let s3: String = format!("{:x}", n);
    if s3 == "0" {
        r = r + 512;
    }
    if s3 == "2a" {
        r = r + 1024;
    }
    if s3 == "ffffffd6" {
        r = r + 2048;
    }
    let s4: String = format!("{:X}", n);
    if s4 == "0" {
        r = r + 4096;
    }
    if s4 == "2A" {
        r = r + 8192;
    }
    if s4 == "FFFFFFD6" {
        r = r + 16384;
    }
    let s5: String = format!("{:b}", n);
    if s5 == "0" {
        r = r + 32768;
    }
    if s5 == "101010" {
        r = r + 65536;
    }
    if s5 == "11111111111111111111111111010110" {
        r = r + 131072;
    }
    let s6: String = format!("{:08x}", n);
    if s6 == "00000000" {
        r = r + 262144;
    }
    if s6 == "0000002a" {
        r = r + 524288;
    }
    if s6 == "ffffffd6" {
        r = r + 1048576;
    }
    r
}
"#;

#[test]
fn format_int_specs() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fmt_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    assert_run(SPECS_SRC, &dir, "fmt", &[(0, 299593), (42, 599186), (-42, 1198372)]);
}

#[test]
fn format_int_min_randfaelle() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fmtmin_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let s0: String = format!("{}", n);
    if s0 == "-2147483648" {
        r = r + 1;
    }
    let s1: String = format!("{:x}", n);
    if s1 == "80000000" {
        r = r + 2;
    }
    let s2: String = format!("{:b}", n);
    if s2 == "10000000000000000000000000000000" {
        r = r + 4;
    }
    r
}
"#;
    assert_run(src, &dir, "fmtmin", &[(-2147483648, 7)]);
}

#[test]
fn format_named_mit_spec() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fmtname_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: i32 = n + 7;
    let s: String = format!("{v:05}");
    let mut r: i32 = 0;
    if s == "00012" {
        r = r + 1;
    }
    if s == "00000" {
        r = r + 2;
    }
    r
}
"#;
    assert_run(src, &dir, "fmtname", &[(5, 1), (-7, 2)]);
}

#[test]
fn format_precision_lehnt_ab() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let s: String = format!(\"{:.2}\", n); s.len() as i32 }",
    )
    .err()
    .expect("precision auf i32 muss abgelehnt werden");
    assert!(err.msg.contains("unterstützt"), "msg: {}", err.msg);
}

#[test]
fn format_spec_nur_fuer_i32() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let s: String = format!(\"{:x}\", \"abc\"); s.len() as i32 }",
    )
    .err()
    .expect("spec auf String muss abgelehnt werden");
    assert!(
        err.msg.contains("nur für i32-argumente"),
        "msg: {}",
        err.msg
    );
}


#[test]
fn format_float_praezision() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fmtf_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let a: f64 = 1.5;
    if format!("{:.2}", a) == "1.50" {
        r = r + 1;
    }
    let b: f64 = 2.675;
    if format!("{:.2}", b) == "2.67" {
        r = r + 2;
    }
    let c: f64 = -3.14159;
    if format!("{:.2}", c) == "-3.14" {
        r = r + 4;
    }
    let d: f64 = 0.005;
    if format!("{:.2}", d) == "0.01" {
        r = r + 8;
    }
    let e: f32 = 1.25;
    if format!("{:.2}", e) == "1.25" {
        r = r + 16;
    }
    let f: f64 = 9.999;
    if format!("{:.2}", f) == "10.00" {
        r = r + 32;
    }
    let g: f64 = 2.5;
    if format!("{:.0}", g) == "2" {
        r = r + 64;
    }
    let h: f64 = 3.5;
    if format!("{:.0}", h) == "4" {
        r = r + 128;
    }
    let i: f64 = 1234.5678;
    if format!("{:.2}", i) == "1234.57" {
        r = r + 256;
    }
    let j: f64 = 1000000000.0;
    if format!("{:.2}", j) == "1000000000.00" {
        r = r + 512;
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "fmtf", &[(0, 1023)]);
}

#[test]
fn format_float_varianten() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fmtf2_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let a: f64 = 0.5;
    if format!("{:.2}", a) == "0.50" {
        r = r + 1;
    }
    let b: f64 = 1.2345;
    if format!("{:.3}", b) == "1.234" {
        r = r + 2;
    }
    let c: f64 = -0.004;
    if format!("{:.2}", c) == "-0.00" {
        r = r + 4;
    }
    let d: f64 = 1000000000.0;
    if format!("{:.2}", d) == "1000000000.00" {
        r = r + 8;
    }
    let e: f64 = -3.5;
    if format!("{:.0}", e) == "-4" {
        r = r + 16;
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "fmtf2", &[(0, 31)]);
}

#[test]
fn format_float_zero_flag_lehnt_ab() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let x: f64 = 1.5; let s: String = format!(\"{:08x}\", x); s.len() as i32 + n }",
    )
    .err()
    .expect("float mit hex-spec muss abgelehnt werden");
    assert!(
        err.msg.contains("nur für i32-argumente"),
        "msg: {}",
        err.msg
    );
}

#[test]
fn format_float_spec_nur_fuer_floats() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let s: String = format!(\"{:.2}\", n); s.len() as i32 }",
    )
    .err()
    .expect("Float-Spec auf i32 muss abgelehnt werden");
    assert!(
        err.msg.contains("nur für f32/f64"),
        "msg: {}",
        err.msg
    );
}

#[test]
fn float_literal_praezision() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_flit_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: f64 = 1.2345;
    let y: f64 = 12345.0 / 10000.0;
    let z: f64 = 1.0 + 0.2345;
    let mut r: i32 = 0;
    if x == y {
        r = r + 1;
    }
    if x == z {
        r = r + 2;
    }
    if y == z {
        r = r + 4;
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "flit", &[(0, 7)]);
}


#[test]
fn debug_format_derive_struct_enum() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbg_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[derive(Debug)]
struct P {
    x: i32,
    name: String,
    b: bool,
}

#[derive(Debug)]
enum E {
    A,
    B(i32, String),
    C { f: i32, s: String },
}

#[derive(Debug)]
struct Q {
    e: E,
    n: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: n, name: "hi \"x\"\n".to_string(), b: true };
    let s: String = format!("{:?}", p);
    let mut r: i32 = 0;
    if s == "P { x: 5, name: \"hi \\\"x\\\"\\n\", b: true }" {
        r = r + 1;
    }
    let e: E = E::B(n, "z".to_string());
    let t: String = format!("{:?}", e);
    if t == "B(5, \"z\")" {
        r = r + 2;
    }
    let e2: E = E::C { f: 7, s: "w".to_string() };
    let u: String = format!("{:?}", e2);
    if u == "C { f: 7, s: \"w\" }" {
        r = r + 4;
    }
    let e3: E = E::A;
    let v: String = format!("{:?}", e3);
    if v == "A" {
        r = r + 8;
    }
    let q: Q = Q { e, n: 9 };
    let w: String = format!("{:?}", q);
    if w == "Q { e: B(5, \"z\"), n: 9 }" {
        r = r + 16;
    }
    let d: String = format!("{:?}", 42);
    let d2: String = format!("{:?}", false);
    let d3: String = format!("{:?}", "q\"z");
    if d == "42" {
        r = r + 32;
    }
    if d2 == "false" {
        r = r + 64;
    }
    if d3 == "\"q\\\"z\"" {
        r = r + 128;
    }
    r + n * 0 + s.len() as i32 * 0
}
"#;
    assert_run(src, &dir, "dbg", &[(5, 255), (0, 236)]);
}

#[test]
fn debug_ohne_derive_lehnt_ab() {
    let err = compiler::compile(
        "struct P { x: i32 }\nfn f(n: i32) -> i32 { let p: P = P { x: n }; let s: String = format!(\"{:?}\", p); s.len() as i32 }",
    )
    .err()
    .expect("ohne derive(Debug) muss abgelehnt werden");
    assert!(
        err.msg.contains("keine Debug-Implementierung"),
        "msg: {}",
        err.msg
    );
}

#[test]
fn debug_string_escaping() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbgstr_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: String = format!("{:?}", "ab");
    let b: String = format!("{:?}", "a\"b");
    let c: String = format!("{:?}", "a\\b");
    let d: String = format!("{:?}", "a\nb\tc");
    let mut r: i32 = 0;
    if a == "\"ab\"" {
        r = r + 1;
    }
    if b == "\"a\\\"b\"" {
        r = r + 2;
    }
    if c == "\"a\\\\b\"" {
        r = r + 4;
    }
    if d == "\"a\\nb\\tc\"" {
        r = r + 8;
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "dbgstr", &[(0, 15)]);
}


#[test]
fn debug_float_und_i64() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbgf_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[derive(Debug)]
struct S {
    a: f64,
    n: i64,
    b: f32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:?}", 1.0) == "1.0" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 0.1) == "0.1" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 1.5) == "1.5" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", -2.25) == "-2.25" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 100.0) == "100.0" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 2.675) == "2.675" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 1.0 / 3.0) == "0.3333333333333333" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 123456789.1234567) == "123456789.1234567" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 0.0001) == "0.0001" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", -0.0) == "-0.0" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 1.1f32) == "1.1" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 1.0f32 / 3.0f32) == "0.33333334" { r = r + bit; } bit = bit * 2;
    let x: i64 = 0i64 - 9223372036854775807i64 - 1i64;
    if format!("{:?}", x) == "-9223372036854775808" { r = r + bit; } bit = bit * 2;
    let s: S = S { a: 2.5, n: 7i64, b: 0.5f32 };
    if format!("{:?}", s) == "S { a: 2.5, n: 7, b: 0.5 }" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "dbgf", &[(0, 16383), (5, 16383)]);
}

#[test]
fn debug_float_grenze_trappt() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbgft_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = format!("{:?}", 1e23);
    s.len() as i32 + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compile");
    let wp = dir.join("dbgft.wasm");
    fs::write(&wp, &wasm).expect("wasm schreiben");
    let js = dir.join("dbgft.cjs");
    let script = "const fs=require('fs');\
                  WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{}) \
                    .then(r=>console.log(String(r.instance.exports.run(0))));";
    fs::write(&js, script).expect("js schreiben");
    let out = Command::new("node")
        .arg(&js)
        .arg(&wp)
        .output()
        .expect("node");
    assert!(
        !out.status.success(),
        "1e22-Debug muss trappen (oberhalb der exakten Magnituden-Grenze)"
    );
}


#[test]
fn display_float_und_felder() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dispf_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
struct S {
    a: f64,
    b: f32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{}", 0.0) == "0" { r = r + bit; } bit = bit * 2;
    if format!("{}", -0.0) == "-0" { r = r + bit; } bit = bit * 2;
    if format!("{}", 1.0) == "1" { r = r + bit; } bit = bit * 2;
    if format!("{}", 2.5) == "2.5" { r = r + bit; } bit = bit * 2;
    if format!("{}", 0.1) == "0.1" { r = r + bit; } bit = bit * 2;
    if format!("{}", -2.25) == "-2.25" { r = r + bit; } bit = bit * 2;
    if format!("{}", 1000000000000000.0) == "1000000000000000" { r = r + bit; } bit = bit * 2;
    if format!("{}", 0.0001) == "0.0001" { r = r + bit; } bit = bit * 2;
    if format!("{}", 1.0 / 3.0) == "0.3333333333333333" { r = r + bit; } bit = bit * 2;
    if format!("{}", 123456789.1234567) == "123456789.1234567" { r = r + bit; } bit = bit * 2;
    if format!("{}", 1.1f32) == "1.1" { r = r + bit; } bit = bit * 2;
    if format!("{}", 1.0f32 / 3.0f32) == "0.33333334" { r = r + bit; } bit = bit * 2;
    if format!("{}", 0.5f32) == "0.5" { r = r + bit; } bit = bit * 2;
    let s: S = S { a: 2.5, b: 0.5f32 };
    if format!("{}", s.a) == "2.5" { r = r + bit; } bit = bit * 2;
    if format!("x={} y={}", 1.5, 2) == "x=1.5 y=2" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "dispf", &[(0, 32767), (5, 32767)]);
}

#[test]
fn display_float_grenze_trappt() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dispft_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = format!("{}", 1e23);
    s.len() as i32 + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compile");
    let wp = dir.join("dispft.wasm");
    fs::write(&wp, &wasm).expect("wasm schreiben");
    let js = dir.join("dispft.cjs");
    let script = "const fs=require('fs');\
                  WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{}) \
                    .then(r=>console.log(String(r.instance.exports.run(0))));";
    fs::write(&js, script).expect("js schreiben");
    let out = Command::new("node")
        .arg(&js)
        .arg(&wp)
        .output()
        .expect("node");
    assert!(
        !out.status.success(),
        "1e22-Display muss trappen (oberhalb der exakten Magnituden-Grenze)"
    );
}


#[test]
fn debug_pretty_derive_struct_enum() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_pretty_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[derive(Debug)]
struct P {
    x: i32,
    name: String,
    b: bool,
}

#[derive(Debug)]
enum E {
    A,
    B(i32, String),
    C { f: i32, s: String },
}

#[derive(Debug)]
enum Outer {
    U,
    V(E),
}

#[derive(Debug)]
struct Q {
    e: E,
    n: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let p: P = P { x: n, name: "hi".to_string(), b: true };
    let sp: String = format!("{:#?}", p);
    if sp == "P {\n    x: 5,\n    name: \"hi\",\n    b: true,\n}" { r = r + bit; } bit = bit * 2;
    let e: E = E::B(n, "z".to_string());
    let se: String = format!("{:#?}", e);
    if se == "B(\n    5,\n    \"z\",\n)" { r = r + bit; } bit = bit * 2;
    let e2: E = E::C { f: 7, s: "w".to_string() };
    let se2: String = format!("{:#?}", e2);
    if se2 == "C {\n    f: 7,\n    s: \"w\",\n}" { r = r + bit; } bit = bit * 2;
    let e3: E = E::A;
    let se3: String = format!("{:#?}", e3);
    if se3 == "A" { r = r + bit; } bit = bit * 2;
    let q: Q = Q { e: E::C { f: 7, s: "w".to_string() }, n: 9 };
    let sq: String = format!("{:#?}", q);
    if sq == "Q {\n    e: C {\n        f: 7,\n        s: \"w\",\n    },\n    n: 9,\n}" { r = r + bit; } bit = bit * 2;
    let o: Outer = Outer::V(E::B(1, "q".to_string()));
    let so: String = format!("{:#?}", o);
    if so == "V(\n    B(\n        1,\n        \"q\",\n    ),\n)" { r = r + bit; } bit = bit * 2;
    let si: String = format!("{:#?}", 5);
    if si == "5" { r = r + bit; } bit = bit * 2;
    let ss: String = format!("{:#?}", "a\"b");
    if ss == "\"a\\\"b\"" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "pretty", &[(5, 255), (0, 252)]);
}

#[test]
fn debug_pretty_ohne_derive_lehnt_ab() {
    let err = compiler::compile(
        "struct P { x: i32 }\nfn f(n: i32) -> i32 { let p: P = P { x: n }; let s: String = format!(\"{:#?}\", p); s.len() as i32 }",
    )
    .err()
    .expect("ohne derive(Debug) muss {:#?} abgelehnt werden");
    assert!(
        err.msg.contains("keine Debug-Implementierung"),
        "msg: {}",
        err.msg
    );
}


#[test]
fn impl_debug_und_display_am_selben_typ() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_impldbg_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::fmt;

struct P {
    x: i32,
}

impl fmt::Debug for P {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let t: String = format!("P({})", self.x);
        f.write_str(&t)
    }
}

impl fmt::Display for P {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let t: String = format!("P={}", self.x);
        f.write_str(&t)
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: n };
    let a: String = format!("{:?}", p);
    let b: String = format!("{:#?}", p);
    let c: String = format!("{}", p);
    let mut r: i32 = 0;
    if a == "P(5)" { r = r + 1; }
    if b == "P(5)" { r = r + 2; }
    if c == "P=5" { r = r + 4; }
    r + n * 0
}
"#;
    assert_run(src, &dir, "impldbg", &[(5, 7), (0, 0)]);
}

#[test]
fn impl_debug_fehlt_trotz_display() {
    let err = compiler::compile(
        "use std::fmt;\nstruct P { x: i32 }\nimpl fmt::Display for P { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(\"p\") } }\nfn f(n: i32) -> i32 { let p: P = P { x: n }; let s: String = format!(\"{:?}\", p); s.len() as i32 }",
    )
    .err()
    .expect("ohne fmt::Debug muss {:?} abgelehnt werden");
    assert!(
        err.msg.contains("keine Debug-Implementierung"),
        "msg: {}",
        err.msg
    );
}


#[test]
fn debug_container_vec_option() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbgcont_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[derive(Debug)]
struct P {
    x: i32,
    name: String,
}

#[derive(Debug)]
struct S {
    v: Vec<i32>,
    o: Option<String>,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(2);
    if format!("{:?}", v) == "[5, 2]" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", v) == "[\n    5,\n    2,\n]" { r = r + bit; } bit = bit * 2;
    let e: Vec<i32> = Vec::new();
    if format!("{:?}", e) == "[]" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", e) == "[]" { r = r + bit; } bit = bit * 2;
    let mut vs: Vec<String> = Vec::new();
    vs.push("a".to_string());
    vs.push("b".to_string());
    if format!("{:?}", vs) == "[\"a\", \"b\"]" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", vs) == "[\n    \"a\",\n    \"b\",\n]" { r = r + bit; } bit = bit * 2;
    let mut vf: Vec<f64> = Vec::new();
    vf.push(1.5);
    vf.push(-2.0);
    if format!("{:?}", vf) == "[1.5, -2.0]" { r = r + bit; } bit = bit * 2;
    let o: Option<i32> = Some(n);
    if format!("{:?}", o) == "Some(5)" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", o) == "Some(\n    5,\n)" { r = r + bit; } bit = bit * 2;
    let on: Option<i32> = None;
    if format!("{:?}", on) == "None" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", on) == "None" { r = r + bit; } bit = bit * 2;
    let os: Option<String> = Some("hi".to_string());
    if format!("{:?}", os) == "Some(\"hi\")" { r = r + bit; } bit = bit * 2;
    let s: S = S { v, o: Some("x".to_string()) };
    if format!("{:?}", s) == "S { v: [5, 2], o: Some(\"x\") }" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", s) == "S {\n    v: [\n        5,\n        2,\n    ],\n    o: Some(\n        \"x\",\n    ),\n}" { r = r + bit; } bit = bit * 2;
    let mut ve: Vec<P> = Vec::new();
    ve.push(P { x: 1, name: "a".to_string() });
    if format!("{:?}", ve) == "[P { x: 1, name: \"a\" }]" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", ve) == "[\n    P {\n        x: 1,\n        name: \"a\",\n    },\n]" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "dbgcont", &[(5, 65535), (0, 52860)]);
}

#[test]
fn debug_container_weitere_elemtypen() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbgcont2_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let of: Option<f64> = Some(1.5);
    if format!("{:?}", of) == "Some(1.5)" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", of) == "Some(\n    1.5,\n)" { r = r + bit; } bit = bit * 2;
    let ob: Option<bool> = Some(true);
    if format!("{:?}", ob) == "Some(true)" { r = r + bit; } bit = bit * 2;
    let mut vb: Vec<bool> = Vec::new();
    vb.push(true);
    vb.push(false);
    if format!("{:?}", vb) == "[true, false]" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", vb) == "[\n    true,\n    false,\n]" { r = r + bit; } bit = bit * 2;
    let mut vu: Vec<u8> = Vec::new();
    vu.push(1);
    vu.push(200);
    if format!("{:?}", vu) == "[1, 200]" { r = r + bit; } bit = bit * 2;
    let oi: Option<i64> = Some(1234567890123i64);
    if format!("{:?}", oi) == "Some(1234567890123)" { r = r + bit; } bit = bit * 2;
    let mut v64: Vec<i64> = Vec::new();
    v64.push(-5i64);
    if format!("{:#?}", v64) == "[\n    -5,\n]" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "dbgcont2", &[(0, 255)]);
}

#[test]
fn debug_option_named_positiv() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbgnamedopt_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[derive(Debug)]
struct P { x: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let o: Option<P> = Some(P { x: 3 });
    let mut r: i32 = 0;
    if format!("{:?}", o) == "Some(P { x: 3 })" { r += 1; }
    if format!("{:#?}", o) == "Some(\n    P {\n        x: 3,\n    },\n)" { r += 2; }
    r + n * 0
}
"#;
    assert_run(src, &dir, "dbgnamedopt", &[(0, 3)]);
}


#[test]
fn impl_debug_alternate_flag() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_altdbg_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"use std::fmt;

struct P {
    x: i32,
}

impl fmt::Debug for P {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut t: String = String::new();
        if f.alternate() {
            t = format!("P {{\n    x: {}\n}}", self.x);
        } else {
            t = format!("P({})", self.x);
        }
        f.write_str(&t)
    }
}

struct Q {
    x: i32,
}

impl fmt::Debug for Q {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let p: P = P { x: self.x };
        let inner: String = format!("{:?}", p);
        let t: String = format!("Q({})", inner);
        f.write_str(&t)
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: n };
    let q: Q = Q { x: n };
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:?}", p) == "P(5)" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", p) == "P {\n    x: 5\n}" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", q) == "Q(P(5))" { r = r + bit; } bit = bit * 2;
    if format!("{:#?}", q) == "Q(P(5))" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "altdbg", &[(5, 15), (0, 0)]);
}


#[test]
fn impl_display_alternate_flag() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_altdisp_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"use std::fmt;

struct P {
    x: i32,
}

impl fmt::Display for P {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut t: String = String::new();
        if f.alternate() {
            t = format!("P\n  x={}", self.x);
        } else {
            t = format!("P({})", self.x);
        }
        f.write_str(&t)
    }
}

struct Q {
    x: i32,
}

impl fmt::Display for Q {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let p: P = P { x: self.x };
        let inner: String = format!("{}", p);
        let t: String = format!("Q[{}]", inner);
        f.write_str(&t)
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: n };
    let q: Q = Q { x: n };
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{}", p) == "P(5)" { r = r + bit; } bit = bit * 2;
    if format!("{:#}", p) == "P\n  x=5" { r = r + bit; } bit = bit * 2;
    if format!("{}", q) == "Q[P(5)]" { r = r + bit; } bit = bit * 2;
    if format!("{:#}", q) == "Q[P(5)]" { r = r + bit; } bit = bit * 2;
    if format!("{:#}", 7) == "7" { r = r + bit; } bit = bit * 2;
    if format!("{:#}", "ab") == "ab" { r = r + bit; } bit = bit * 2;
    if format!("{:#}", 1.5) == "1.5" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "altdisp", &[(5, 127), (0, 112)]);
}


#[test]
fn format_i64_hex_bin() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_i64hex_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:x}", 255i64) == "ff" { r = r + bit; } bit = bit * 2;
    if format!("{:x}", 0i64 - 1i64) == "ffffffffffffffff" { r = r + bit; } bit = bit * 2;
    if format!("{:X}", 0i64 - 1i64) == "FFFFFFFFFFFFFFFF" { r = r + bit; } bit = bit * 2;
    if format!("{:x}", 0i64) == "0" { r = r + bit; } bit = bit * 2;
    if format!("{:b}", 0i64 - 2i64) == "1111111111111111111111111111111111111111111111111111111111111110" { r = r + bit; } bit = bit * 2;
    if format!("{:b}", 5i64) == "101" { r = r + bit; } bit = bit * 2;
    if format!("{:x}", 255) == "ff" { r = r + bit; } bit = bit * 2;
    if format!("{:b}", 0 - 1) == "11111111111111111111111111111111" { r = r + bit; } bit = bit * 2;
    let v: i64 = 0i64 - 9223372036854775807i64 - 1i64;
    if format!("{:x}", v) == "8000000000000000" { r = r + bit; } bit = bit * 2;
    if format!("{}", v) == "-9223372036854775808" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "i64hex", &[(5, 1023), (0, 1023)]);
}

#[test]
fn format_i64_padding() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_format_i64_padding_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:5}", 42i64) == "   42" { r = r + bit; } bit = bit * 2;
    if format!("{:05}", 42i64) == "00042" { r = r + bit; } bit = bit * 2;
    if format!("{:5}", 0i64 - 42i64) == "  -42" { r = r + bit; } bit = bit * 2;
    if format!("{:05}", 0i64 - 42i64) == "-0042" { r = r + bit; } bit = bit * 2;
    if format!("{:08x}", 255i64) == "000000ff" { r = r + bit; } bit = bit * 2;
    if format!("{:08X}", 255i64) == "000000FF" { r = r + bit; } bit = bit * 2;
    if format!("{:6x}", 0i64 - 1i64) == "ffffffffffffffff" { r = r + bit; } bit = bit * 2;
    if format!("{:20}", 3i64) == "                   3" { r = r + bit; } bit = bit * 2;
    if format!("{:5}", 7i64) == "    7" { r = r + bit; } bit = bit * 2;
    if format!("{:8}", 5) == "       5" { r = r + bit; } bit = bit * 2;
    if format!("{:08b}", 5i64) == "00000101" { r = r + bit; } bit = bit * 2;
    let mn: i64 = 0i64 - 9223372036854775807i64 - 1i64;
    if format!("{:25}", mn) == "  -9223372036854775808" { r = r + bit; } bit = bit * 2;
    if format!("{:5}", mn) == "-9223372036854775808" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "format_i64_padding", &[(5, 6143), (0, 6143)]);
}

#[test]
fn format_string_width() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_format_string_width_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("ab");
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:5}", "ab") == "ab   " { r = r + bit; } bit = bit * 2;
    if format!("{:<5}", "ab") == "ab   " { r = r + bit; } bit = bit * 2;
    if format!("{:>5}", "ab") == "   ab" { r = r + bit; } bit = bit * 2;
    if format!("{:05}", "ab") == "ab   " { r = r + bit; } bit = bit * 2;
    if format!("{:5}", "abcdefg") == "abcdefg" { r = r + bit; } bit = bit * 2;
    if format!("{:2}", "ab") == "ab" { r = r + bit; } bit = bit * 2;
    if format!("{:6}", s) == "ab    " { r = r + bit; } bit = bit * 2;
    if format!("{:>6}", s) == "    ab" { r = r + bit; } bit = bit * 2;
    if format!("[{}]", format!("{:4}", "xy")) == "[xy  ]" { r = r + bit; } bit = bit * 2;
    let f: String = format!("a{:3}b", "Z");
    if f == "aZ  b" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "format_string_width", &[(5, 1023), (0, 1023)]);
}

#[test]
fn format_fill_align() {
    let dir = std::env::temp_dir().join(format!(
        "wasmrustwasm_format_fill_align_{}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:^5}", "ab") == " ab  " { r = r + bit; } bit = bit * 2;
    if format!("{:^5}", -42) == " -42 " { r = r + bit; } bit = bit * 2;
    if format!("{:*<5}", "ab") == "ab***" { r = r + bit; } bit = bit * 2;
    if format!("{:*>5}", -42) == "**-42" { r = r + bit; } bit = bit * 2;
    if format!("{:0>5}", -42) == "00-42" { r = r + bit; } bit = bit * 2;
    if format!("{:*^7}", "ab") == "**ab***" { r = r + bit; } bit = bit * 2;
    if format!("{:>6x}", 255) == "    ff" { r = r + bit; } bit = bit * 2;
    if format!("{:^6x}", 255) == "  ff  " { r = r + bit; } bit = bit * 2;
    if format!("{:^6}", 42) == "  42  " { r = r + bit; } bit = bit * 2;
    if format!("{:*^7}", 42i64) == "**42***" { r = r + bit; } bit = bit * 2;
    if format!("{:0<4}", 7) == "7000" { r = r + bit; } bit = bit * 2;
    if format!("{:>5}", "") == "     " { r = r + bit; } bit = bit * 2;
    if format!("{:*^6}", "ab") == "**ab**" { r = r + bit; } bit = bit * 2;
    if format!("{:^7}", -42) == "  -42  " { r = r + bit; } bit = bit * 2;
    if format!("{:*>9}", -255) == "*****-255" { r = r + bit; } bit = bit * 2;
    if format!("{:^9x}", 255) == "   ff    " { r = r + bit; } bit = bit * 2;
    if format!("{:*>6b}", 5) == "***101" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "format_fill_align", &[(5, 131071), (0, 131071)]);
}

#[test]
fn format_exp_notation() {
    let dir = std::env::temp_dir().join(format!(
        "wasmrustwasm_format_exp_{}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: f64 = 1234.5;
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:.2e}", a) == "1.23e3" { r = r + bit; } bit = bit * 2;
    if format!("{:e}", a) == "1.2345e3" { r = r + bit; } bit = bit * 2;
    if format!("{:.0e}", 2.5) == "2e0" { r = r + bit; } bit = bit * 2;
    if format!("{:.0e}", 3.5) == "4e0" { r = r + bit; } bit = bit * 2;
    if format!("{:.2E}", -0.001) == "-1.00E-3" { r = r + bit; } bit = bit * 2;
    if format!("{:E}", 1.0) == "1E0" { r = r + bit; } bit = bit * 2;
    if format!("{:.2e}", 9.999) == "1.00e1" { r = r + bit; } bit = bit * 2;
    if format!("{:e}", 120.0) == "1.2e2" { r = r + bit; } bit = bit * 2;
    if format!("{:.3e}", 0.0) == "0.000e0" { r = r + bit; } bit = bit * 2;
    if format!("{:e}", 0.0) == "0e0" { r = r + bit; } bit = bit * 2;
    if format!("{:e}", -0.0001) == "-1e-4" { r = r + bit; } bit = bit * 2;
    if format!("{:.2e}", 1.25f32) == "1.25e0" { r = r + bit; } bit = bit * 2;
    if format!("{:e}", 0.001) == "1e-3" { r = r + bit; } bit = bit * 2;
    if format!("{:.2e}", 1.005) == "1.00e0" { r = r + bit; } bit = bit * 2;
    if format!("{:.1e}", -3.14159) == "-3.1e0" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "format_exp_notation", &[(0, 32767), (5, 32767)]);
}

#[test]
fn format_float_pad() {
    let dir = std::env::temp_dir().join(format!(
        "wasmrustwasm_format_float_pad_{}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:>8}", -3.5) == "    -3.5" { r = r + bit; } bit = bit * 2;
    if format!("{:*<8}", 3.5) == "3.5*****" { r = r + bit; } bit = bit * 2;
    if format!("{:8}", 3.5) == "     3.5" { r = r + bit; } bit = bit * 2;
    if format!("{:^9}", 3.5) == "   3.5   " { r = r + bit; } bit = bit * 2;
    if format!("{:8.2}", 3.14159) == "    3.14" { r = r + bit; } bit = bit * 2;
    if format!("{:>10.2e}", 1234.5) == "    1.23e3" { r = r + bit; } bit = bit * 2;
    if format!("{:*<10.2E}", -0.001) == "-1.00E-3**" { r = r + bit; } bit = bit * 2;
    if format!("{:^12.1e}", 42.0) == "   4.2e1    " { r = r + bit; } bit = bit * 2;
    if format!("{:0>8.2}", 3.5) == "00003.50" { r = r + bit; } bit = bit * 2;
    if format!("{:*^9}", 1.25) == "**1.25***" { r = r + bit; } bit = bit * 2;
    if format!("{:>8.2}", 1.25f32) == "    1.25" { r = r + bit; } bit = bit * 2;
    if format!("{:*>9.1e}", -3.14159) == "***-3.1e0" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "format_float_pad", &[(0, 4095), (5, 4095)]);
}

#[test]
fn format_float_pad_randfaelle() {
    let dir = std::env::temp_dir().join(format!(
        "wasmrustwasm_format_float_pad2_{}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:2}", 123.5) == "123.5" { r = r + bit; } bit = bit * 2;
    if format!("{:^8}", 1.0) == "   1    " { r = r + bit; } bit = bit * 2;
    if format!("{:<7.1}", 2.25) == "2.2    " { r = r + bit; } bit = bit * 2;
    if format!("{:>6.0}", 9.9) == "    10" { r = r + bit; } bit = bit * 2;
    if format!("{:>9}", 0.0) == "        0" { r = r + bit; } bit = bit * 2;
    if format!("{:^10.3E}", 12345.678) == " 1.235E4  " { r = r + bit; } bit = bit * 2;
    if format!("{:*<12}", -0.0001) == "-0.0001*****" { r = r + bit; } bit = bit * 2;
    if format!("{:>7e}", 12.0) == "  1.2e1" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "format_float_pad2", &[(0, 255), (5, 255)]);
}

#[test]
fn format_lange_named_specs() {
    let dir = std::env::temp_dir().join(format!(
        "wasmrustwasm_format_lange_named_specs_{}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let messwert_lang: f64 = 3.14159;
    let zahl_gross: i32 = 42;
    if format!("{messwert_lang:.2}") == "3.14" { r = r + bit; } bit = bit * 2;
    if format!("{messwert_lang:>8.2}") == "    3.14" { r = r + bit; } bit = bit * 2;
    if format!("{zahl_gross:07}") == "0000042" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "format_lange_named_specs", &[(0, 7), (5, 7)]);
}

