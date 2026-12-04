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
fn traits_deklaration_und_impl() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_traits_impl_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
trait Shape {
    fn area(&self) -> i32;
    fn twice(&self) -> i32;
}

struct Rect {
    w: i32,
    h: i32,
}

impl Shape for Rect {
    fn area(&self) -> i32 {
        self.w * self.h
    }

    fn twice(&self) -> i32 {
        self.w * 2
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: Rect = Rect { w: n, h: 3 };
    r.area() + r.twice()
}
"#;
    assert_run(src, &dir, "shape", &[(0, 0), (2, 10), (5, 25)]);
}

#[test]
fn traits_generischer_impl() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_traits_gen_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
trait First {
    fn first(&self) -> i32;
}

struct Pair<A, B> {
    a: A,
    b: B,
}

impl<T> First for Pair<T, T> {
    fn first(&self) -> i32 {
        self.a * 10 + self.b
    }
}

fn zip<A, B>(x: A, y: B) -> Pair<A, B> {
    Pair { a: x, b: y }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = zip(n, n + 1);
    p.first()
}
"#;
    assert_run(src, &dir, "genfirst", &[(0, 1), (5, 56), (9, 100)]);
}

#[test]
fn traits_derive_clone_partialeq_default() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_traits_derive_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[derive(Clone, PartialEq, Default)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Clone, PartialEq)]
enum Flag {
    On,
    Off,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: Point = Point::default();
    let q = Point::default();
    let mut r: i32 = 1000 + p.x + q.y;
    if p == q {
        r = r + 100;
    }
    let a: Point = Point { x: n, y: 2 };
    let b: Point = a.clone();
    if b == a {
        r = r + 10;
    }
    let f: Flag = Flag::On;
    let g: Flag = f.clone();
    if g == Flag::On {
        r = r + 1;
    }
    r + n
}
"#;
    assert_run(src, &dir, "derive", &[(0, 1111), (5, 1116), (20, 1131)]);
}

#[test]
fn traits_assoziierte_typen_werden_uebersprungen() {
    let ok = compiler::compile(
        "trait X { type A; const K: i32; fn f(&self) -> i32; }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n }",
    );
    assert!(ok.is_ok(), "trait mit assoziierten items muss parsebar sein");
}

#[test]
fn traits_bound_ord_pruefung() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_traits_bound_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
fn maxo<T: Ord>(a: T, b: T) -> T {
    if a < b { b } else { a }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    maxo(n, 7) * 10 + maxo(n + 1, 3)
}
"#;
    assert_run(src, &dir, "boundord", &[(0, 73), (5, 76), (9, 100)]);

    let err = compiler::compile(
        "fn maxo<T: Ord>(a: T, b: T) -> T { if a < b { b } else { a } }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { let x: f64 = maxo(1.5, 2.5); x as i32 + n }",
    )
    .err()
    .expect("f64 erfuellt Ord nicht");
    assert!(
        err.msg.contains("erfüllt bound 'Ord' nicht") && err.msg.contains("f64"),
        "msg: {}",
        err.msg
    );
}

#[test]
fn traits_bound_unbekannter_trait() {
    let err = compiler::compile(
        "fn show<T: Display>(a: T) -> T { a }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { show(n) }",
    )
    .err()
    .expect("unbekannter bound muss abgelehnt werden");
    assert!(
        err.msg.contains("bound 'Display' wird nicht unterstützt"),
        "msg: {}",
        err.msg
    );
}

#[test]
fn traits_methoden_bound_pruefung() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_traits_mbound_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
struct Pair<A, B> {
    a: A,
    b: B,
}

impl<T: Ord> Pair<T, T> {
    fn maxo(self) -> T {
        if self.a < self.b { self.b } else { self.a }
    }
}

fn zip<A, B>(x: A, y: B) -> Pair<A, B> {
    Pair { a: x, b: y }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = zip(n, 9);
    p.maxo()
}
"#;
    assert_run(src, &dir, "mbound", &[(0, 9), (5, 9), (20, 20)]);

    let err = compiler::compile(
        "struct Pair<A, B> { a: A, b: B }\nimpl<T: Ord> Pair<T, T> { fn maxo(self) -> T { if self.a < self.b { self.b } else { self.a } } }\nfn zip<A, B>(x: A, y: B) -> Pair<A, B> { Pair { a: x, b: y } }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { let p = zip(1.5, 2.5); p.maxo() as i32 + n }",
    )
    .err()
    .expect("f64-instanz darf Ord-methode nicht nutzen");
    assert!(
        err.msg.contains("erfüllt bound 'Ord' nicht"),
        "msg: {}",
        err.msg
    );
}

#[test]
fn traits_default_mit_string_vec_option_enum_feldern() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_traits_drich_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[derive(Default)]
enum Flag {
    #[default]
    A,
    B,
}

#[derive(Default, Clone, PartialEq)]
struct Rich {
    name: String,
    items: Vec<i32>,
    first: Option<i32>,
    f: Flag,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: Rich = Rich::default();
    let s = Rich::default();
    let mut acc: i32 = 1000 + r.name.len() as i32 + r.items.len() as i32 + s.name.len() as i32;
    match r.first {
        Some(_) => {
            acc = acc + 500;
        }
        None => {
            acc = acc + 50;
        }
    }
    match r.f {
        Flag::A => {
            acc = acc + 7;
        }
        Flag::B => {
            acc = acc + 900;
        }
    }
    acc + n
}
"#;
    assert_run(src, &dir, "drich", &[(0, 1057), (5, 1062), (40, 1097)]);
}

#[test]
fn traits_enum_default_attribut() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_traits_edef_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[derive(Default)]
enum Flag {
    On,
    #[default]
    Off,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let f: Flag = Flag::default();
    let g = Flag::default();
    let mut r: i32 = 100;
    match f {
        Flag::On => {
            r = r + 1;
        }
        Flag::Off => {
            r = r + 10;
        }
    }
    if g == Flag::Off {
        r = r + 1000;
    }
    r + n
}
"#;
    assert_run(src, &dir, "edef", &[(0, 1110), (5, 1115), (30, 1140)]);

    let err = compiler::compile(
        "enum Plain { A, B }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { let p: Plain = Plain::default(); n }",
    )
    .err()
    .expect("enum ohne #[default] muss abgelehnt werden");
    assert!(
        err.msg.contains("kein #[default]-attribut"),
        "msg: {}",
        err.msg
    );
}

#[test]
fn traits_default_methoden_im_trait() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_traits_dmeth_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
trait Shape {
    fn area(&self) -> i32;

    fn twice(&self) -> i32 {
        self.area() * 2
    }

    fn plus(&self, k: i32) -> i32 {
        self.area() + k
    }
}

struct Rect {
    w: i32,
    h: i32,
}

impl Shape for Rect {
    fn area(&self) -> i32 {
        self.w * self.h
    }
}

struct Square {
    a: i32,
}

impl Shape for Square {
    fn area(&self) -> i32 {
        self.a * self.a
    }

    fn twice(&self) -> i32 {
        self.a * 200
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: Rect = Rect { w: n, h: 3 };
    let s: Square = Square { a: n + 1 };
    r.twice() + r.plus(5) + s.twice()
}
"#;
    assert_run(src, &dir, "dmeth", &[(0, 205), (5, 1250), (10, 2295)]);
}

#[test]
fn traits_operator_add_sub() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_traits_op_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
struct Point {
    x: i32,
    y: i32,
}

impl std::ops::Add for Point {
    type Output = Point;

    fn add(self, rhs: Point) -> Point {
        Point { x: self.x + rhs.x, y: self.y + rhs.y }
    }
}

impl std::ops::Sub for Point {
    type Output = Point;

    fn sub(self, rhs: Point) -> Point {
        Point { x: self.x - rhs.x, y: self.y - rhs.y }
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: Point = Point { x: n, y: 2 };
    let b: Point = Point { x: 3, y: 5 };
    let c: Point = a + b;
    let d = c - b;
    d.x * 10 + d.y + c.x
}
"#;
    assert_run(src, &dir, "opadd", &[(0, 5), (5, 60), (10, 115)]);
}

#[test]
fn traits_nach_impl_deklariert() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_traits_after_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
struct Rect {
    w: i32,
    h: i32,
}

impl Shape for Rect {
    fn area(&self) -> i32 {
        self.w * self.h
    }
}

trait Shape {
    fn area(&self) -> i32;

    fn twice(&self) -> i32 {
        self.area() * 2
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: Rect = Rect { w: n, h: 3 };
    r.twice() + r.area()
}
"#;
    assert_run(src, &dir, "tafter", &[(0, 0), (2, 18), (5, 45)]);
}

#[test]
fn traits_operator_div_rem_neg() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_traits_op2_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
struct Point {
    x: i32,
    y: i32,
}

impl Div for Point {
    type Output = Point;

    fn div(self, rhs: Point) -> Point {
        Point { x: self.x / rhs.x, y: self.y / rhs.y }
    }
}

impl Rem for Point {
    type Output = Point;

    fn rem(self, rhs: Point) -> Point {
        Point { x: self.x % rhs.x, y: self.y % rhs.y }
    }
}

impl Neg for Point {
    type Output = Point;

    fn neg(self) -> Point {
        Point { x: 0 - self.x, y: 0 - self.y }
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: Point = Point { x: n * 10, y: 20 };
    let b: Point = Point { x: 3, y: 6 };
    let c: Point = a / b;
    let d: Point = a % b;
    let e: Point = -c;
    e.x * 100 + e.y * 10 + d.x + d.y
}
"#;
    assert_run(src, &dir, "opdrm", &[(0, -28), (5, -1626), (10, -3327)]);
}

#[test]
fn traits_operator_generischer_struct() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_traits_opgen_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
struct Pair<T> {
    a: T,
    b: T,
}

impl<T: std::ops::Add<Output = T> + Copy> Add for Pair<T> {
    type Output = Pair<T>;

    fn add(self, rhs: Pair<T>) -> Pair<T> {
        Pair { a: self.a + rhs.a, b: self.b + rhs.b }
    }
}

impl<T: std::ops::Sub<Output = T> + Copy> Sub for Pair<T> {
    type Output = Pair<T>;

    fn sub(self, rhs: Pair<T>) -> Pair<T> {
        Pair { a: self.a - rhs.a, b: self.b - rhs.b }
    }
}

fn pair<T>(a: T, b: T) -> Pair<T> {
    Pair { a: a, b: b }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = pair(n, 2);
    let q = pair(3, 4);
    let s: Pair = p + q;
    let t: Pair = s - q;
    t.a * 10 + t.b
}
"#;
    assert_run(src, &dir, "opgen", &[(0, 2), (5, 52), (8, 82)]);
}


#[test]
fn display_trait_fmt_write_str() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_disp_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::fmt;

struct W {
    a: i32,
    b: String,
}

impl fmt::Display for W {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[");
        let s: String = format!("{}|{}", self.a, self.b);
        f.write_str(&s);
        f.write_str("]")
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let w: W = W { a: n, b: "xy".to_string() };
    let s: String = format!("{}", w);
    let mut r: i32 = 0;
    if s == "[5|xy]" {
        r = r + 1;
    }
    if s == "[0|xy]" {
        r = r + 2;
    }
    let u: String = format!("w={}", w);
    if u == "w=[5|xy]" {
        r = r + 4;
    }
    r + s.len() as i32 * 10 + n * 0
}
"#;
    assert_run(src, &dir, "disp", &[(5, 65), (0, 62)]);
}

#[test]
fn display_fehlt_lehnt_ab() {
    let err = compiler::compile(
        "struct P { x: i32 }\nfn f(n: i32) -> i32 { let p: P = P { x: n }; let s: String = format!(\"{}\", p); s.len() as i32 }",
    )
    .err()
    .expect("Struct ohne Display muss abgelehnt werden");
    assert!(
        err.msg.contains("keine Display-Implementierung"),
        "msg: {}",
        err.msg
    );
}

#[test]
fn from_into_conversions() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_into_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"struct Wide {
    v: i64,
}

impl From<i32> for Wide {
    fn from(x: i32) -> Wide {
        Wide { v: (x as i64) * 3i64 }
    }
}

struct Pair {
    a: i32,
    b: i32,
}

impl From<Wide> for Pair {
    fn from(w: Wide) -> Pair {
        Pair { a: (w.v / 3i64) as i32, b: 7 }
    }
}

fn mk(n: i32) -> Wide {
    n.into()
}

fn ret_into(n: i32) -> Pair {
    let w: Wide = Wide { v: (n as i64) * 3i64 };
    return w.into();
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let w: Wide = n.into();
    if w.v == (n as i64) * 3i64 { r = r + bit; } bit = bit * 2;
    let p: Pair = w.into();
    if p.a == n && p.b == 7 { r = r + bit; } bit = bit * 2;
    let m: Wide = mk(n);
    if m.v == (n as i64) * 3i64 { r = r + bit; } bit = bit * 2;
    let q: Pair = ret_into(n);
    if q.a == n && q.b == 7 { r = r + bit; } bit = bit * 2;
    let y: i64 = n.into();
    if y == n as i64 { r = r + bit; } bit = bit * 2;
    let f: f64 = n.into();
    if f == n as f64 { r = r + bit; } bit = bit * 2;
    let s: String = "ab".into();
    if s == "ab" { r = r + bit; } bit = bit * 2;
    let t: String = s.clone().into();
    if t == "ab" { r = r + bit; } bit = bit * 2;
    let same: i32 = n.into();
    if same == n { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "intoconv", &[(5, 511), (0, 511)]);
}
