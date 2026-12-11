use std::fs;

fn link_extra() -> &'static [&'static str] {
    if cfg!(target_os = "linux") {
        &["-lm"]
    } else {
        &[]
    }
}

#[test]
#[ignore]
fn native_c_fib() {
    let src = r#"
fn fib(n: i32) -> i32 {
    if n < 2 {
        n
    } else {
        fib(n - 1) + fib(n - 2)
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    fib(n) + 1
}
"#;
    let prog = compiler::parser::parse(src).expect("parse");
    let checked = compiler::typecheck::check(prog).expect("check");
    let mut c = backend_c::emit_c(&checked).expect("emit c");
    c.push_str("int main(void) { printf(\"%d\\n\", run(10)); return 0; }\n");
    let dir = std::env::temp_dir().join("wasmrustwasm_c");
    fs::create_dir_all(&dir).expect("tmp");
    let cs = dir.join("fib.c");
    let bin = dir.join("fib");
    fs::write(&cs, c).expect("c schreiben");
    let out = std::process::Command::new("clang")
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
    let run = std::process::Command::new(&bin).output().expect("bin");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "56",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
#[ignore]
fn native_c_cross_call_string() {
    let src = r#"
struct B { s: String }

impl B {
    fn add(&mut self, x: &str) {
        self.s.push_str(x);
    }
}

fn eqmagic(s: &str) -> i32 {
    if s == "ababababab" { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let magic: String = String::from("MAGIC");
    let mut b: B = B { s: String::new() };
    let mut i: i32 = 0;
    while i < n {
        b.add("ab");
        i += 1;
    }
    let mut r: i32 = 0;
    if b.s.len() as i32 == n * 2 { r = r + 1; }
    if n == 5 {
        if eqmagic(&b.s) == 1 { r = r + 2; }
    }
    if magic == "MAGIC" { r = r + 4; }
    r
}
"#;
    let prog = compiler::parser::parse(src).expect("parse");
    let checked = compiler::typecheck::check(prog).expect("check");
    let mut c = backend_c::emit_c(&checked).expect("emit c");
    c.push_str("int main(void) { printf(\"%d %d\\n\", run(5), run(1000)); return 0; }\n");
    let dir = std::env::temp_dir().join("wasmrustwasm_c");
    fs::create_dir_all(&dir).expect("tmp");
    let cs = dir.join("crossstr.c");
    let bin = dir.join("crossstr");
    fs::write(&cs, c).expect("c schreiben");
    let out = std::process::Command::new("clang")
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
    let run = std::process::Command::new(&bin).output().expect("bin");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "7 5",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
#[ignore]
fn native_c_schleifen_floats_bool() {
    let src = r#"
fn summe(n: i32) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    while i <= n {
        s += i;
        i += 1;
    }
    s
}

fn bis(n: i32) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    loop {
        if i >= n {
            break;
        }
        i += 1;
        if i % 2 == 0 {
            continue;
        }
        s += i;
    }
    s
}

fn beides(a: bool, b: bool) -> bool {
    a && !b
}

fn halb(x: f64) -> f64 {
    x / 2.0
}

fn ganz(x: f64) -> i32 {
    x as i32
}

fn gross(x: i64) -> i64 {
    if x > 0 {
        x * 2
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn summe5() -> i32 { summe(5) }

#[no_mangle]
pub extern "C" fn bis6() -> i32 { bis(6) }

#[no_mangle]
pub extern "C" fn boolcheck() -> i32 {
    if beides(true, false) {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn halb9() -> f64 { halb(9.0) }

#[no_mangle]
pub extern "C" fn ganz39() -> i32 { ganz(3.9) }

#[no_mangle]
pub extern "C" fn gross21() -> i64 { gross(21) }
"#;
    let prog = compiler::parser::parse(src).expect("parse");
    let checked = compiler::typecheck::check(prog).expect("check");
    let mut c = backend_c::emit_c(&checked).expect("emit c");
    c.push_str(
        "int main(void) { printf(\"%d %d %d %.1f %d %lld\\n\", summe5(), bis6(), boolcheck(), halb9(), ganz39(), (long long)gross21()); return 0; }\n",
    );
    let dir = std::env::temp_dir().join("wasmrustwasm_c");
    fs::create_dir_all(&dir).expect("tmp");
    let cs = dir.join("features.c");
    let bin = dir.join("features");
    fs::write(&cs, c).expect("c schreiben");
    let out = std::process::Command::new("clang")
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
    let run = std::process::Command::new(&bin).output().expect("bin");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "15 9 1 4.5 3 42",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
#[ignore]
fn native_c_strings_vec_structs_enums() {
    let src = r#"
struct P {
    x: i32,
    y: i64,
}

struct Item {
    id: i32,
    w: i32,
}

enum K {
    A,
    B(i32),
}

fn make(n: i32) -> P {
    P { x: n, y: (n as i64) * 10 }
}

fn total(p: P) -> i64 {
    (p.x as i64) + p.y
}

fn pick(n: i32) -> K {
    let mut k: K = K::A;
    if n > 0 {
        k = K::B(n);
    }
    k
}

fn summe(v: Vec<i32>) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    while i < v.len() {
        s += v[i];
        i += 1;
    }
    s
}

#[no_mangle]
pub extern "C" fn ptotal() -> i64 {
    let p: P = make(3);
    total(p)
}

#[no_mangle]
pub extern "C" fn enumcheck() -> i32 {
    let k: K = pick(7);
    match k {
        K::B(v) => v * 2,
        K::A => 0,
    }
}

#[no_mangle]
pub extern "C" fn strcheck() -> i32 {
    let s: String = String::from("hallo");
    if s == "hallo" {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn strpush() -> i32 {
    let mut s: String = String::from("ab");
    s.push('c');
    if s == "abc" {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn vecsum() -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.push(4);
    v.push(5);
    summe(v)
}

#[no_mangle]
pub extern "C" fn vecstr() -> i32 {
    let mut v: Vec<String> = Vec::new();
    v.push(String::from("a"));
    v.push(String::from("bb"));
    if v.len() == 2 && v[0] == "a" {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn vecitem() -> i32 {
    let mut v: Vec<Item> = Vec::new();
    v.push(Item { id: 2, w: 3 });
    v.push(Item { id: 4, w: 5 });
    v[0].id + v[1].w
}
"#;
    let prog = compiler::parser::parse(src).expect("parse");
    let checked = compiler::typecheck::check(prog).expect("check");
    let mut c = backend_c::emit_c(&checked).expect("emit c");
    c.push_str(
        "int main(void) { printf(\"%lld %d %d %d %d %d %d\\n\", (long long)ptotal(), enumcheck(), strcheck(), strpush(), vecsum(), vecstr(), vecitem()); return 0; }\n",
    );
    let dir = std::env::temp_dir().join("wasmrustwasm_c");
    fs::create_dir_all(&dir).expect("tmp");
    let cs = dir.join("strings_vec.c");
    let bin = dir.join("strings_vec");
    fs::write(&cs, c).expect("c schreiben");
    let out = std::process::Command::new("clang")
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
    let run = std::process::Command::new(&bin).output().expect("bin");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "33 14 1 1 12 1 7",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
#[ignore]
fn native_c_mut_params() {
    let src = r#"
fn bump(x: &mut i32) {
    *x += 1;
}

fn add_to(v: &mut Vec<i32>, w: i32) {
    v.push(w);
}

#[no_mangle]
pub extern "C" fn mutscalar() -> i32 {
    let mut a: i32 = 5;
    bump(&mut a);
    bump(&mut a);
    a
}

#[no_mangle]
pub extern "C" fn mutvec() -> i32 {
    let mut v: Vec<i32> = Vec::new();
    add_to(&mut v, 7);
    add_to(&mut v, 8);
    v[0] + v[1]
}
"#;
    let prog = compiler::parser::parse(src).expect("parse");
    let checked = compiler::typecheck::check(prog).expect("check");
    let mut c = backend_c::emit_c(&checked).expect("emit c");
    c.push_str(
        "int main(void) { printf(\"%d %d\\n\", mutscalar(), mutvec()); return 0; }\n",
    );
    let dir = std::env::temp_dir().join("wasmrustwasm_c");
    fs::create_dir_all(&dir).expect("tmp");
    let cs = dir.join("mut_params.c");
    let bin = dir.join("mut_params");
    fs::write(&cs, c).expect("c schreiben");
    let out = std::process::Command::new("clang")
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
    let run = std::process::Command::new(&bin).output().expect("bin");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "7 15",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}

#[test]
#[ignore]
fn native_c_traps() {
    let dir = std::env::temp_dir().join("wasmrustwasm_c");
    fs::create_dir_all(&dir).expect("tmp");
    let cases: [(&str, &str, &str); 2] = [
        (
            "div_zero",
            r#"
#[no_mangle]
pub extern "C" fn divzero(n: i32) -> i32 { 100 / n }
"#,
            "division",
        ),
        (
            "oob",
            r#"
#[no_mangle]
pub extern "C" fn oob() -> i32 {
    let v: Vec<i32> = vec![1, 2];
    v[5]
}
"#,
            "index",
        ),
    ];
    for (name, src, needle) in cases {
        let prog = compiler::parser::parse(src).expect("parse");
        let checked = compiler::typecheck::check(prog).expect("check");
        let mut c = backend_c::emit_c(&checked).expect("emit c");
        if name == "div_zero" {
            c.push_str("int main(void) { return divzero(0); }\n");
        } else {
            c.push_str("int main(void) { return oob(); }\n");
        }
        let cs = dir.join(format!("{name}.c"));
        let bin = dir.join(name);
        fs::write(&cs, c).expect("c schreiben");
        let out = std::process::Command::new("clang")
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
        let run = std::process::Command::new(&bin).output().expect("bin");
        assert!(!run.status.success(), "{name}: trap erwartet");
        let stderr = String::from_utf8_lossy(&run.stderr);
        assert!(
            stderr.contains(needle),
            "{name}: stderr ohne '{needle}': {stderr}"
        );
    }
}

#[test]
#[ignore]
fn native_c_float_math() {
    let src = r#"
fn calc(x: f64) -> f64 {
    let a: f64 = x.sqrt();
    let b: f64 = x.floor();
    let c: f64 = x.ceil();
    let d: f64 = x.round();
    let e: f64 = x.trunc();
    let f: f64 = x.powi(2);
    a + b + c + d + e + f
}

fn f32calc(x: f32) -> f32 {
    x.sqrt()
}

#[no_mangle]
pub extern "C" fn calc25() -> f64 {
    calc(2.25)
}

#[no_mangle]
pub extern "C" fn f32calc9() -> f32 {
    f32calc(2.25f32)
}
"#;
    let prog = compiler::parser::parse(src).expect("parse");
    let checked = compiler::typecheck::check(prog).expect("check");
    let mut c = backend_c::emit_c(&checked).expect("emit c");
    c.push_str(
        "int main(void) { printf(\"%.4f %.2f\\n\", calc25(), (double)f32calc9()); return 0; }\n",
    );
    let dir = std::env::temp_dir().join("wasmrustwasm_c");
    fs::create_dir_all(&dir).expect("tmp");
    let cs = dir.join("floatmath.c");
    let bin = dir.join("floatmath");
    fs::write(&cs, c).expect("c schreiben");
    let out = std::process::Command::new("clang")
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
    let run = std::process::Command::new(&bin).output().expect("bin");
    assert_eq!(
        String::from_utf8_lossy(&run.stdout).trim(),
        "15.5625 1.50",
        "stderr: {}",
        String::from_utf8_lossy(&run.stderr)
    );
}
