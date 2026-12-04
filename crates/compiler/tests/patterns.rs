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

#[test]
fn match_exhaustiv_ohne_wildcard() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_exh_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
enum E { A, B, C }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: E = E::A;
    let b: E = E::B;
    let c: E = E::C;
    let ra: i32 = match a { E::A => 1, E::B => 2, E::C => 3 };
    let rb: i32 = match b { E::A => 1, E::B => 2, E::C => 3 };
    let rc: i32 = match c { E::A => 1, E::B => 2, E::C => 3 };
    ra * 100 + rb * 10 + rc + n * 0
}
"#;
    assert_run(src, &dir, "exh", &[(0, 123)]);
}

#[test]
fn match_wildcard_deckt_ab() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_wild_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
enum E { A, B, C }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: E = E::B;
    let r: i32 = match b { E::A => 1, _ => 9 };
    r + n * 0
}
"#;
    assert_run(src, &dir, "wild", &[(0, 9)]);
}

#[test]
fn match_nicht_exhaustiv_lehnt_ab() {
    let err = compiler::compile(
        "enum E { A, B, C }\nfn f(n: i32) -> i32 { let e: E = E::C; let r: i32 = match e { E::A => 1, E::B => 2 }; r + n }",
    )
    .err()
    .expect("nicht exhaustiver match muss abgelehnt werden");
    assert!(err.msg.contains("nicht alle varianten"), "msg: {}", err.msg);
    assert!(err.msg.contains("C"), "msg: {}", err.msg);
}

#[test]
fn match_guard_zaehlt_nicht_als_abdeckung() {
    let err = compiler::compile(
        "enum E { A, B, C }\nfn f(n: i32) -> i32 { let e: E = E::A; let c: bool = n > 0; let r: i32 = match e { E::A if c => 1, E::B => 2 }; r + n }",
    )
    .err()
    .expect("guarded arm darf nicht als Abdeckung zaehlen");
    assert!(
        err.msg.contains("nicht alle varianten"),
        "msg: {}",
        err.msg
    );
    assert!(err.msg.contains("A") && err.msg.contains("C"), "msg: {}", err.msg);
}

#[test]
fn match_doppelte_variante_lehnt_ab() {
    let err = compiler::compile(
        "enum E { A, B }\nfn f(n: i32) -> i32 { let e: E = E::A; let r: i32 = match e { E::A => 1, E::A => 2, E::B => 3 }; r + n }",
    )
    .err()
    .expect("doppelte variante muss abgelehnt werden");
    assert!(err.msg.contains("doppelt"), "msg: {}", err.msg);
}

#[test]
fn match_zwei_wildcards_lehnt_ab() {
    let err = compiler::compile(
        "enum E { A, B }\nfn f(n: i32) -> i32 { let e: E = E::B; match e { E::A => {}, _ => {}, _ => {} } n }",
    )
    .err()
    .expect("zwei unguarded wildcards muessen abgelehnt werden");
    assert!(err.msg.contains("unerreichbar"), "msg: {}", err.msg);
}

#[test]
fn match_option_exhaustiv() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_optexh_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let o: Option<i32> = Some(n);
    let p: Option<i32> = None;
    let a: i32 = match o { Some(x) => x, None => 100 };
    let b: i32 = match p { Some(x) => x, None => 7 };
    a + b
}
"#;
    assert_run(src, &dir, "optexh", &[(5, 12), (0, 7), (-3, 4)]);
}


#[test]
fn at_bind_stmt_und_match_ausdruck() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_at_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
enum E {
    A,
    B(i32),
}

fn peek(e: E) -> i32 {
    match e {
        E::A => 5,
        E::B(y) => y,
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let e: E = E::B(n + 2);
    match e {
        v @ E::A => {
            r = r + 1;
        }
        v @ E::B(x) => {
            r = r + x * 10;
            r = r + peek(v);
        }
    }
    let e2: E = E::A;
    match e2 {
        v @ E::B(x) if x > 0 => {
            r = r + x;
        }
        v @ E::A => {
            r = r + peek(v) * 100;
        }
        _ => {
            r = r + 1000;
        }
    }
    let e3: E = E::B(n + 7);
    let z: i32 = match e3 {
        v @ E::A => peek(v),
        v @ E::B(x) => peek(v) * 10 + x,
    };
    r + z * 1000
}
"#;
    assert_run(src, &dir, "at", &[(0, 77522), (5, 132577), (-3, 44489)]);
}

#[test]
fn match_guard_im_ersten_arm() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_gfirst_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
enum E {
    A,
    B(i32),
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e: E = E::A;
    let mut r: i32 = 0;
    match e {
        E::B(x) if x > 0 => {
            r = 900 + x;
        }
        E::A => {
            r = 105;
        }
        _ => {
            r = 700;
        }
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "gfirst", &[(0, 105)]);
}

#[test]
fn at_bind_name_at_wildcard() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_atw_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
enum E {
    A,
    B(i32),
}

fn peek(e: E) -> i32 {
    match e {
        E::A => 3,
        E::B(x) => x,
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e: E = E::B(n + 1);
    let mut r: i32 = 0;
    match e {
        v @ _ => {
            r = r + peek(v) * 10;
        }
    }
    let e2: E = E::A;
    match e2 {
        v @ _ if peek(v) == 3 => {
            r = r + peek(v);
        }
        _ => {
            r = r + 1000;
        }
    }
    r
}
"#;
    assert_run(src, &dir, "atw", &[(0, 13), (4, 53), (-3, -17)]);
}


#[test]
fn while_let_vec_pop_ops() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_wlpop_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"use std::collections::VecDeque;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    let mut r: i32 = 0;
    while let Some(x) = v.pop() {
        r = r + x;
    }
    let mut w: VecDeque<i32> = VecDeque::new();
    w.push_back(10);
    w.push_back(20);
    while let Some(x) = w.pop_back() {
        r = r + x * 2;
    }
    let mut u: VecDeque<i32> = VecDeque::new();
    u.push_back(5);
    u.push_back(7);
    while let Some(x) = u.pop_front() {
        r = r + x * 100;
    }
    if v.len() == 0 {
        r = r + 100000;
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "wlpop", &[(5, 101266), (0, 101266)]);
}
