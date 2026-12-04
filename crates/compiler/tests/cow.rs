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
fn cow_borrowed_owned_into_owned() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cow_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::borrow::Cow;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: Cow<str> = Cow::Borrowed("hello");
    let b: Cow<str> = Cow::Owned("world".to_string());
    let mut r: i32 = 0;
    if a == "hello" {
        r = r + 1;
    }
    if b.as_ref() == "world" {
        r = r + 2;
    }
    let c: String = b.into_owned();
    if c == "world" {
        r = r + 4;
    }
    r + a.len() as i32 + c.len() as i32 + n * 0
}
"#;
    assert_run(src, &dir, "cow", &[(0, 17)]);
}

#[test]
fn cow_funktion_mit_lifetime() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cowfn_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::borrow::Cow;

fn mk<'a>(x: &'a str) -> Cow<'a, str> {
    Cow::Borrowed(x)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = "hello".to_string();
    let c: Cow<str> = mk(&s);
    let t: String = "hello".to_string();
    let d: Cow<str> = Cow::Owned(t);
    let mut r: i32 = 0;
    if c == "hello" {
        r = r + 1;
    }
    if d.as_ref() == "hello" {
        r = r + 2;
    }
    r + c.len() as i32 + d.len() as i32 + n * 0
}
"#;
    assert_run(src, &dir, "cowfn", &[(0, 13)]);
}

#[test]
fn cow_slice_typfehler_lehnt_ab() {
    let err = compiler::compile(
        "use std::borrow::Cow;\nfn f(n: i32) -> i32 { let c: Cow<'a, [i32]> = Cow::Owned(n); n }",
    )
    .err()
    .expect("Cow<[T]> mit skalar-wert muss abgelehnt werden");
    assert!(
        err.msg.contains("unbekannte vec-variable"),
        "msg: {}",
        err.msg
    );
}
