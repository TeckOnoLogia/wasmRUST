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
fn generics_id_und_max2() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
fn id<T>(x: T) -> T {
    x
}

fn max2<T>(a: T, b: T) -> T {
    if a < b { b } else { a }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = id(n * 3);
    let b: i32 = max2(a, 5);
    b * 10 + a
}
"#;
    assert_run(src, &dir, "idmax", &[(0, 50), (1, 53), (4, 132), (10, 330)]);
}

#[test]
fn generics_i64_und_f64() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_ty_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
fn id<T>(x: T) -> T {
    x
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i64 = id(2i64) * n as i64;
    let b: f64 = id(1.5) * n as f64;
    a as i32 + b as i32
}
"#;
    assert_run(src, &dir, "idty", &[(0, 0), (2, 7), (4, 14), (10, 35)]);
}

#[test]
fn generics_mehrere_instantiierungen_eines_templates() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_multi_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
fn id<T>(x: T) -> T {
    x
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = id(n);
    let b: i32 = id(a + 1);
    let c: i64 = id(7i64);
    let d: bool = id(n > 3);
    let mut r: i32 = b * 100 + c as i32;
    if d {
        r = r + 1;
    }
    r
}
"#;
    assert_run(src, &dir, "idmulti", &[(0, 107), (5, 608), (8, 908)]);
}

#[test]
fn generics_zwei_typparameter() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_two_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
fn first<A, B>(a: A, b: B) -> A {
    a
}

fn second<A, B>(a: A, b: B) -> B {
    b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = first(n * 2, 1.5);
    let b: f64 = second(true, 2.5);
    let c: i64 = first(7i64, true);
    a + b as i32 + c as i32
}
"#;
    assert_run(src, &dir, "twotp", &[(0, 9), (1, 11), (5, 19)]);
}

#[test]
fn generics_where_klausel_und_bounds() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_where_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
fn max3<T>(a: T, b: T) -> T
where
    T: PartialOrd,
{
    if a < b { b } else { a }
}

fn id<T>(x: T) -> T {
    x
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = id(n * 2);
    max3(a, 9) * 100 + a
}
"#;
    assert_run(src, &dir, "where", &[(0, 900), (1, 902), (6, 1212), (20, 4040)]);
}

#[test]
fn generics_lehr_uneinheitliche_typen_ab() {
    let err = compiler::compile(
        "fn max2<T>(a: T, b: T) -> T { if a < b { b } else { a } }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { max2(n, 1i64) }",
    )
    .err()
    .expect("uneinheitliche typen muessen abgelehnt werden");
    assert!(err.msg.contains("uneinheitlich"), "msg: {}", err.msg);
}

#[test]
fn generics_generischer_struct_pair() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_pair_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
struct Pair<A, B> {
    a: A,
    b: B,
}

fn zip<A, B>(x: A, y: B) -> Pair<A, B> {
    Pair { a: x, b: y }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = zip(n * 2, n < 5);
    let mut r: i32 = p.a;
    if p.b {
        r = r + 100;
    }
    r
}
"#;
    assert_run(src, &dir, "pair", &[(0, 100), (1, 102), (5, 10), (9, 18)]);
}

#[test]
fn generics_zwei_struct_instantiierungen() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_pair2_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
struct Pair<A, B> {
    a: A,
    b: B,
}

fn zip<A, B>(x: A, y: B) -> Pair<A, B> {
    Pair { a: x, b: y }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = zip(n * 2, n < 5);
    let q = zip(1.5, 7i64);
    let mut r: i32 = p.a + q.a as i32 + q.b as i32;
    if p.b {
        r = r + 100;
    }
    r
}
"#;
    assert_run(src, &dir, "pair2", &[(0, 108), (1, 110), (5, 18), (9, 26)]);
}

#[test]
fn generics_struct_mit_string_und_enum_feld() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_named_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
enum Kind {
    KA,
    KB,
}

struct Named<T> {
    name: String,
    kind: Kind,
    v: T,
}

fn mk<T>(v: T) -> Named<T> {
    Named { name: "abcd".to_string(), kind: Kind::KB, v: v }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a = mk(n * 2);
    let mut r: i32 = a.name.len() as i32 + a.v;
    match a.kind {
        Kind::KA => {}
        Kind::KB => {
            r = r + 100;
        }
    }
    r
}
"#;
    assert_run(src, &dir, "named", &[(0, 104), (5, 114), (20, 144)]);
}

#[test]
fn generics_generisches_enum_wrap() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_enum_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
enum Wrap<T> {
    Empty,
    Full(T),
}

fn full<T>(x: T) -> Wrap<T> {
    Wrap::Full(x)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let w = full(n * 2);
    let mut r: i32 = 0;
    match w {
        Wrap::Empty => {
            r = 0 - 1;
        }
        Wrap::Full(v) => {
            r = v + 5;
        }
    }
    r
}
"#;
    assert_run(src, &dir, "wrape", &[(0, 5), (5, 15), (-3, -1)]);
}

#[test]
fn generics_enum_zwei_typparameter() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_enum2_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
enum Maybe2<A, B> {
    Nix,
    Paar(A, B),
}

fn mk2<A, B>(a: A, b: B) -> Maybe2<A, B> {
    Maybe2::Paar(a, b)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let m = mk2(n, 7);
    let mut r: i32 = 0;
    match m {
        Maybe2::Nix => {
            r = 0 - 1;
        }
        Maybe2::Paar(a, b) => {
            r = a * 10 + b;
        }
    }
    r
}
"#;
    assert_run(src, &dir, "maybe2", &[(0, 7), (5, 57), (-2, -13)]);
}

#[test]
fn generics_generische_methoden_struct() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_meth_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
struct Pair<A, B> {
    a: A,
    b: B,
}

impl<T> Pair<T, T> {
    fn first(self) -> T {
        self.a
    }

    fn sum(self) -> T {
        self.a + self.b
    }
}

fn zip<A, B>(x: A, y: B) -> Pair<A, B> {
    Pair { a: x, b: y }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = zip(n * 2, n + 3);
    p.sum() * 10 + p.first()
}
"#;
    assert_run(src, &dir, "meth", &[(0, 30), (5, 190), (10, 350)]);
}

#[test]
fn generics_generische_methoden_enum() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_emeth_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
enum Wrap<T> {
    Empty,
    Full(T),
}

impl<T> Wrap<T> {
    fn or_else(self, d: T) -> T {
        match self {
            Wrap::Empty => d,
            Wrap::Full(v) => v,
        }
    }
}

fn full<T>(x: T) -> Wrap<T> {
    Wrap::Full(x)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let w = full(n * 2);
    if n > 100 {
        let e = full(0 - 1);
        e.or_else(0)
    } else {
        w.or_else(7)
    }
}
"#;
    assert_run(src, &dir, "emeth", &[(0, 0), (5, 10), (200, -1)]);
}

#[test]
fn generics_lehr_methoden_mit_string_param_ab() {
    let err = compiler::compile(
        "struct Pair<A, B> { a: A, b: B }\nimpl<T> Pair<T, T> { fn take(self, s: String) -> T { self.a } }\nfn zip<A, B>(x: A, y: B) -> Pair<A, B> { Pair { a: x, b: y } }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { let p = zip(n, n); p.take(\"x\".to_string()) }",
    )
    .err()
    .expect("string-parameter in generischer methode muss abgelehnt werden");
    assert!(
        err.msg.contains("nicht unterstützten typ"),
        "msg: {}",
        err.msg
    );
}

#[test]
fn generics_struct_mit_vec_und_option_feldern() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_bag_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
struct Bag<T> {
    items: Vec<T>,
    first: Option<T>,
}

fn mk<T>(items: Vec<T>, x: T) -> Bag<T> {
    Bag { items: items, first: Some(x) }
}

impl<T> Bag<T> {
    fn first_of(self) -> T {
        self.items[0]
    }

    fn has(self) -> bool {
        match self.first {
            Some(_) => true,
            None => false,
        }
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n * 2);
    v.push(n + 1);
    let b = mk(v, n * 10);
    let mut r: i32 = b.first_of();
    if b.has() {
        r = r + 100;
    }
    r
}
"#;
    assert_run(src, &dir, "bag", &[(0, 100), (5, 110), (-3, 94)]);
}

#[test]
fn generics_funktionen_mit_vec_und_option_parametern() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_generics_vopt_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
fn first_elem<T>(v: Vec<T>) -> T {
    v[0]
}

fn pick_or<T>(o: Option<T>, d: T) -> T {
    match o {
        Some(v) => v,
        None => d,
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n + 7);
    v.push(1);
    let o: Option<i32> = Some(n * 3);
    let e: Option<i32> = None;
    first_elem(v) + pick_or(o, 5) + pick_or(e, 2)
}
"#;
    assert_run(src, &dir, "vopt", &[(0, 9), (5, 29), (10, 49)]);
}

#[test]
fn generics_lehr_vec_argument_ohne_variable_ab() {
    let err = compiler::compile(
        "fn first_elem<T>(v: Vec<T>) -> T { v[0] }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { first_elem(vec![n]) }",
    )
    .err()
    .expect("vec-literal als generisches argument muss abgelehnt werden");
    assert!(
        err.msg.contains("vec-variable"),
        "msg: {}",
        err.msg
    );
}
