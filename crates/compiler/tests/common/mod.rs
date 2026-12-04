use std::process::Command;

pub fn node_ok() -> bool {
    Command::new("node")
        .arg("--version")
        .stderr(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub fn run_in_node(dir: &std::path::Path, wasm: &[u8], calls: &str) -> String {
    let wasm_path = dir.join("prog.wasm");
    std::fs::write(&wasm_path, wasm).expect("wasm schreiben");
    let script = dir.join("test.mjs");
    let mut js = String::from(
        "import * as fs from 'node:fs';\n\
         const mod = await WebAssembly.instantiate(fs.readFileSync(process.argv[2]));\n\
         const e = mod.instance.exports;\n",
    );
    js.push_str(calls);
    js.push_str("\n");
    std::fs::write(&script, js).expect("script schreiben");
    let out = Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(wasm_path.to_str().unwrap())
        .output()
        .expect("node ausführen");
    if !out.status.success() {
        panic!("node fehler: {}", String::from_utf8_lossy(&out.stderr));
    }
    String::from_utf8_lossy(&out.stdout).to_string()
}

pub const SRC: &str = r#"
#[no_mangle]
pub extern "C" fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[no_mangle]
pub extern "C" fn fib(n: i32) -> i32 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}

#[no_mangle]
pub extern "C" fn fact_loop(n: i64) -> i64 {
    let mut n2 = n;
    let mut acc: i64 = 1;
    while n2 > 1 {
        acc = acc * n2;
        n2 = n2 - 1;
    }
    acc
}

#[no_mangle]
pub extern "C" fn avg(a: f64, b: f64) -> f64 {
    (a + b) / 2.0
}

#[no_mangle]
pub extern "C" fn sum_upto(s: i64) -> i64 {
    let mut t: i64 = 0;
    let mut c: i64 = s;
    loop {
        if c == 0 { break; }
        t = t + c;
        c = c - 1;
        continue;
    }
    t
}

#[no_mangle]
pub extern "C" fn pick(x: i32) -> i32 {
    let mut r: i32 = x;
    if r > 100 { r = 100; } else if r < 0 { r = 0; }
    r
}

#[no_mangle]
pub extern "C" fn clear_bits(x: u32, mask: u32) -> u32 {
    x & !mask
}

#[no_mangle]
pub extern "C" fn half_f(x: f32) -> f32 {
    x / 2f32
}

struct P { x: i32, y: i32 }

#[no_mangle]
pub extern "C" fn st(x: i32, y: i32) -> i32 {
    let mut a: P = P { x: x, y: y };
    let b: P = a;
    a.x = 10;
    b.x * a.x + b.y * a.y
}

struct V { x: f64, y: f64 }

#[no_mangle]
pub extern "C" fn hyp2(a: f64, b: f64) -> f64 {
    let v: V = V { x: a * a, y: b * b };
    v.x + v.y
}

enum Opt { None, Some(i32) }

#[no_mangle]
pub extern "C" fn pick_e(x: i32) -> i32 {
    let mut e: Opt = Opt::None;
    e = Opt::Some(x);
    let mut r: i32 = 0;
    match e {
        Opt::None => { r = -1; }
        Opt::Some(v) => { r = v * 2; }
        _ => { r = 0; }
    }
    r
}

#[no_mangle]
pub extern "C" fn copy_e() -> i32 {
    let a: Opt = Opt::Some(7);
    let b: Opt = a;
    let mut r: i32 = 0;
    match b {
        Opt::Some(v) => { r = v; }
        _ => { r = 3; }
    }
    r
}

#[no_mangle]
pub extern "C" fn vsum(n: i32) -> i32 {
    let mut nums: Vec<i32> = Vec<i32>::with_cap(n);
    let mut i = 0;
    while i < n {
        nums.push(i * i);
        i = i + 1;
    }
    nums[2] = 7;
    let mut s = 0;
    let k = nums.len();
    let mut j = 0;
    while j < k {
        s = s + nums[j];
        j = j + 1;
    }
    s
}

#[no_mangle]
pub extern "C" fn vwrap() -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(4);
    v.push(3);
    v.push(4);
    vtwice(v)
}

fn vtwice(v: Vec<i32>) -> i32 {
    let n = v.len();
    let mut s = 0;
    let mut i = 0;
    while i < n {
        s = s + v[i];
        i = i + 1;
    }
    s * 2
}

#[no_mangle]
pub extern "C" fn vf() -> i32 {
    let mut f: Vec<f64> = Vec<f64>::with_cap(2);
    f.push(2.5);
    (f[0] * 2.0) as i32
}

const K: i32 = 20;
const D: i32 = 3;
const M: i32 = K * D;
const HEAPISH: i64 = 16 * 1024 * 1024;

#[no_mangle]
pub extern "C" fn konst(x: i32) -> i32 {
    x + K
}

#[no_mangle]
pub extern "C" fn konst2() -> i64 {
    HEAPISH - M
}

#[no_mangle]
pub extern "C" fn for_sum(n: i32) -> i32 {
    let mut t: i32 = 0;
    for i in 0..n {
        t = t + i;
    }
    t}

#[no_mangle]
pub extern "C" fn for_cont(n: i32) -> i32 {
    let mut t: i32 = 0;
    for i in 0..n {
        if i % 2 == 0 { continue; }
        t = t + i;
    }
    t
}

#[no_mangle]
pub extern "C" fn for_incl(n: i32) -> i32 {
    let mut t = 0;
    for i in 0..=n { t += i; }
    t
}

#[no_mangle]
pub extern "C" fn for_brk(n: i32) -> i32 {
    let mut t: i32 = 0;
    for i in 0..n {
        if i == 5 { break; }
        t = t + i;
    }
    t
}

#[no_mangle]
pub extern "C" fn for_nested(n: i32) -> i32 {
    let mut t: i32 = 0;
    for i in 0..n {
        for j in 0..i {
            t = t + 1;
        }
    }
    t
}

impl Math {
    fn twice(x: i32) -> i32 { x * 2 }
    pub fn thrice(x: i32) -> i32 { x * 3 }
}

#[no_mangle]
pub extern "C" fn mix2(x: i32) -> i32 {
    Math::twice(x) + Math::thrice(x) + 1
}

fn div(a: i32, b: i32) -> Option<i32> {
    if b == 0 { return None; }
    Some(a / b)
}

#[no_mangle]
pub extern "C" fn div_or0(a: i32, b: i32) -> i32 {
    let d = div(a, b)?;
    d
}

#[no_mangle]
pub extern "C" fn div_or1(a: i32, b: i32) -> i32 {
    let d = div(a, b)? + 1;
    d
}

#[no_mangle]
pub extern "C" fn cls(c: i32) -> i32 {
    if c == b'0' { return 1; }
    if c == b'\n' { return 2; }
    if c >= 'a' && c <= 'z' { return 3; }
    0
}

#[no_mangle]
pub extern "C" fn me(x: i32) -> i32 {
    let mut e: Opt = Opt::None;
    if x > 100 { e = Opt::None; } else { e = Opt::Some(x); }
    match e {
        Opt::None => -1,
        Opt::Some(v) => v * 2,
        _ => 0
    }
}

impl Opt {
    fn is_none(e: Opt) -> i32 {
        match e {
            Opt::None => 1,
            _ => 0
        }
    }
}

#[no_mangle]
pub extern "C" fn en(x: i32) -> i32 {
    let mut e: Opt = Opt::Some(x);
    if x > 100 { e = Opt::None; }
    Opt::is_none(e) * 10 + Opt::is_none(Opt::Some(x))
}

#[no_mangle]
pub extern "C" fn scmp(a: i32) -> i32 {
    let s: String = "fn";
    let t: String = "no";
    let u: String = s.clone();
    if s == t { return 1; }
    if s == u { if a > 0 { return 3; } }
    if t == "no" { if a < 0 { return 4; } }
    if s == "fn" { return 5; }
    if s != "fn" { return 6; }
    0
}

enum Kind { A, B }
struct Rec { k: Kind, name: String, v: i32 }

impl Kind {
    fn code(k: Kind) -> i32 {
        match k {
            Kind::A => 1,
            _ => 2
        }
    }
}

#[no_mangle]
pub extern "C" fn cfld(a: i32) -> i32 {
    let mut r: Rec = Rec { k: Kind::A, name: "fn", v: 5 };
    if a > 0 { r.k = Kind::B; }
    Kind::code(r.k) * 10 + r.v
}

#[no_mangle]
pub extern "C" fn slit(t: String) -> i32 {
    if t == "fn" { return 7; }
    0
}

enum Col { R, G, B }

#[no_mangle]
pub extern "C" fn or_arm(c: i32) -> i32 {
    let mut v: Col = Col::R;
    if c == 1 { v = Col::G; }
    if c == 2 { v = Col::B; }
    let mut r: i32 = 0;
    match v {
        Col::R | Col::B => { r = 10; }
        _ => { r = 20; }
    }
    r
}

fn otail_f1(n: i32) -> Option<u32> {
    if n > 0 { Some(n as u32) } else { None }
}

fn otail_f2(n: i32) -> Option<u32> {
    if n < 0 { Some(((-n) as u32)) } else { None }
}

#[no_mangle]
pub extern "C" fn otail(n: i32) -> i32 {
    let o: Option<u32> = if let Some(i) = otail_f1(n) {
        Some(i as u32)
    } else {
        otail_f2(n).map(|i| i | 1)
    };
    match o {
        Some(v) => v as i32,
        None => -100,
    }
}

enum Flag { Yes, No }
enum Mode { Off, On(Flag) }

enum Lbl { X, Y, Z }

fn pickl(n: i32) -> Lbl {
    match n { 1 => Lbl::Y, 2 => Lbl::Z, _ => Lbl::X }
}

impl Lbl {
    fn name(self) -> &'static str {
        match self {
            Lbl::X => "ex",
            Lbl::Y => "why",
            Lbl::Z => "zed",
        }
    }
}

#[no_mangle]
pub extern "C" fn lbl(n: i32) -> i32 {
    let l: Lbl = pickl(n);
    let s: String = l.name();
    if s == "ex" { return 1; }
    if s == "why" { return 2; }
    3
}

enum K { A, B, C }

fn pickk(n: i32) -> K {
    match n { 1 => K::B, 2 => K::C, _ => K::A }
}

#[no_mangle]
pub extern "C" fn ek(n: i32) -> i32 {
    let k: K = pickk(n);
    match k {
        K::A => 1,
        K::B => 2,
        K::C => 3,
        _ => 0
    }
}

enum Shape { Circle { r: i32 }, Rect { w: i32, h: i32 } }

fn area(s: Shape) -> i32 {
    match s {
        Shape::Circle { r } => r * r,
        Shape::Rect { w, h } => w * h,
        _ => 0
    }
}

#[no_mangle]
pub extern "C" fn sv(n: i32) -> i32 {
    let a: Shape = Shape::Circle { r: n };
    let b: Shape = Shape::Rect { w: n, h: 2 };
    area(a) + area(b)
}

enum Named { V { name: String, k: i32 } }

#[no_mangle]
pub extern "C" fn svs(n: i32) -> i32 {
    let x: Named = Named::V { name: "fn", k: n };
    match x {
        Named::V { name, k } => if name == "fn" { k + 100 } else { 0 },
        _ => 0
    }
}

enum In { L, M(i32) }
enum Out { Flat, Has(In) }

#[no_mangle]
pub extern "C" fn nst(n: i32) -> i32 {
    let mut o: Out = Out::Flat;
    if n >= 0 { o = Out::Has(In::M(n)); }
    match o {
        Out::Has(i) => {
            match i {
                In::L => { return 1; }
                In::M(v) => { return 10 + v; }
                _ => {}
            }
            return 2;
        }
        Out::Flat => { return 0; }
        _ => {}
    }
    99
}

fn optsum(x: Option<i32>, s: Option<String>, f: Option<Flag>) -> i32 {
    let mut r = 0;
    if x.is_some() { r = r + 1; }
    if let Some(v) = x { r = r + v; }
    if s.is_some() { r = r + 10; }
    if let Some(t) = s {
        if t == "fn" { r = r + 100; }
    }
    if f.is_some() { r = r + 1000; }
    if let Some(g) = f {
        if g == Flag::Yes { r = r + 10000; }
    }
    r
}

#[no_mangle]
pub extern "C" fn optp(n: i32) -> i32 {
    let a: Option<i32> = Some(n);
    let b: Option<String> = Some("fn");
    let c: Option<Flag> = Some(Flag::Yes);
    let d: Option<i32> = None;
    optsum(a, b, c) + optsum(d, None, None)
}

fn optmk(k: i32) -> Option<Flag> {
    if k > 0 { return Some(Flag::Yes); }
    None
}

#[no_mangle]
pub extern "C" fn optr(n: i32) -> i32 {
    let o: Option<Flag> = optmk(n);
    if let Some(f) = o {
        if f == Flag::Yes { return 7; }
        return 1;
    }
    0
}

#[no_mangle]
pub extern "C" fn optt(n: i32) -> i32 {
    let a: Option<Flag> = Some(Flag::No);
    let b: Option<Flag> = None;
    let mut r = 0;
    if a.is_some() { r = r + 1; }
    if let Some(f) = a {
        if f == Flag::No { r = r + 10; }
        match f {
            Flag::Yes => { r = r + 100; }
            Flag::No => { r = r + 1000; }
            _ => {}
        }
    }
    if b.is_none() { r = r + 5; }
    r + n
}

#[no_mangle]
pub extern "C" fn emb(n: i32) -> i32 {
    let mut m: Mode = Mode::On(Flag::No);
    if n > 0 { m = Mode::On(Flag::Yes); }
    match m {
        Mode::On(f) => {
            if f == Flag::Yes { return 7; }
            match f {
                Flag::Yes => { return 1; }
                Flag::No => { return 2; }
                _ => {}
            }
        }
        Mode::Off => { return 0; }
        _ => {}
    }
    99
}

struct OptBox { a: Option<i32>, s: Option<String>, f: Option<Flag> }

#[no_mangle]
pub extern "C" fn ofld(n: i32) -> i32 {
    let b: OptBox = OptBox { a: Some(n), s: Some("fn"), f: Some(Flag::Yes) };
    let c: OptBox = OptBox { a: None, s: None, f: None };
    let mut r = 0;
    if b.a.is_some() { r = r + 1; }
    if c.a.is_none() { r = r + 10; }
    if b.s.is_some() { r = r + 100; }
    if b.f.is_some() { r = r + 1000; }
    let aa = match b.a {
        Some(v) => v,
        None => 5,
        _ => 0
    };
    r = r + aa;
    let ss = match b.s {
        Some(t) => if t == "fn" { 1 } else { 0 },
        None => 0,
        _ => 0
    };
    r = r + ss * 10000;
    let ff = match b.f {
        Some(g) => if g == Flag::Yes { 1 } else { 0 },
        None => 0,
        _ => 0
    };
    r = r + ff * 100000;
    r
}

#[no_mangle]
pub extern "C" fn ofld2(n: i32) -> i32 {
    let mut b: OptBox = OptBox { a: Some(n), s: Some("fn"), f: Some(Flag::Yes) };
    let mut r = 0;
    if let Some(v) = b.a { r = r + v; }
    if let Some(t) = b.s {
        if t == "fn" { r = r + 10; }
    }
    if let Some(g) = b.f {
        if g == Flag::Yes { r = r + 100; }
    }
    b.a = Some(2);
    b.s = Some("no");
    b.f = None;
    if let Some(v) = b.a { r = r + v; }
    if b.f.is_none() { r = r + 1000; }
    r
}

#[no_mangle]
pub extern "C" fn oif(n: i32) -> i32 {
    let o: Option<Flag> = if n > 0 { Some(Flag::Yes) } else { None };
    if let Some(f) = o {
        if f == Flag::Yes { return 7; }
        return 1;
    }
    0
}

#[no_mangle]
pub extern "C" fn oif2(n: i32) -> i32 {
    let o: Option<String> = if n > 0 { Some("fn") } else { None };
    if let Some(s) = o {
        if s == "fn" { return 3; }
        return 1;
    }
    0
}

fn peek_opt(n: i32) -> Option<i32> {
    if n > 0 { return Some(n); }
    None
}

#[no_mangle]
pub extern "C" fn chain(n: i32) -> i32 {
    let b = peek_opt(n).is_some();
    let c = peek_opt(5).unwrap();
    let mut r = 0;
    if b { r = r + 1; }
    r + c
}

struct Ctr { n: i32 }

impl Ctr {
    fn inc(&mut self) {
        self.n = self.n + 1;
    }
    fn take(&mut self, d: i32) -> i32 {
        self.n = self.n + d;
        self.n
    }
}

#[no_mangle]
pub extern "C" fn mself(k: i32) -> i32 {
    let mut c: Ctr = Ctr { n: k };
    c.inc();
    c.inc();
    let a = c.take(2);
    let b = c.take(3);
    a + b + c.n
}

#[no_mangle]
pub extern "C" fn ascii(n: i32) -> i32 {
    let c = n;
    let mut r = 0;
    if c.is_ascii_digit() { r = r + 1; }
    if c.is_ascii_alphabetic() { r = r + 10; }
    if c.is_ascii_alphanumeric() { r = r + 100; }
    if c.is_ascii() { r = r + 1000; }
    let ch = c as char;
    if ch.is_ascii_uppercase() { r = r + 10000; }
    r
}

#[no_mangle]
pub extern "C" fn fmt1(n: i32) -> i32 {
    let name: String = "world";
    let s: String = format!("hello {name}!");
    if s == "hello world!" { return 7; }
    let t: String = format!("a{}b{}c", name, "X");
    if t == "aworldbXc" { return 9; }
    n + 0
}

#[no_mangle]
pub extern "C" fn ifl(n: i32) -> i32 {
    if let Some(v) = peek_opt(n) {
        return v + 1;
    }
    0
}

#[no_mangle]
pub extern "C" fn sslice(lo: i32, hi: i32) -> i32 {
    let s: String = "helloworld";
    let t: String = s[lo..hi];
    match t { "hello" => 1, "world" => 2, _ => 3 }
}

#[no_mangle]
pub extern "C" fn tupm(n: i32) -> i32 {
    match (peek_opt(n), peek_opt(2)) {
        (Some(1), Some(2)) => 10,
        (Some(5), _) => 20,
        (None, _) => 30,
        _ => 40
    }
}

struct RP { x: i32, y: i32 }

fn getx(p: &RP) -> i32 {
    return p.x;
}

#[no_mangle]
pub extern "C" fn refp(n: i32) -> i32 {
    let p: RP = RP { x: n, y: 0 };
    return getx(&p);
}

fn isfn(s: &str) -> i32 {
    if s == "fn" { return 1; }
    return 0;
}

#[no_mangle]
pub extern "C" fn refs(n: i32) -> i32 {
    let mut s: String = "no";
    if n > 0 { s = "fn"; }
    let mut r = isfn(&s) * 10;
    r = r + isfn("fn");
    return r;
}

#[no_mangle]
pub extern "C" fn cpay(on: i32) -> i32 {
    let mut m: Mode = Mode::Off;
    if on != 0 {
        m = Mode::On(Flag::Yes);
    } else {
        m = Mode::On(Flag::No);
    }
    let r = match m {
        Mode::On(f) => 10 + f,
        Mode::Off => 0,
        _ => 7
    };
    r
}

#[no_mangle]
pub extern "C" fn cpayv(fsel: i32) -> i32 {
    let mut f: Flag = Flag::No;
    if fsel != 0 {
        f = Flag::Yes;
    }
    let m: Mode = Mode::On(f);
    match m {
        Mode::On(g) => { return 20 + g; }
        Mode::Off => {}
        _ => {}
    }
    99
}

#[no_mangle]
pub extern "C" fn cbad() -> i32 {
    let mut m: Mode = Mode::Off;
    m = Mode::Off;
    match m {
        Mode::Off => { 5 }
        _ => { 6 }
    }
}

#[no_mangle]
pub extern "C" fn sfld(a: i32) -> i32 {
    let mut r: Rec = Rec { k: Kind::A, name: "fn", v: 5 };
    let mut r2: Rec = Rec { k: Kind::A, name: "no", v: 7 };
    if a > 0 { r2.name = "fn"; }
    if a > 1 { r2.v = 5; }
    if r == r2 { return 6; }
    if r.name == r2.name { return 1; }
    if r.name == "fn" { if r2.name != "fn" { return 2; } }
    let t: String = r.name;
    if t != "fn" { return 3; }
    0
}

#[no_mangle]
pub extern "C" fn slen(n: i32) -> i32 {
    let s: String = "hello";
    if n > 0 { return s.len(); }
    1
}

fn greet(n: i32) -> String {
    if n > 0 { return "hi"; }
    "yo"
}

fn ident(s: String) -> String {
    s
}

#[no_mangle]
pub extern "C" fn sret(n: i32) -> i32 {
    let a: String = greet(n);
    let b: String = greet(0);
    let c: String = ident(a);
    if b == "yo" {
        if c == "hi" { return 1; }
    }
    0
}

fn mkrec(v: i32) -> Rec {
    Rec { k: Kind::B, name: "fn", v: v }
}

impl RP {
    fn sum(&self) -> i32 { self.x + self.y }
    fn scale(&self, d: i32) -> i32 { self.sum() + d }
}

impl RP {
    fn moved(&self, dx: i32) -> RP { RP { x: self.x + dx, y: self.y } }
    fn name(&self) -> String { "rp" }
}

#[no_mangle]
pub extern "C" fn meth(n: i32) -> i32 {
    let p: RP = RP { x: n, y: 2 };
    p.sum() * 10 + p.scale(1)
}

#[no_mangle]
pub extern "C" fn meth2(n: i32) -> i32 {
    let p: RP = RP { x: n, y: 1 };
    let q: RP = p.moved(3);
    q.x * 10 + q.y
}

#[no_mangle]
pub extern "C" fn methstr(n: i32) -> i32 {
    let p: RP = RP { x: n, y: 0 };
    let s: String = p.name();
    if s == "rp" { return 5; }
    0
}

impl Col {
    fn is_red(&self) -> bool { self == Col::R }
}

#[no_mangle]
pub extern "C" fn emeth(n: i32) -> i32 {
    let mut c: Col = Col::R;
    if n > 0 { c = Col::G; }
    if c.is_red() { return 9; }
    0
}

#[no_mangle]
pub extern "C" fn optn(n: i32) -> i32 {
    let o: Option<i32> = None;
    match o {
        Some(x) => { return x; }
        None => { return 7; }
        _ => {}
    }
    0
}

#[no_mangle]
pub extern "C" fn optu(n: i32) -> i32 {
    let o: Option<i32> = div(n, 2);
    o.unwrap() + o.expect("x")
}

#[no_mangle]
pub extern "C" fn optv(a: i32, b: i32) -> i32 {
    let o: Option<i32> = div(a, b);
    let mut r = 0;
    if o.is_some() { r += 1; }
    if matches!(o, Some(_)) { r += 5; }
    if let Some(x) = o { r += x; }
    r += o.unwrap_or(0);
    match o {
        Some(y) => { r += y * 2; }
        None => { r += 100; }
        _ => {}
    }
    r
}

#[no_mangle]
pub extern "C" fn vgf(n: i32) -> i32 {
    let mut v: Vec<f64> = Vec::new();
    let mut i = 0;
    while i < n { v.push(i as f64 * 0.5); i += 1; }
    (v[n - 1] * 10.0) as i32
}

#[no_mangle]
pub extern "C" fn vgrow(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut i = 0;
    while i < n { v.push(i + 1); i += 1; }
    let mut s = 0;
    for j in 0..v.len() { s += v[j]; }
    s
}

#[no_mangle]
pub extern "C" fn vgs(n: i32) -> i32 {
    let mut v: Vec<String> = Vec::new();
    let mut i = 0;
    while i < n { v.push("x"); i += 1; }
    v.len()
}

#[no_mangle]
pub extern "C" fn vclear(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(4);
    v.push(n);
    v.clear();
    let mut b: Bag = Bag { n: 1, xs: Vec<i32>::with_cap(2) };
    b.xs.push(n);
    b.xs.clear();
    if v.is_empty() { if b.xs.is_empty() { return 1; } }
    0
}

struct SBag { n: i32, ss: Vec<String> }

#[no_mangle]
pub extern "C" fn svfield(k: i32) -> i32 {
    let mut b: SBag = SBag { n: k, ss: Vec<String>::with_cap(4) };
    b.ss.push("fn");
    b.ss.push("no");
    if k > 0 { b.ss[1] = "fn"; }
    let mut r = 0;
    if b.ss.len() == 2 { r += 1; }
    if b.ss[0] == "fn" { r += 2; }
    if b.ss[1] == "fn" { r += 4; }
    let s: String = b.ss[0];
    if s == "fn" { r += 8; }
    r
}

#[no_mangle]
pub extern "C" fn mfld(k: i32) -> i32 {
    let mut r: Rec = Rec { k: Kind::A, name: "fn", v: 0 };
    if k > 0 { r.k = Kind::B; }
    match r.k {
        Kind::B => { return 7; }
        _ => {}
    }
    3
}

#[no_mangle]
pub extern "C" fn mfld2(k: i32) -> i32 {
    let mut r: Rec = Rec { k: Kind::A, name: "fn", v: 0 };
    if k > 0 { r.k = Kind::B; }
    let x = match r.k {
        Kind::B => 10,
        _ => 20
    };
    x
}

enum WS { Go, Stop }

#[no_mangle]
pub extern "C" fn wlet(n: i32) -> i32 {
    let mut s: WS = WS::Go;
    let mut i = 0;
    while let WS::Go = s {
        i = i + 1;
        if i >= n { s = WS::Stop; }
    }
    i
}

fn mkv2(n: i32) -> Result<Vec<i32>, i32> {
    if n < 0 { return Err(2); }
    let mut v: Vec<i32> = Vec::new();
    let mut i = 0;
    while i < n { v.push(i + 1); i += 1; }
    Ok(v)
}

#[no_mangle]
pub extern "C" fn rvec(n: i32) -> Result<i32, i32> {
    let v: Vec<i32> = mkv2(n)?;
    let mut s = 0;
    for i in 0..v.len() { s += v[i]; }
    Ok(s)
}

fn ms(n: i32) -> Result<String, i32> {
    if n < 0 { return Err(3); }
    Ok("hi")
}

#[no_mangle]
pub extern "C" fn rstr(n: i32) -> Result<i32, i32> {
    let s: String = ms(n)?;
    if s == "hi" { return Ok(1); }
    Ok(0)
}

fn mmk(n: i32) -> Result<RP, i32> {
    if n < 0 { return Err(4); }
    Ok(RP { x: n, y: 1 })
}

#[no_mangle]
pub extern "C" fn rnamed(n: i32) -> Result<i32, i32> {
    let p: RP = mmk(n)?;
    Ok(p.x + p.y)
}

fn divr(a: i32, b: i32) -> Result<i32, i32> {
    if b == 0 { return Err(1); }
    Ok(a / b)
}

fn res2(a: i32, b: i32) -> Result<i32, i32> {
    let d = divr(a, b)?;
    Ok(d + 1)
}

#[no_mangle]
pub extern "C" fn rtest(a: i32, b: i32) -> Result<i32, i32> {
    res2(a, b)
}

#[no_mangle]
pub extern "C" fn restup(n: i32) -> Result<(i32, i64), i32> {
    if n < 0 { return Err(5); }
    Ok((n, n as i64 + 100))
}

fn tr2(n: i32) -> Result<(i32, i64), i32> {
    if n < 0 { return Err(9); }
    Ok((n, n as i64 + 100))
}

#[no_mangle]
pub extern "C" fn usetup(n: i32) -> Result<i32, i32> {
    let (a, b) = tr2(n)?;
    Ok(a + b as i32)
}

#[no_mangle]
pub extern "C" fn cblock(n: i32) -> i32 {
    let o: Option<i32> = Some(n);
    let a = o.map(|x| { x + 1 }).unwrap_or(0);
    let b = o.unwrap_or_else(|| { 5 });
    a + b
}

#[no_mangle]
pub extern "C" fn tos(n: i32) -> i32 {
    let s: String = "fn";
    let t: String = s.to_string();
    let u: String = s.as_str();
    let mut v: Vec<String> = Vec::new();
    v.push(s.to_string());
    let mut r = 0;
    if t == "fn" { r += 1; }
    if u == "fn" { r += 4; }
    if v[0] == "fn" { r += 2; }
    r + n
}

fn pair(n: i32) -> (i32, i32) {
    (n, n + 1)
}

fn pair2(n: i32) -> (i32, i32) {
    if n > 0 { return (n, 0); }
    (0, n)
}

fn passthru_t(n: i32) -> (i32, i32) {
    return pair(n);
}

#[no_mangle]
pub extern "C" fn tup(n: i32) -> i32 {
    let (a, b) = passthru_t(n);
    let (c, d) = (a + b, b);
    a + b * 10 + c + d * 100
}

#[no_mangle]
pub extern "C" fn tup2(n: i32) -> i32 {
    let (a, b) = pair2(n);
    a + b
}

struct Bag { n: i32, xs: Vec<i32> }

#[no_mangle]
pub extern "C" fn vfield(k: i32) -> i32 {
    let mut b: Bag = Bag { n: k, xs: Vec<i32>::with_cap(4) };
    b.xs.push(10);
    b.xs.push(k);
    b.xs[0] += 5;
    let mut r = b.n;
    if b.xs.len() == 2 { r += 1; }
    if !b.xs.is_empty() { r += 2; }
    r + b.xs[0] + b.xs[1]
}

#[no_mangle]
pub extern "C" fn vfarg(k: i32) -> i32 {
    let mut b: Bag = Bag { n: 0, xs: Vec<i32>::with_cap(3) };
    b.xs.push(k);
    b.xs.push(2);
    vsum2(b.xs)
}

fn mksv(n: i32) -> Vec<String> {
    let mut v: Vec<String> = Vec<String>::with_cap(n);
    v.push("fn");
    v.push("no");
    v
}

#[no_mangle]
pub extern "C" fn vsret(n: i32) -> i32 {
    let v: Vec<String> = mksv(n);
    let mut r = 0;
    if v.len() == 2 { r = r + 1; }
    if v[0] == "fn" { r = r + 2; }
    r
}

#[no_mangle]
pub extern "C" fn iflet(k: i32) -> i32 {
    let mut c: Col = Col::R;
    if k == 2 { c = Col::B; }
    if let Col::B = c { return 5; }
    if let Col::R = c { return 6; } else { return 7; }
    0
}

#[no_mangle]
pub extern "C" fn ifletp(n: i32) -> i32 {
    let mut e: ER = ER::A;
    if n > 0 { e = ER::B(n); }
    if let ER::B(v) = e { return 10 + v; }
    0
}

#[no_mangle]
pub extern "C" fn mtch(k: i32) -> i32 {
    let mut c: Col = Col::R;
    if k == 1 { c = Col::G; }
    if k == 2 { c = Col::B; }
    let mut r = 0;
    if matches!(c, Col::G | Col::B) { r += 1; }
    if matches!(c, Col::R) { r += 2; }
    r
}

#[no_mangle]
pub extern "C" fn mtchp(n: i32) -> i32 {
    let mut e: ER = ER::A;
    if n > 0 { e = ER::B(n); }
    if matches!(e, ER::B(_)) { return 3; }
    0
}

#[no_mangle]
pub extern "C" fn clon(n: i32) -> i32 {
    let s: String = "fn";
    let t: String = s.clone();
    let a = n.clone();
    let mut v: Vec<String> = Vec<String>::with_cap(2);
    v.push(s.clone());
    let mut r = 0;
    if t == "fn" { r += 1; }
    if v[0] == "fn" { r += 2; }
    let mut rec: Rec = Rec { k: Kind::A, name: "x", v: 0 };
    rec.name = s.clone();
    if rec.name == "fn" { r += 4; }
    r + a
}

#[no_mangle]
pub extern "C" fn clon2(k: i32) -> i32 {
    let mut c: Col = Col::R;
    if k == 1 { c = Col::B; }
    let d: Col = c.clone();
    let r: Rec = Rec { k: Kind::A, name: "fn", v: 3 };
    let r2: Rec = r.clone();
    let mut x = 0;
    if d == Col::B { x += 1; }
    if r2.name == "fn" { x += 2; }
    x
}

struct MB { msg: String }

struct Names { items: Vec<String> }

impl Names {
    fn names(&self) -> &[String] { &self.items }
}

#[no_mangle]
pub extern "C" fn slicen(n: i32) -> i32 {
    let mut p: Names = Names { items: Vec::new() };
    p.items.push("a");
    p.items.push("b");
    let v: Vec<String> = p.names();
    v.len() + n
}

fn slice_sum(xs: &[i32]) -> i32 {
    let mut s = 0;
    for i in 0..xs.len() { s += xs[i]; }
    s
}

#[no_mangle]
pub extern "C" fn sparam2(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(2);
    slice_sum(&v)
}

fn helper(x: i32) -> i32 { x + 1 }

#[no_mangle]
pub extern "C" fn cpath(n: i32) -> i32 {
    let c: crate::Col = crate::Col::R;
    if n > 0 { return crate::helper(n); }
    match c {
        crate::Col::R => 1,
        _ => 0
    }
}

#[no_mangle]
pub extern "C" fn strfld(n: i32) -> i32 {
    let s: String = "fn";
    let m: MB = MB { msg: s.to_string() };
    let m2: MB = MB { msg: "ab".to_string() };
    let mut r = 0;
    if m.msg == "fn" { r += 1; }
    if m.msg.to_string() == "fn" { r += 2; }
    if m2.msg == "ab" { r += 4; }
    r + n
}

#[no_mangle]
pub extern "C" fn misc(n: i32) -> i32 {
    let s: String = String::from("ab");
    let t: String = String::new();
    let mut v: Vec<i32> = Vec<i32>::with_capacity(2);
    v.push(n);
    let mut r = 0;
    if s == "ab" { r += 1; }
    if t.is_empty() { r += 2; }
    if v.len() == 1 { r += 4; }
    r
}

#[no_mangle]
pub extern "C" fn ifle(k: i32) -> i32 {
    let mut c: Col = Col::R;
    if k == 2 { c = Col::B; }
    if let Col::B = c { return 1; } else if k == 2 { return 2; } else { return 3; }
    0
}

#[no_mangle]
pub extern "C" fn litstr(n: i32) -> i32 {
    let s: String = "fn".to_string();
    if s == "fn" { return n + 1; }
    0
}

const P1: i32 = 1;
const P2: i32 = 2;

fn ph(n: i32) -> i32 {
    match n {
        0 => 10,
        P1 => 20,
        P2 | 3 => 30,
        _ => 99
    }
}

#[no_mangle]
pub extern "C" fn imatch(n: i32) -> i32 {
    ph(n)
}

#[no_mangle]
pub extern "C" fn imatch2(n: i32) -> i32 {
    let mut r = 0;
    match n {
        0 => { r = 1; }
        _ => { r = 2; }
    }
    r
}

#[no_mangle]
pub extern "C" fn rstru(n: i32) -> i32 {
    let r: Rec = mkrec(n);
    if r.name == "fn" { if r.k == Kind::B { return r.v + 1; } }
    0
}

#[no_mangle]
pub extern "C" fn sassign(n: i32) -> i32 {
    let mut s: String = "no";
    s = greet(n);
    if s == "hi" { return 1; }
    0
}

#[no_mangle]
pub extern "C" fn empty(n: i32) -> i32 {
    let s: String = "";
    let mut v: Vec<i32> = Vec<i32>::with_cap(2);
    let mut r = 0;
    if s.is_empty() { r = r + 1; }
    if v.is_empty() { r = r + 2; }
    v.push(n);
    if !v.is_empty() { r = r + 4; }
    r
}

#[no_mangle]
pub extern "C" fn shortc(n: i32) -> i32 {
    if n != 0 && (10 / n) > 0 { return 1; }
    0
}

#[no_mangle]
pub extern "C" fn shortc2(n: i32) -> i32 {
    if n == 0 || (10 / n) > 0 { return 1; }
    0
}

#[no_mangle]
pub extern "C" fn sfldlen(n: i32) -> i32 {
    let r: Rec = Rec { k: Kind::A, name: "hello", v: n };
    let mut x = 0;
    if r.name.len() == 5 { x += 1; }
    if !r.name.is_empty() { x += 2; }
    x
}

fn sname(r: Rec) -> i32 {
    if r.name == "fn" { return r.v + 100; }
    0
}

#[no_mangle]
pub extern "C" fn sparam(n: i32) -> i32 {
    let r: Rec = Rec { k: Kind::A, name: "fn", v: n };
    sname(r) * 2
}

#[no_mangle]
pub extern "C" fn ecmp(k: i32) -> i32 {
    let mut c: Col = Col::R;
    if k == 1 { c = Col::G; }
    if c == Col::G { return 10; }
    if Col::R == c { return 20; }
    0
}

#[no_mangle]
pub extern "C" fn efld(a: i32) -> i32 {
    let mut r: Rec = Rec { k: Kind::A, name: "fn", v: 0 };
    if a > 0 { r.k = Kind::B; }
    if r.k == Kind::B { return 7; }
    if Kind::A == r.k { return 8; }
    0
}

#[no_mangle]
pub extern "C" fn dref(n: i32) -> i32 {
    let x = &n;
    if *x > 5 { return 3; }
    0
}

#[no_mangle]
pub extern "C" fn cassign(n: i32) -> i32 {
    let mut a = n;
    a += 5;
    a *= 2;
    a -= 1;
    a >>= 1;
    a |= 8;
    a &= 255;
    a ^= 1;
    a /= 2;
    a %= 100;
    a
}

#[no_mangle]
pub extern "C" fn cfield(n: i32) -> i32 {
    let mut r: Rec = Rec { k: Kind::A, name: "fn", v: n };
    r.v += 3;
    r.v *= 2;
    r.v
}

#[no_mangle]
pub extern "C" fn cidx(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(2);
    v.push(n);
    v[0] += 4;
    v[0] *= 2;
    v[0]
}

#[no_mangle]
pub extern "C" fn vstr(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(4);
    v.push("fn");
    v.push("no");
    if n > 0 { v[1] = "fn"; }
    let mut r = 0;
    for i in 0..2 { if v[i] == "fn" { r = r + 1; } }
    let s: String = v[0];
    if s == "fn" { r = r + 10; }
    r
}

struct Ret { x: i32, y: i32 }

fn mk(x: i32) -> Ret {
    Ret { x: x, y: x + 1 }
}

fn fwd(n: i32) -> Ret {
    return mk(n);
}

fn bump(r: Ret, d: i32) -> Ret {
    Ret { x: r.x + d, y: r.y + d }
}

#[no_mangle]
pub extern "C" fn rret(n: i32) -> i32 {
    let a: Ret = fwd(n);
    let b: Ret = bump(a, 1);
    a.x + a.y + b.x + b.y
}

fn mkv(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec<i32>::with_cap(n);
    let mut i = 0;
    while i < n {
        v.push(i + 1);
        i = i + 1;
    }
    v
}

fn vsum2(v: Vec<i32>) -> i32 {
    let n = v.len();
    let mut s = 0;
    let mut i = 0;
    while i < n { s = s + v[i]; i = i + 1; }
    s
}

#[no_mangle]
pub extern "C" fn vret(n: i32) -> i32 {
    let v: Vec<i32> = mkv(n);
    let w: Vec<i32> = mkv(2);
    vsum2(v) + vsum2(w)
}

enum ER { A, B(i32) }

fn mer(k: i32) -> ER {
    if k > 0 { return ER::B(k); }
    ER::A
}

#[no_mangle]
pub extern "C" fn eret(k: i32) -> i32 {
    let e: ER = mer(k);
    match e {
        ER::A => 5,
        ER::B(v) => 10 + v,
        _ => 0
    }
}

struct CItem { id: i32, name: String }

#[no_mangle]
pub extern "C" fn vcn(n: i32) -> i32 {
    let mut v: Vec<CItem> = Vec<CItem>::with_cap(4);
    v.push(CItem { id: 1, name: "aa" });
    v.push(CItem { id: n, name: "bb" });
    let a: CItem = v[0];
    let b: CItem = v[1];
    a.id + b.id + v.len()
}

enum CElem { CA, CB(i32) }

#[no_mangle]
pub extern "C" fn vecn(n: i32) -> i32 {
    let mut v: Vec<CElem> = Vec::new();
    v.push(CElem::CA);
    v.push(CElem::CB(n));
    let e: CElem = v[1];
    match e {
        CElem::CA => 1,
        CElem::CB(x) => 10 + x,
        _ => 0
    }
}

struct CBag { xs: Vec<CElem>, tag: i32 }

#[no_mangle]
pub extern "C" fn vcf(k: i32) -> i32 {
    let mut b: CBag = CBag { xs: Vec<CElem>::with_cap(4), tag: 3 };
    b.xs.push(CElem::CB(k));
    b.xs.push(CElem::CA);
    let e: CElem = b.xs[0];
    b.xs.len() + b.tag + match e {
        CElem::CA => 1,
        CElem::CB(x) => x,
        _ => 0
    }
}

fn celemsum(v: Vec<CElem>) -> i32 {
    let a: CElem = v[0];
    let b: CElem = v[1];
    let x = match a { CElem::CA => 1, CElem::CB(y) => y, _ => 0 };
    let z = match b { CElem::CA => 1, CElem::CB(y) => y, _ => 0 };
    x + z
}

#[no_mangle]
pub extern "C" fn vprm(n: i32) -> i32 {
    let mut v: Vec<CElem> = Vec<CElem>::with_cap(2);
    v.push(CElem::CB(n));
    v.push(CElem::CB(2));
    celemsum(v)
}

fn makec(n: i32) -> Vec<CElem> {
    let mut v: Vec<CElem> = Vec<CElem>::with_cap(1);
    v.push(CElem::CB(n));
    v
}

fn optname(k: i32) -> Option<String> {
    if k > 0 { return Some("fn"); }
    None
}

#[no_mangle]
pub extern "C" fn opts(k: i32) -> i32 {
    let o: Option<String> = optname(k);
    if let Some(s) = o {
        if s == "fn" { return 7; }
        return 1;
    }
    0
}

#[no_mangle]
pub extern "C" fn optl(n: i32) -> i32 {
    let a: Option<String> = Some("no");
    let b: Option<String> = None;
    let mut r = 0;
    if a.is_some() { r = r + 1; }
    if b.is_none() { r = r + 10; }
    if let Some(s) = a {
        if s == "no" { r = r + 100; }
    }
    r + n
}

enum STe { SNo, SYes(String) }

fn mkste(n: i32) -> STe {
    if n > 0 { return STe::SYes("fn"); }
    STe::SNo
}

#[no_mangle]
pub extern "C" fn est(n: i32) -> i32 {
    let e: STe = mkste(n);
    match e {
        STe::SYes(s) => if s == "fn" { 7 } else { 1 },
        STe::SNo => 0,
        _ => 5
    }
}

#[no_mangle]
pub extern "C" fn vretc(n: i32) -> i32 {
    let v: Vec<CElem> = makec(n);
    let e: CElem = v[0];
    match e {
        CElem::CA => 1,
        CElem::CB(x) => 10 + x,
        _ => 0
    }
}

#[no_mangle]
pub extern "C" fn tupsc(a: i32, b: i32) -> i32 {
    match (a, b) {
        (1, 2) => 10,
        (3, _) => 20,
        (_, 4) => 30,
        _ => 40,
    }
}

fn optn2(n: i32) -> Option<i32> {
    if n > 0 { Some(n) } else { None }
}

struct PA { a: i32, b: i32 }

#[no_mangle]
pub extern "C" fn iteran(n: i32) -> i32 {
    let mut v: Vec<PA> = Vec<PA>::with_cap(4);
    v.push(PA { a: 1, b: 2 });
    v.push(PA { a: 3, b: 4 });
    let a = v.iter().any(|p| p.a == 3);
    let b = v.iter().all(|p| p.b > 0);
    let c = v.iter().any(|p| p.a == 9);
    (if a { 100 } else { 0 }) + (if b { 10 } else { 0 }) + (if c { 1 } else { 0 }) + n
}

struct PF { a: i32, b: i32 }

#[no_mangle]
pub extern "C" fn iterfn(n: i32) -> i32 {
    let mut v: Vec<PF> = Vec<PF>::with_cap(4);
    v.push(PF { a: 1, b: 0 });
    v.push(PF { a: 2, b: 0 });
    v.push(PF { a: 3, b: 0 });
    v.iter().filter(|p| p.a > 1).count() + n
}

#[no_mangle]
pub extern "C" fn itinto(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(3);
    v.push(5);
    v.push(6);
    v.into_iter().count() + n
}

#[no_mangle]
pub extern "C" fn iterf(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(6);
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    v.iter().filter(|x| x > 2).count() + n
}

#[no_mangle]
pub extern "C" fn itera(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(4);
    v.push(2);
    v.push(4);
    v.push(6);
    let a = v.iter().any(|x| x == 4);
    let b = v.iter().all(|x| x > 0);
    let c = v.iter().count();
    let a2 = v.iter().any(|x| x == 5);
    (if a { 1 } else { 0 }) * 1000 + (if a2 { 1 } else { 0 }) * 100 + (if b { 10 } else { 0 }) + c + n
}

#[no_mangle]
pub extern "C" fn mcolls(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(2);
    v.push("a");
    v.push("b");
    let w: Vec<String> = v.iter().map(|s| s.clone()).collect();
    let mut r = w.len() * 10;
    if w[0] == "a" { r += 1; }
    if w[1] == "b" { r += 2; }
    r + n
}

#[no_mangle]
pub extern "C" fn mcoll(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(4);
    v.push(1);
    v.push(2);
    v.push(3);
    let w: Vec<i32> = v.iter().map(|x| x * 2).collect();
    w[0] + w[1] + w[2] + n
}

struct SU { a: i32, b: i32 }

#[no_mangle]
pub extern "C" fn supd(n: i32) -> i32 {
    let x: SU = SU { a: 1, b: 2 };
    let y: SU = SU { a: 9, ..x };
    y.a * 10 + y.b + n
}

enum VY { A, B }

#[no_mangle]
pub extern "C" fn vtup(n: i32) -> i32 {
    let mut v: Vec<(String, VY)> = Vec::new();
    v.push(("a", VY::A));
    v.push(("b", VY::B));
    let mut r = 0;
    if v.iter().any(|(s, _)| s == "b") { r += 1; }
    if v.iter().any(|(s, _)| s == "z") { r += 100; }
    r + n
}

enum XCE { A, B }
struct XMC { x: i32 }

fn xaddstr(v: &mut Vec<String>) { v.push("z"); }
fn xincm(m: &mut XMC) { m.x += 1; }
fn xpair(n: i32) -> Option<(i32, i32)> {
    if n > 0 { return Some((n, n + 1)); }
    return None;
}

#[no_mangle]
pub extern "C" fn iftup(n: i32) -> i32 {
    if let Some((a, b)) = xpair(n) { return a * 10 + b; }
    n * 0
}

#[no_mangle]
pub extern "C" fn gifstr(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(2);
    v.push("ok");
    if let Some(s) = v.get(n) { if s == "ok" { return 1; } }
    0
}

#[no_mangle]
pub extern "C" fn forenum(n: i32) -> i32 {
    let mut v: Vec<XCE> = Vec<XCE>::with_cap(3);
    v.push(XCE::A);
    v.push(XCE::B);
    let mut r = 0;
    for e in v.iter() { match e { XCE::A => { r += 1; } XCE::B => { r += 10; } _ => {} } }
    r + n
}

#[no_mangle]
pub extern "C" fn anyenum(n: i32) -> i32 {
    let mut v: Vec<XCE> = Vec<XCE>::with_cap(3);
    v.push(XCE::A);
    v.push(XCE::B);
    if v.iter().any(|e| matches!(e, XCE::B)) { return 1; }
    n
}

#[no_mangle]
pub extern "C" fn mutst(n: i32) -> i32 {
    let mut a: XMC = XMC { x: 5 };
    xincm(&mut a);
    a.x + n
}

#[no_mangle]
pub extern "C" fn anystr(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(2);
    v.push("x"); v.push("y");
    if v.iter().any(|s| s == "y") { return 1; } n
}

#[no_mangle]
pub extern "C" fn allstr(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(2);
    v.push("x"); v.push("y");
    if v.iter().all(|s| s != "z") { return 1; } n
}

#[no_mangle]
pub extern "C" fn getenum(n: i32) -> i32 {
    let mut v: Vec<XCE> = Vec<XCE>::with_cap(2);
    v.push(XCE::A); v.push(XCE::B);
    if let Some(XCE::B) = v.get(n) { return 1; }
    0
}

#[no_mangle]
pub extern "C" fn gue(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(2);
    v.push(3);
    v.get(n).unwrap_or_else(|| 9) + n
}

#[no_mangle]
pub extern "C" fn muts(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(2);
    v.push("a");
    xaddstr(&mut v);
    if v.len() == 2 && v[1] == "z" { return 1; }
    n
}

struct G { x: i32, y: i32 }
enum GE { A, B }
fn gget(n: i32) -> Option<i32> { if n > 0 { Some(n) } else { None } }
fn oqi(n: i32) -> Option<i32> { let x = gget(n)?; Some(x + 1) }
fn setge(e: &mut GE) { e = GE::B; }

#[no_mangle]
pub extern "C" fn wls(n: i32) -> i32 {
    let mut k = 2;
    let mut r = 0;
    while let Some(v) = gget(k) { r += v; k = k - 1; }
    r + n
}

#[no_mangle]
pub extern "C" fn oq(n: i32) -> i32 { oqi(n).unwrap_or(0) + n }

#[no_mangle]
pub extern "C" fn msom(n: i32) -> i32 {
    let o: Option<i32> = Some(3);
    if matches!(o, Some(_)) { return 1; } n
}

#[no_mangle]
pub extern "C" fn vsassign(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(2);
    v.push("a");
    v[0] = "z";
    if v[0] == "z" { return 1; } n
}

#[no_mangle]
pub extern "C" fn fec(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(3);
    v.push(1); v.push(2); v.push(3);
    let mut r = 0;
    for (i, x) in v.iter().enumerate() { if x == 2 { continue; } if x == 3 { break; } r += (i as i32) + x; }
    r + n
}

#[no_mangle]
pub extern "C" fn fcassign(n: i32) -> i32 {
    let mut g: G = G { x: 1, y: 2 };
    g.x += 5;
    g.x + g.y + n
}

#[no_mangle]
pub extern "C" fn mcollfor(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(3);
    v.push(1); v.push(2); v.push(3);
    let w: Vec<i32> = v.iter().map(|x| x + 1).collect();
    let mut r = 0;
    for x in w.iter() { r += x; }
    r + n
}

#[no_mangle]
pub extern "C" fn sumf(n: i32) -> i32 {
    let mut v: Vec<f64> = Vec<f64>::with_cap(2);
    v.push(1.5); v.push(2.5);
    let mut r = 0.0;
    for x in v.iter() { r += x; }
    (r * 10.0) as i32 + n
}

#[no_mangle]
pub extern "C" fn push64(n: i32) -> i64 {
    let mut v: Vec<i64> = Vec<i64>::with_cap(2);
    v.push(9000000000);
    v[0] + n as i64
}

#[no_mangle]
pub extern "C" fn pos1(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(4);
    v.push(5);
    v.push(7);
    v.push(9);
    if let Some(i) = v.iter().position(|x| x == 7) {
        return i * 10 + n;
    }
    -1
}

struct PosS { name: String, w: i32 }

fn posn_mks() -> Vec<PosS> {
    let mut v: Vec<PosS> = Vec<PosS>::with_cap(4);
    v.push(PosS { name: String::from("aa"), w: 11 });
    v.push(PosS { name: String::from("bb"), w: 22 });
    v
}

#[no_mangle]
pub extern "C" fn posn(n: i32) -> i32 {
    let v: Vec<PosS> = posn_mks();
    if let Some(i) = v.iter().position(|s| s.name == "bb") {
        return v[i].w + n;
    }
    -1
}

#[no_mangle]
pub extern "C" fn mutenum(n: i32) -> i32 {
    let mut e: GE = GE::A;
    setge(&mut e);
    let r = match e { GE::A => 1, GE::B => 2, _ => 3 };
    r + n
}

struct SS { k: CE9, name: String, n: i32 }
struct PS { a: i32, b: i32 }
enum CE9 { A, B }

#[no_mangle]
pub extern "C" fn oenone(n: i32) -> i32 {
    let o: Option<CE9> = None;
    if o.is_none() { return 1; } n
}

#[no_mangle]
pub extern "C" fn boolcomb(n: i32) -> i32 {
    let a = n > 0; let b = n < 10; let c = n == 99;
    if (a && b) || c { return 1; } 0
}

#[no_mangle]
pub extern "C" fn whileand(n: i32) -> i32 {
    let mut i = 0; let mut f = true; let mut r = 0;
    while i < 4 && f { r += i; i = i + 1; if i == 3 { f = false; } }
    r + n
}

#[no_mangle]
pub extern "C" fn castmix(n: i32) -> i32 {
    let x: i32 = 5;
    let f: f64 = x as f64;
    (f * 2.5) as i32 + n
}

#[no_mangle]
pub extern "C" fn modbit(n: i32) -> i32 {
    let a = 7; let b = 3;
    (a % b) + (a & b) + n
}

#[no_mangle]
pub extern "C" fn structenum(n: i32) -> i32 {
    let mut s: SS = SS { k: CE9::A, name: "x", n: 1 };
    s.k = CE9::B;
    let r = match s.k { CE9::A => 1, CE9::B => 2, _ => 3 };
    r + n
}

#[no_mangle]
pub extern "C" fn optfmap(n: i32) -> i32 {
    let o: Option<f64> = Some(1.5);
    (o.map(|x| x * 2.0).unwrap_or(0.0) * 10.0) as i32 + n
}

#[no_mangle]
pub extern "C" fn vecpushwhile(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(2);
    let mut i = 0;
    while i < 3 { v.push(i * 2); i = i + 1; }
    v[0] + v[2] + n
}

#[no_mangle]
pub extern "C" fn strfieldassign(n: i32) -> i32 {
    let mut s: SS = SS { k: CE9::A, name: "x", n: 1 };
    s.name = "zz";
    if s.name == "zz" { return 1; } n
}

#[no_mangle]
pub extern "C" fn forfieldcompound(n: i32) -> i32 {
    let mut v: Vec<PS> = Vec<PS>::with_cap(2);
    v.push(PS { a: 1, b: 2 }); v.push(PS { a: 3, b: 4 });
    let mut total = 0;
    for p in v.iter() { total += p.a; }
    total + n
}

struct FF { x: f64, n: i32 }

#[no_mangle]
pub extern "C" fn otv(n: i32) -> i32 {
    let o: Option<(i32, i32)> = Some((3, 4));
    if let Some((a, b)) = o { return a * 10 + b; }
    0
}

#[no_mangle]
pub extern "C" fn otvn(n: i32) -> i32 {
    let o: Option<(i32, i32)> = None;
    if let Some((a, b)) = o { return a * 10 + b; }
    7
}

#[no_mangle]
pub extern "C" fn lf64(n: i32) -> i32 {
    let mut v: Vec<f64> = Vec<f64>::with_cap(2);
    v.push(1.5); v.push(2.5);
    (v.last().unwrap_or(0.0) * 10.0) as i32 + n
}

#[no_mangle]
pub extern "C" fn lfi64(n: i32) -> i64 {
    let mut v: Vec<i64> = Vec<i64>::with_cap(2);
    v.push(6); v.push(7);
    v.first().unwrap_or(0) + n as i64
}

#[no_mangle]
pub extern "C" fn optmapis(n: i32) -> i32 {
    let o: Option<i32> = Some(3);
    if o.map(|x| x + 1).is_some() { return 1; } n
}

#[no_mangle]
pub extern "C" fn loopbrk(n: i32) -> i32 {
    let mut i = 0; let mut r = 0;
    loop { if i == 3 { break; } r += i; i = i + 1; }
    r + n
}

#[no_mangle]
pub extern "C" fn structf(n: i32) -> i32 {
    let f: FF = FF { x: 2.5, n: 1 };
    (f.x * 10.0) as i32 + f.n + n
}

#[no_mangle]
pub extern "C" fn strvar(n: i32) -> i32 {
    let a: String = "ab";
    let b: String = "ab";
    if a == b { return 1; } n
}

#[no_mangle]
pub extern "C" fn forrange(n: i32) -> i32 {
    let mut r = 0;
    for i in 0..5 { r += i; }
    r + n
}

#[no_mangle]
pub extern "C" fn optmapelse(n: i32) -> i32 {
    let o: Option<i32> = Some(4);
    o.map(|x| x * 2).unwrap_or_else(|| 5) + n
}

struct PP { a: i32, b: i32 }
struct GV { xs: Vec<PP>, n: i32 }

#[no_mangle]
pub extern "C" fn lf(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(3);
    v.push(3); v.push(7);
    let a = v.last().unwrap_or(9);
    let b = v.first().unwrap_or(9);
    let mut w: Vec<i32> = Vec<i32>::with_cap(2);
    let c = w.last().unwrap_or(9);
    let d = if v.last().is_some() { 1 } else { 0 };
    a * 1000 + b * 100 + c * 10 + d + n
}

#[no_mangle]
pub extern "C" fn lastunw(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(2);
    v.push(3); v.push(8);
    v.last().unwrap() + n
}

#[no_mangle]
pub extern "C" fn vsf(n: i32) -> i32 {
    let mut v: Vec<f64> = Vec<f64>::with_cap(2);
    v.push(1.0); v.push(1.0);
    v[0] = 2.5;
    (v[0] * 10.0) as i32 + n
}

#[no_mangle]
pub extern "C" fn vsi(n: i32) -> i64 {
    let mut v: Vec<i64> = Vec<i64>::with_cap(2);
    v.push(1); v.push(1);
    v[0] = 9000000000;
    v[0] + n as i64
}

#[no_mangle]
pub extern "C" fn ofis(n: i32) -> i32 {
    let o: Option<f64> = Some(1.0);
    if o.is_some() { return 1; } n
}

#[no_mangle]
pub extern "C" fn svstruct(n: i32) -> i32 {
    let mut g: GV = GV { xs: Vec<PP>::with_cap(2), n: 1 };
    g.xs.push(PP { a: 10, b: 0 });
    g.xs.push(PP { a: 20, b: 0 });
    let p: PP = g.xs[1];
    p.a + g.xs.len() + n
}

#[no_mangle]
pub extern "C" fn forbrkrange(n: i32) -> i32 {
    let mut r = 0;
    for i in 0..10 { if i == 3 { break; } r += i; }
    r + n
}

#[no_mangle]
pub extern "C" fn optstriflet(n: i32) -> i32 {
    let o: Option<String> = Some("ab");
    if let Some(s) = o { if s == "ab" { return 1; } }
    n
}

#[no_mangle]
pub extern "C" fn firstunw(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(2);
    v.push(6); v.push(8);
    v.first().unwrap() + n
}

#[no_mangle]
pub extern "C" fn oexp64(n: i32) -> i64 {
    let o: Option<i64> = Some(9000000000);
    o.expect("x") + n as i64
}

enum QE { A, B }
enum RE { A, B }
struct QR { big: i64, s: String }
fn qget(n: i32) -> Option<i64> { if n > 0 { Some(n as i64) } else { None } }
fn mkqr(n: i32) -> QR { QR { big: 7000000000, s: "ok" } }

#[no_mangle]
pub extern "C" fn gif64(n: i32) -> i64 {
    let mut v: Vec<i64> = Vec<i64>::with_cap(2);
    v.push(11);
    if let Some(x) = v.get(n) { return x; }
    0
}

#[no_mangle]
pub extern "C" fn giff(n: i32) -> i32 {
    let mut v: Vec<f64> = Vec<f64>::with_cap(2);
    v.push(1.5);
    if let Some(x) = v.get(n) { return (x * 10.0) as i32; }
    0
}

#[no_mangle]
pub extern "C" fn mslit(n: i32) -> i32 {
    let o: Option<i32> = Some(5);
    if matches!(o, Some(5)) { return 1; } n
}

#[no_mangle]
pub extern "C" fn forbstr(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(3);
    v.push("a"); v.push("b"); v.push("c");
    let mut r = 0;
    for s in v.iter() { if s == "b" { break; } r += 1; }
    r + n
}

#[no_mangle]
pub extern "C" fn structri64(n: i32) -> i64 {
    let q: QR = mkqr(n);
    let r = q.s == "ok";
    let add = if r { 1 } else { 0 };
    q.big + (add as i64)
}

#[no_mangle]
pub extern "C" fn wlc(n: i32) -> i64 {
    if let Some(x) = qget(n) { return x; }
    0
}

#[no_mangle]
pub extern "C" fn omsnone(n: i32) -> i32 {
    let o: Option<RE> = None;
    let r = match o { Some(x) => { let q = match x { RE::A => 1, RE::B => 2, _ => 3 }; q }, None => 9 };
    r + n
}

#[no_mangle]
pub extern "C" fn strneq(n: i32) -> i32 {
    let s: String = "ab";
    if s != "x" { return 1; } n
}

#[no_mangle]
pub extern "C" fn eforbrk(n: i32) -> i32 {
    let mut v: Vec<RE> = Vec<RE>::with_cap(3);
    v.push(RE::A); v.push(RE::B); v.push(RE::A);
    let mut r = 0;
    for e in v.iter() { if e == RE::B { break; } r += 1; }
    r + n
}

#[no_mangle]
pub extern "C" fn mapterm(n: i32) -> i32 {
    let o: Option<i32> = Some(4);
    o.map(|x| x * 2).unwrap_or_else(|| 0) + n
}

enum XE2 { A, B }
struct XS { big: i64, n: i32 }

#[no_mangle]
pub extern "C" fn iflexp(n: i32) -> i32 {
    let r = if let Some(x) = nget(n) { x * 2 } else { 0 };
    r + n
}

#[no_mangle]
pub extern "C" fn guecap(n: i32) -> i32 {
    let o: Option<i32> = None;
    o.unwrap_or_else(|| n + 2) + n
}

#[no_mangle]
pub extern "C" fn ome(n: i32) -> i32 {
    let o: Option<XE2> = Some(XE2::B);
    let r = match o { Some(x) => { let q = match x { XE2::A => 1, XE2::B => 2, _ => 3 }; q }, None => 0 };
    r + n
}

#[no_mangle]
pub extern "C" fn anyf(n: i32) -> i32 {
    let mut v: Vec<f64> = Vec<f64>::with_cap(2);
    v.push(1.0); v.push(4.0);
    if v.iter().any(|x| x > 3.0) { return 1; } n
}

#[no_mangle]
pub extern "C" fn fcompound(n: i32) -> i64 {
    let mut s: XS = XS { big: 10, n: 1 };
    s.big += 5;
    s.big + n as i64
}

#[no_mangle]
pub extern "C" fn alli64(n: i32) -> i32 {
    let mut v: Vec<i64> = Vec<i64>::with_cap(2);
    v.push(1); v.push(2);
    if v.iter().all(|x| x > 0) { return 1; } n
}

#[no_mangle]
pub extern "C" fn incl(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(3);
    v.push(1); v.push(2); v.push(3);
    let mut r = 0;
    for i in 0..=v.len() { if i < v.len() { r += v[i]; } }
    r + n
}

#[no_mangle]
pub extern "C" fn oiflet(n: i32) -> i32 {
    let o: Option<i32> = if n > 0 { Some(3) } else { None };
    if let Some(x) = o { return x * 2; }
    0
}

#[no_mangle]
pub extern "C" fn filtf(n: i32) -> i32 {
    let mut v: Vec<f64> = Vec<f64>::with_cap(3);
    v.push(1.0); v.push(2.5); v.push(3.5);
    v.iter().filter(|x| x > 2.0).count() + n
}

#[no_mangle]
pub extern "C" fn menum(n: i32) -> i32 {
    let e: VE = VE::B;
    if matches!(e, VE::A) { return 1; }
    if matches!(e, VE::B) { return 2; }
    n
}

enum WE { A, B }
enum VE { A, B }

#[no_mangle]
pub extern "C" fn swp(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(2);
    v.push(3); v.push(7);
    v.swap(0, 1);
    v[0] * 10 + v[1] + n
}

#[no_mangle]
pub extern "C" fn ovvar(n: i32) -> i32 {
    let o: Option<i32> = Some(4);
    if let Some(x) = o { return x; }
    0
}

#[no_mangle]
pub extern "C" fn oest(n: i32) -> i32 {
    let o: Option<String> = Some("q");
    if o.is_some() { return 1; } n
}

#[no_mangle]
pub extern "C" fn eclr(n: i32) -> i32 {
    let mut v: Vec<WE> = Vec<WE>::with_cap(2);
    v.push(WE::A);
    v.clear();
    if v.is_empty() { return 1; } n
}

#[no_mangle]
pub extern "C" fn fori64(n: i32) -> i64 {
    let mut v: Vec<i64> = Vec<i64>::with_cap(2);
    v.push(4000000000); v.push(1);
    let mut r: i64 = 0;
    for x in v.iter() { r += x; }
    r + n as i64
}

#[no_mangle]
pub extern "C" fn oexp(n: i32) -> i32 {
    let o: Option<i32> = Some(9);
    o.expect("x") + n
}

#[no_mangle]
pub extern "C" fn ovfel(n: i32) -> i32 {
    let o: Option<VE> = None;
    if let Some(x) = o { let r = match x { VE::A => 1, VE::B => 2, _ => 3 }; return r; }
    7
}

#[no_mangle]
pub extern "C" fn filti64(n: i32) -> i32 {
    let mut v: Vec<i64> = Vec<i64>::with_cap(3);
    v.push(1); v.push(3); v.push(5);
    v.iter().filter(|x| x > 2).count() + n
}

#[no_mangle]
pub extern "C" fn sclr(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(2);
    v.push("a");
    v.clear();
    if v.is_empty() { return 1; } n
}

#[no_mangle]
pub extern "C" fn ofth(n: i32) -> i32 {
    let o: Option<f64> = None;
    (o.unwrap_or(2.5) * 10.0) as i32 + n
}

struct SI { big: i64, n: i32 }
fn o64x(n: i32) -> Option<i64> { if n > 0 { return Some(n as i64); } return None; }

#[no_mangle]
pub extern "C" fn oif64(n: i32) -> i64 {
    let o: Option<i64> = if n > 0 { Some(n as i64) } else { None };
    o.unwrap_or(0) + n as i64
}

#[no_mangle]
pub extern "C" fn oiff(n: i32) -> i32 {
    let o: Option<f64> = if n > 0 { Some(1.5) } else { None };
    (o.unwrap_or(0.0) * 10.0) as i32 + n
}

#[no_mangle]
pub extern "C" fn get64(n: i32) -> i64 {
    let mut v: Vec<i64> = Vec<i64>::with_cap(2);
    v.push(7);
    v.get(n).unwrap_or(9) + n as i64
}

#[no_mangle]
pub extern "C" fn getf(n: i32) -> i32 {
    let mut v: Vec<f64> = Vec<f64>::with_cap(2);
    v.push(1.5);
    (v.get(n).unwrap_or(2.0) * 10.0) as i32 + n
}

#[no_mangle]
pub extern "C" fn vecfread(n: i32) -> i32 {
    let mut v: Vec<f64> = Vec<f64>::with_cap(2);
    v.push(2.5);
    let x: f64 = v[0];
    (x * 10.0) as i32 + n
}

#[no_mangle]
pub extern "C" fn sti64(n: i32) -> i64 {
    let s: SI = SI { big: 8000000000, n: 1 };
    s.big + n as i64
}

#[no_mangle]
pub extern "C" fn clri64(n: i32) -> i32 {
    let mut v: Vec<i64> = Vec<i64>::with_cap(2);
    v.push(1); v.clear();
    v.len() + n
}

#[no_mangle]
pub extern "C" fn ifl64(n: i32) -> i64 {
    if let Some(x) = o64x(n) { return x; }
    0
}

#[no_mangle]
pub extern "C" fn wl64(n: i32) -> i64 {
    let mut k = 2; let mut r: i64 = 0;
    while let Some(x) = o64x(k) { r += x; k = k - 1; }
    r
}

#[no_mangle]
pub extern "C" fn msom64(n: i32) -> i32 {
    let o: Option<i64> = Some(3);
    if matches!(o, Some(_)) { return 1; } n
}

struct KX { a: i32, b: i32 }
struct KVX { n: i32, xs: Vec<i32>, s: String }
struct SVX { xs: Vec<String>, n: i32 }
enum KEX { A, B }
enum OEX { A, B }

#[no_mangle]
pub extern "C" fn vecsread(n: i32) -> i32 {
    let mut v: Vec<KX> = Vec<KX>::with_cap(2);
    v.push(KX { a: 7, b: 1 });
    let p: KX = v[0];
    p.a * 10 + p.b + n
}

#[no_mangle]
pub extern "C" fn filte(n: i32) -> i32 {
    let mut v: Vec<KEX> = Vec<KEX>::with_cap(3);
    v.push(KEX::A); v.push(KEX::B); v.push(KEX::B);
    v.iter().filter(|e| matches!(e, KEX::B)).count() + n
}

#[no_mangle]
pub extern "C" fn mnone(n: i32) -> i32 {
    let o: Option<i32> = None;
    if matches!(o, None) { return 1; } n
}

#[no_mangle]
pub extern "C" fn omap64(n: i32) -> i64 {
    let o: Option<i64> = Some(6);
    o.map(|x| x * 2).unwrap_or(0) + n as i64
}

#[no_mangle]
pub extern "C" fn isemptyobj(n: i32) -> i32 {
    let mut v: Vec<KX> = Vec<KX>::with_cap(2);
    v.push(KX { a: 1, b: 0 });
    v.clear();
    if v.is_empty() { return 1; } n
}

#[no_mangle]
pub extern "C" fn fldvec(n: i32) -> i32 {
    let mut r: KVX = KVX { n: 1, xs: Vec<i32>::with_cap(2), s: "q" };
    r.xs.push(4);
    r.xs.push(5);
    r.xs[1] + n
}

#[no_mangle]
pub extern "C" fn fldstr(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(2);
    let r: KVX = KVX { n: 1, xs: Vec<i32>::with_cap(1), s: "hey" };
    v.push(r.s.clone());
    if v[0] == "hey" { return 1; } n
}

#[no_mangle]
pub extern "C" fn oes(n: i32) -> i32 {
    let o: Option<OEX> = Some(OEX::A);
    if o.is_some() { return 1; } n
}

#[no_mangle]
pub extern "C" fn sfvec(n: i32) -> i32 {
    let mut r: SVX = SVX { xs: Vec<String>::with_cap(2), n: 1 };
    r.xs.push("p");
    r.xs.push("q");
    if r.xs[1] == "q" { return 1; } n
}

#[no_mangle]
pub extern "C" fn anyi64(n: i32) -> i32 {
    let mut v: Vec<i64> = Vec<i64>::with_cap(2);
    v.push(3); v.push(7);
    if v.iter().any(|x| x == 7) { return 1; } n
}

struct H { a: i32, b: i32 }
enum HE { A, B, C }

#[no_mangle]
pub extern "C" fn mapcount(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(3);
    v.push(1); v.push(2); v.push(3);
    v.iter().map(|x| x * 2).count() + n
}

#[no_mangle]
pub extern "C" fn idxcopy(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(2);
    v.push(5); v.push(6);
    v[0] = v[1];
    v[0] + n
}

#[no_mangle]
pub extern "C" fn forlen(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(3);
    v.push(1); v.push(2); v.push(3);
    let mut r = 0;
    for i in 0..v.len() { r += v[i]; }
    r + n
}

#[no_mangle]
pub extern "C" fn whilelen(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(3);
    v.push(1); v.push(2); v.push(3);
    let mut i = 0; let mut r = 0;
    while i < v.len() { r += v[i]; i = i + 1; }
    r + n
}

#[no_mangle]
pub extern "C" fn allobj(n: i32) -> i32 {
    let mut v: Vec<H> = Vec<H>::with_cap(2);
    v.push(H { a: 1, b: 0 }); v.push(H { a: 2, b: 0 });
    if v.iter().all(|p| p.a > 0) { return 1; } n
}

#[no_mangle]
pub extern "C" fn oi64(n: i32) -> i64 {
    let o: Option<i64> = Some(5);
    o.unwrap_or(0) + n as i64
}

#[no_mangle]
pub extern "C" fn vecread(n: i32) -> i32 {
    let mut v: Vec<HE> = Vec<HE>::with_cap(2);
    v.push(HE::C);
    let e: HE = v[0];
    let r = match e { HE::A => 1, HE::B => 2, _ => 3 };
    r + n
}

#[no_mangle]
pub extern "C" fn matchor(n: i32) -> i32 {
    let e: HE = HE::B;
    if matches!(e, HE::A | HE::B) { return 1; } n
}

#[no_mangle]
pub extern "C" fn anyobj(n: i32) -> i32 {
    let mut v: Vec<H> = Vec<H>::with_cap(2);
    v.push(H { a: 1, b: 0 }); v.push(H { a: 5, b: 0 });
    if v.iter().any(|p| p.a == 5) { return 1; } n
}

#[no_mangle]
pub extern "C" fn enassign(n: i32) -> i32 {
    let mut v: Vec<HE> = Vec<HE>::with_cap(2);
    v.push(HE::A); v.push(HE::A);
    v[0] = HE::B;
    let e: HE = v[0];
    let r = match e { HE::A => 1, HE::B => 2, _ => 3 };
    r + n
}

struct NP { a: i32, b: i32 }
fn nget(n: i32) -> Option<i32> { if n > 0 { Some(n) } else { None } }
fn app2(s: &mut String) { s = "zz"; }
fn incf(x: &mut f64) { x = x + 1.5; }
fn takek(n: i32) -> Option<(i32, i32)> { if n > 0 { return Some((n, n + 1)); } return None; }

#[no_mangle]
pub extern "C" fn enums(n: i32) -> i32 {
    let mut v: Vec<NP> = Vec<NP>::with_cap(3);
    v.push(NP { a: 10, b: 0 });
    v.push(NP { a: 20, b: 0 });
    let mut r = 0;
    for (i, p) in v.iter().enumerate() { r += p.a + (i as i32); }
    r + n
}

#[no_mangle]
pub extern "C" fn ens(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(2);
    v.push("a"); v.push("b");
    let mut r = 0;
    for (i, s) in v.iter().enumerate() { if s == "b" { r += i as i32; } }
    r + n
}

#[no_mangle]
pub extern "C" fn gmap(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(2);
    v.push(4);
    v.get(n).map(|x| x * 2).unwrap_or(9) + n
}

#[no_mangle]
pub extern "C" fn mguard(n: i32) -> i32 {
    match nget(n) { Some(v) if v > 5 => v, Some(v) => v * 10, None => 0 }
}

#[no_mangle]
pub extern "C" fn cunw(n: i32) -> i32 { nget(n).unwrap() + n }

#[no_mangle]
pub extern "C" fn muts2(n: i32) -> i32 {
    let mut s: String = "aa";
    app2(&mut s);
    if s == "zz" { return 1; } n
}

#[no_mangle]
pub extern "C" fn mutf(n: i32) -> i32 {
    let mut x: f64 = 2.0;
    incf(&mut x);
    (x * 10.0) as i32 + n
}

#[no_mangle]
pub extern "C" fn clrp(n: i32) -> i32 {
    let mut v: Vec<NP> = Vec<NP>::with_cap(3);
    v.push(NP { a: 1, b: 0 });
    v.clear();
    v.len() + n
}

#[no_mangle]
pub extern "C" fn fbc(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(3);
    v.push("a"); v.push("b"); v.push("c");
    let mut r = 0;
    for s in v.iter() { if s == "b" { continue; } if s == "c" { break; } r += 1; }
    r + n
}

#[no_mangle]
pub extern "C" fn wtu(n: i32) -> i32 {
    let mut k = 2;
    let mut r = 0;
    while let Some((a, b)) = takek(k) { r += b; k = k - 1; }
    r + n
}

enum CW { A, B }
struct CWr { k: CW, v: i32 }

#[no_mangle]
pub extern "C" fn wbind(n: i32) -> i32 {
    let r: CWr = CWr { k: CW::B, v: 5 };
    match &r.k {
        CW::A => 1,
        other => match other { CW::B => 2, _ => 3 },
    }
}

fn optget(n: i32) -> Option<i32> { if n > 0 { Some(n) } else { None } }

fn pairt(n: i32) -> Option<(i32, i32)> {
    if n > 0 { return Some((n, n + 1)); }
    return None;
}

#[no_mangle]
pub extern "C" fn otup(n: i32) -> i32 {
    let Some((a, b)) = pairt(n) else { return 0; };
    a * 10 + b
}

#[no_mangle]
pub extern "C" fn lels(n: i32) -> i32 {
    let Some(x) = optget(n) else { return 100; };
    x * 2
}

fn bumpv(x: &mut i32) { x += 1; }
fn addone(v: &mut Vec<i32>) { v.push(1); }

#[no_mangle]
pub extern "C" fn mutp(n: i32) -> i32 {
    let mut a = n;
    bumpv(&mut a);
    let mut v: Vec<i32> = Vec<i32>::with_cap(4);
    v.push(2);
    addone(&mut v);
    a * 10 + v.len() * 100 + v[1]
}

enum MTK { A, Attr(String) }
struct MTP { tok: MTK, line: i32 }

fn mpet(n: i32) -> Option<MTP> {
    let t: MTK = MTK::Attr("hi");
    let tp: MTP = MTP { tok: t, line: 1 };
    if n > 0 { return Some(tp); }
    None
}

#[no_mangle]
pub extern "C" fn mmsel(n: i32) -> i32 {
    match mpet(n).map(|t| t.tok.clone()) {
        Some(MTK::Attr(s)) => { if s == "hi" { 1 } else { 2 } }
        _ => 0,
    }
}

enum MInner { U, V }
enum MOuter { P(MInner), Q }
struct MNP { k: MOuter }

fn mnp(n: i32) -> Option<MNP> {
    let k: MOuter = MOuter::P(MInner::U);
    if n > 0 { return Some(MNP { k: k }); }
    None
}

#[no_mangle]
pub extern "C" fn mnest(n: i32) -> i32 {
    match mnp(n).map(|t| t.k.clone()) {
        Some(MOuter::P(MInner::U)) => 7,
        Some(MOuter::P(MInner::V)) => 8,
        Some(MOuter::Q) => 9,
        _ => 0,
    }
}

#[no_mangle]
pub extern "C" fn forstr(n: i32) -> i32 {
    let mut v: Vec<String> = Vec<String>::with_cap(2);
    v.push("a");
    v.push("bb");
    let mut r = 0;
    for s in v.iter() {
        if s == "a" { r += 1; }
        if s == "bb" { r += 10; }
    }
    let c = v.iter().filter(|s| s == "a").count();
    r * 10 + c + n
}

#[no_mangle]
pub extern "C" fn gunw(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(2);
    v.push(8);
    v.get(0).unwrap() + n
}

#[no_mangle]
pub extern "C" fn gopt(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(2);
    v.push(4);
    let a = v.get(n).unwrap_or(7);
    let b = if v.get(n).is_some() { 10 } else { 0 };
    let c = if v.get(n).is_none() { 100 } else { 0 };
    a + b + c
}

#[no_mangle]
pub extern "C" fn gifget(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(2);
    v.push(9);
    if let Some(x) = v.get(n) { return x * 2; }
    0
}

enum GKw { A }
enum GTk { Id(String), Kw(GKw) }
struct GTp { tok: GTk, line: i32 }

#[no_mangle]
pub extern "C" fn glet(n: i32) -> i32 {
    let mut v: Vec<GTp> = Vec<GTp>::with_cap(2);
    let t: GTk = GTk::Id("abc");
    v.push(GTp { tok: t, line: 9 });
    let i = n;
    if let Some(GTk::Id(s)) = v.get(i).map(|tp| tp.tok.clone()) {
        if s == "abc" { return 7; }
        return 3;
    }
    0
}

enum NKw { A, B }
enum NTok { Kw(NKw), Other(i32) }
struct NRec { tok: NTok, line: i32 }

#[no_mangle]
pub extern "C" fn nstpat(n: i32) -> i32 {
    let k: NTok = NTok::Kw(NKw::A);
    let r: NRec = NRec { tok: k, line: 1 };
    if let NTok::Kw(NKw::A) = r.tok { return 1; }
    if let NTok::Other(v) = r.tok { return v; }
    n
}

#[no_mangle]
pub extern "C" fn nstpat2(n: i32) -> i32 {
    let k: NTok = NTok::Other(9);
    let r: NRec = NRec { tok: k, line: 1 };
    if let NTok::Kw(NKw::A) = r.tok { return 1; }
    if let NTok::Other(v) = r.tok { return v; }
    n
}

struct P2 { a: i32, b: i32 }

#[no_mangle]
pub extern "C" fn forit(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(4);
    v.push(1);
    v.push(2);
    v.push(3);
    let mut s = 0;
    for x in v.iter() { s += x; }
    let mut t = 0;
    for (i, y) in v.iter().enumerate() { t += y * (i as i32); }
    let mut r: Vec<P2> = Vec<P2>::with_cap(4);
    r.push(P2 { a: 1, b: 10 });
    r.push(P2 { a: 2, b: 20 });
    let mut u = 0;
    for q in r.iter() { u += q.a + q.b; }
    s + t + u + n
}

struct RE1 { msg: String, code: i32 }
struct RE2 { msg: String, code: i32 }

fn mayre(n: i32) -> Result<String, RE1> {
    if n > 0 { return Ok("ok"); }
    return Err(RE1 { msg: "bad", code: 5 });
}

fn merr_chain(n: i32) -> Result<String, RE2> {
    let s: String = mayre(n).map_err(|e| RE2 { msg: e.msg, code: e.code + 1 })?;
    return Ok(s);
}

#[no_mangle]
pub extern "C" fn clos(n: i32) -> i32 {
    let o: Option<i32> = if n > 5 { Some(n) } else { None };
    let a = o.map(|x| x + 1).unwrap_or(100);
    let b = if o.map(|x| x).is_some() { 1 } else { 0 };
    let c = o.map(|x| x + 2).unwrap_or_else(|| 7);
    a + b + c
}

#[no_mangle]
pub extern "C" fn mcall(n: i32) -> i32 {
    match optn2(n) {
        None => 0,
        Some(v) if v > 10 => v * 2,
        Some(v) => v + 1,
    }
}

#[no_mangle]
pub extern "C" fn mitm(n: i32) -> i32 {
    let c = n;
    let mut r = 0;
    if matches!(c, b'<' | b'>') { r += 1; }
    if matches!(c, b'<') { r += 2; }
    let o: Option<i32> = if n > 0 { Some(5) } else { None };
    if matches!(o, Some(5)) { r += 4; }
    if matches!(o, Some(9)) { r += 8; }
    r
}

enum XE64 { Z, V(i64) }
enum XSE { S(String), N }
struct XSF { a: i32, b: i64, s: String }

fn xpo(n: i32) -> Option<i64> {
    if n > 0 { Some(n as i64) } else { None }
}

fn xadd(v: &mut Vec<i32>, k: i32) {
    v.push(k);
}

#[no_mangle]
pub extern "C" fn x_enum64(n: i32) -> i32 {
    if n <= 0 { return 0; }
    let e: XE64 = XE64::V(n as i64 * 3);
    let r = match e {
        XE64::V(x) => x as i32,
        _ => 0,
    };
    r
}

#[no_mangle]
pub extern "C" fn x_firstlast(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v.push(n + 2);
    let a = v.first().unwrap_or(0);
    let b = v.last().unwrap_or(0);
    a * 10 + b
}

#[no_mangle]
pub extern "C" fn x_forlen(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(9);
    v.push(3);
    let mut s = 0;
    for i in 0..v.len() {
        if v[i] > 5 { break; }
        s += v[i];
    }
    s + n
}

fn xgn(n: i32) -> Option<i32> {
    if n > 0 { Some(n) } else { None }
}

#[no_mangle]
pub extern "C" fn x_guard(n: i32) -> i32 {
    match xgn(n) {
        Some(v) if v > 5 => 100,
        Some(v) => v,
        None => -1,
    }
}

#[no_mangle]
pub extern "C" fn x_iflet(n: i32) -> i32 {
    let o: Option<i32> = if n > 0 { Some(n) } else { None };
    let mut r = 0;
    if let Some(x) = o { r = x * 2; }
    r
}

#[no_mangle]
pub extern "C" fn x_matches(n: i32) -> i32 {
    let o: Option<i64> = if n > 0 { Some(n as i64) } else { None };
    let mut r = 0;
    if matches!(o, None) { r += 1; }
    if matches!(o, Some(_)) { r += 10; }
    r + n
}

#[no_mangle]
pub extern "C" fn x_mutvec(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    xadd(&mut v, n);
    xadd(&mut v, n + 1);
    v[0] + v[1]
}

#[no_mangle]
pub extern "C" fn x_optfmap(n: i32) -> i32 {
    let o: Option<f64> = if n > 0 { Some(n as f64) } else { None };
    let r = o.map(|x| x * 1.5).unwrap_or(0.0);
    (r * 2.0) as i32
}

#[no_mangle]
pub extern "C" fn x_optstr(n: i32) -> i32 {
    let o: Option<String> = if n > 0 { Some("ab") } else { None };
    let mut r = 0;
    if let Some(s) = o {
        if s == "ab" { r = 1; }
    }
    r + n
}

#[no_mangle]
pub extern "C" fn x_strfld(n: i32) -> i32 {
    let mut s: XSF = XSF { a: n, b: n as i64, s: "ab" };
    s.s = "abcd";
    s.s.len() as i32 + s.a
}

#[no_mangle]
pub extern "C" fn x_strenum(n: i32) -> i32 {
    if n <= 0 { return 0; }
    let e: XSE = XSE::S("yo");
    let r = match e {
        XSE::S(s) => if s == "yo" { 1 } else { 2 },
        _ => 0,
    };
    r + n
}

#[no_mangle]
pub extern "C" fn x_veccomp(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    let mut i = 0;
    while i < v.len() {
        v[i] += n;
        i += 1;
    }
    v[0] + v[1] + v[2]
}

#[no_mangle]
pub extern "C" fn x_vecread(n: i32) -> i32 {
    let mut v: Vec<XSF> = Vec<XSF>::with_cap(2);
    v.push(XSF { a: n, b: 5, s: "q" });
    let e: XSF = v[0];
    e.a + e.b as i32
}

#[no_mangle]
pub extern "C" fn x_vecsum(n: i32) -> i32 {
    let mut v: Vec<i64> = Vec::new();
    v.push(n as i64);
    v.push(n as i64 + 1);
    let a = v.first().unwrap_or(0);
    (v[0] + v[1]) as i32 + a as i32
}

#[no_mangle]
pub extern "C" fn x_whilelet(n: i32) -> i32 {
    let mut c = 0;
    while let Some(x) = xpo(n - c) {
        c += x as i32 + 1;
    }
    c
}

struct YS { a: i32, b: i32 }
enum YE { A, B, C }
struct YF { x: f64, y: f64 }
struct YV { xs: Vec<i32> }
const YK: i32 = 7;

fn ypair(n: i32) -> (i32, i32) {
    (n, n + 1)
}

fn yset(s: &mut String) {
    s = "zz";
}

#[no_mangle]
pub extern "C" fn y_loop(n: i32) -> i32 {
    let mut i = 0;
    loop {
        if i >= n { break; }
        i += 1;
    }
    i
}

#[no_mangle]
pub extern "C" fn y_supd(n: i32) -> i32 {
    let b: YS = YS { a: n, b: 3 };
    let c: YS = YS { a: 9, ..b };
    c.a * 10 + c.b
}

#[no_mangle]
pub extern "C" fn y_swap(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v.swap(0, 1);
    v[0] * 10 + v[1]
}

#[no_mangle]
pub extern "C" fn y_clear(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    let a = v.len() as i32;
    v.clear();
    let b = if v.is_empty() { 1 } else { 0 };
    a * 10 + b
}

#[no_mangle]
pub extern "C" fn y_strslice(n: i32) -> i32 {
    let s: String = "hello";
    let t: String = s[1..3];
    let r = if t == "el" { 1 } else { 0 };
    r + n
}

#[no_mangle]
pub extern "C" fn y_tup(n: i32) -> i32 {
    let (a, b) = ypair(n);
    a * 10 + b
}

#[no_mangle]
pub extern "C" fn y_anyall(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(5);
    let a = v.iter().any(|x| x > 4);
    let b = v.iter().all(|x| x > 0);
    (if a { 1 } else { 0 }) * 10 + (if b { 1 } else { 0 })
}

#[no_mangle]
pub extern "C" fn y_enumvec(n: i32) -> i32 {
    let mut v: Vec<YE> = Vec::new();
    v.push(YE::A);
    v.push(YE::C);
    let e: YE = v[0];
    let r = match e {
        YE::A => 1,
        _ => 0,
    };
    r + n
}

#[no_mangle]
pub extern "C" fn y_mutstr(n: i32) -> i32 {
    let mut s: String = "aa";
    yset(&mut s);
    let r = if s == "zz" { 1 } else { 0 };
    r + n
}

#[no_mangle]
pub extern "C" fn y_f64struct(n: i32) -> i32 {
    let p: YF = YF { x: n as f64, y: 1.5 };
    (p.x + p.y * 2.0) as i32
}

#[no_mangle]
pub extern "C" fn y_matchers(n: i32) -> i32 {
    let e: YE = YE::B;
    let mut r = 0;
    if matches!(e, YE::A | YE::B) { r += 1; }
    if matches!(e, YE::C) { r += 2; }
    r + n
}

#[no_mangle]
pub extern "C" fn y_foreachstr(n: i32) -> i32 {
    let mut v: Vec<String> = Vec::new();
    v.push("a");
    v.push("b");
    v.push("c");
    let mut r = 0;
    for x in v.iter() {
        if x == "b" { continue; }
        if x == "c" { break; }
        r += 1;
    }
    r + n
}

#[no_mangle]
pub extern "C" fn y_consteval(n: i32) -> i32 {
    let mut r = YK;
    r + n
}

#[no_mangle]
pub extern "C" fn y_matchstr(n: i32) -> i32 {
    let s: String = "b";
    let r = match s {
        "a" => 1,
        "b" => 2,
        _ => 3,
    };
    r + n
}

#[no_mangle]
pub extern "C" fn y_structvec(n: i32) -> i32 {
    let mut q: YV = YV { xs: Vec<i32>::with_cap(4) };
    q.xs.push(n);
    q.xs.push(n + 1);
    q.xs.len() as i32 + q.xs[0]
}

enum ZE { A, B(i32) }
enum ZU { ZT, V(u8) }
struct ZS { k: ZE, a: i32 }
struct ZO { f: Option<ZE>, n: i32 }
struct ZC { a: i32 }

fn zot(n: i32) -> Option<(i32, i32)> {
    if n > 0 { return Some((n, n + 1)); }
    return None;
}

#[no_mangle]
pub extern "C" fn z_opt_enum_if(n: i32) -> i32 {
    let o: Option<ZE> = if n > 0 { Some(ZE::B(n)) } else { None };
    let mut r = 0;
    if let Some(e) = o {
        match e {
            ZE::B(x) => { r = x + 1; }
            _ => { r = 100; }
        }
    }
    r
}

#[no_mangle]
pub extern "C" fn z_opt_enum_field(n: i32) -> i32 {
    let o: Option<ZE> = Some(ZE::B(n));
    let s: ZO = ZO { f: o, n: 1 };
    let mut r = 0;
    if let Some(e) = s.f {
        match e {
            ZE::B(x) => { r = x * 2; }
            _ => { r = -1; }
        }
    }
    r + s.n * 0
}

#[no_mangle]
pub extern "C" fn z_vec_tuple_any(n: i32) -> i32 {
    let mut v: Vec<(i32, i32)> = Vec::new();
    v.push((n, 1));
    v.push((2, 2));
    let a = v.iter().any(|(x, _)| x > 1);
    if a { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn z_option_tuple_while(n: i32) -> i32 {
    let mut c = 0;
    while let Some((a, b)) = zot(n - c) {
        c = c + a + b + 1;
    }
    c
}

#[no_mangle]
pub extern "C" fn z_string_neq(n: i32) -> i32 {
    let s: String = "ab";
    let mut r = 0;
    if s != "cd" { r += 1; }
    if s != "ab" { r += 2; }
    r + n
}

#[no_mangle]
pub extern "C" fn z_opt_f64_if(n: i32) -> i32 {
    let o: Option<f64> = if n > 0 { Some(n as f64 * 0.5) } else { None };
    let r = o.unwrap_or(9.0);
    (r * 2.0) as i32
}

#[no_mangle]
pub extern "C" fn z_vec_f64_assign(n: i32) -> i32 {
    let mut v: Vec<f64> = Vec::new();
    v.push(1.0);
    v.push(2.0);
    v[0] = n as f64;
    (v[0] + v[1]) as i32
}

#[no_mangle]
pub extern "C" fn z_enum_u8(n: i32) -> i32 {
    let e: ZU = ZU::V(n as u8);
    let r = match e {
        ZU::V(x) => x as i32,
        _ => 0,
    };
    r
}

#[no_mangle]
pub extern "C" fn z_get_else(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(4);
    let a = v.get(n).unwrap_or_else(|| 9);
    a
}

#[no_mangle]
pub extern "C" fn z_enum_field_match(n: i32) -> i32 {
    let kk: ZE = ZE::B(n);
    let s: ZS = ZS { k: kk, a: 5 };
    match s.k {
        ZE::B(x) => x + s.a,
        _ => 0,
    }
}

#[no_mangle]
pub extern "C" fn z_shortcircuit(n: i32) -> i32 {
    let a = n > 0 && n < 10 || n == 20;
    if a { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn z_for_incl(n: i32) -> i32 {
    let mut s = 0;
    for i in 0..=n {
        s += i;
    }
    s
}

#[no_mangle]
pub extern "C" fn z_clear_struct(n: i32) -> i32 {
    let mut v: Vec<ZC> = Vec::new();
    v.push(ZC { a: n });
    v.clear();
    if v.is_empty() { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn z_opt_string_is_some(n: i32) -> i32 {
    let o: Option<String> = if n > 0 { Some("hi") } else { None };
    let mut r = 0;
    if o.is_some() { r += 1; }
    if o.is_none() { r += 2; }
    r + n
}

#[no_mangle]
pub extern "C" fn z_vec_string_push(n: i32) -> i32 {
    let mut v: Vec<String> = Vec::new();
    v.push("ab");
    v.push("cd");
    let mut r = 0;
    if v[0] == "ab" { r += 1; }
    if v[1] == "cd" { r += 2; }
    r + n
}

enum EKw { Unsafe, Extern, Pub }
enum ETok { Attr(String), Kw(EKw) }
struct ETP { tok: ETok }

#[no_mangle]
pub extern "C" fn nestmatch(n: i32) -> i32 {
    let k: EKw = EKw::Extern;
    let t: ETok = ETok::Kw(k);
    let tp: ETP = ETP { tok: t };
    let mut r = 0;
    match &tp.tok {
        ETok::Attr(s) => { r = 1; }
        ETok::Kw(EKw::Unsafe) | ETok::Kw(EKw::Extern) => { r = 2; }
        ETok::Kw(EKw::Pub) => { r = 3; }
        _ => { r = 0; }
    }
    r + n
}

struct VIN { a: i32, b: i32 }
struct VOUT { xs: Vec<VIN> }

#[no_mangle]
pub extern "C" fn idxfield(n: i32) -> i32 {
    let mut o: VOUT = VOUT { xs: Vec<VIN>::with_cap(2) };
    o.xs.push(VIN { a: 1, b: 2 });
    o.xs[0].a = n;
    let e: VIN = o.xs[0];
    e.a + e.b
}

fn oi2(n: i32) -> Option<i32> {
    if n > 0 { return Some(n); }
    return None;
}

#[no_mangle]
pub extern "C" fn eliflet(n: i32) -> i32 {
    if n > 10 { 1 } else if let Some(x) = oi2(n) { x } else { 0 }
}

#[no_mangle]
pub extern "C" fn ifletnest(n: i32) -> i32 {
    let r = if let Some(MOuter::P(MInner::U)) = mnp(n).map(|t| t.k.clone()) {
        7
    } else {
        0
    };
    r
}

enum GG { A, B, C }

#[no_mangle]
pub extern "C" fn egd(n: i32) -> i32 {
    let e: GG = GG::B;
    let mut r = 0;
    match e {
        GG::A => { r = 1; }
        GG::B if n > 5 => { r = 2; }
        GG::B => { r = 3; }
        _ => { r = 4; }
    }
    r
}

#[no_mangle]
pub extern "C" fn vlit(n: i32) -> i32 {
    let v: Vec<i32> = vec![n, n + 1, 3];
    let s: Vec<String> = vec!["ab", "cd"];
    let w: Vec<VIN> = vec![VIN { a: 1, b: 2 }, VIN { a: n, b: 3 }];
    let e: VIN = w[1];
    let mut r = 0;
    for i in 0..v.len() { r += v[i]; }
    if s[1] == "cd" { r += 10; }
    r + e.a + e.b
}

#[no_mangle]
pub extern "C" fn imcall(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut i = 0;
    while i < n { v.push(i); i += 1; }
    match v.len() {
        0 => 10,
        1 => 20,
        _ => 30,
    }
}

#[no_mangle]
pub extern "C" fn zz01(n: i64) -> i64 {
    let mut v: Vec<i64> = Vec::new();
    let mut i: i64 = 0;
    while i < n { v.push(i * 2); i += 1; }
    let mut s: i64 = 0;
    for j in 0..v.len() { s += v[j]; }
    s
}

#[no_mangle]
pub extern "C" fn zz02(n: i32) -> f64 {
    let mut v: Vec<f64> = Vec::new();
    let mut i = 0;
    while i < n { v.push(i as f64 * 0.5); i += 1; }
    let mut s = 0.0;
    while i > 0 { i -= 1; s += v[i]; }
    s
}

#[no_mangle]
pub extern "C" fn zz03(n: i32) -> i32 {
    let mut v: Vec<String> = Vec::new();
    v.push("ab");
    v.push("cde");
    v.push("f");
    let mut s = 0;
    for i in 0..v.len() {
        let t: String = v[i];
        s += t.len();
    }
    s + n
}

#[no_mangle]
pub extern "C" fn zz04(n: i32) -> i32 {
    let o: Option<String> = Some("hi");
    let mut r = n;
    if let Some(s) = o { r = s.len(); }
    r
}

enum ZZE { A, B(String) }

#[no_mangle]
pub extern "C" fn zz05(n: i32) -> i32 {
    let e: ZZE = ZZE::B("hello");
    match e {
        ZZE::B(s) => s.len(),
        _ => n,
    }
}

fn zz06_next(n: i32, i: i32) -> Option<i32> {
    if i < n { Some(i) } else { None }
}

#[no_mangle]
pub extern "C" fn zz06(n: i32) -> i32 {
    let mut i = 0;
    let mut s = 0;
    while let Some(x) = zz06_next(n, i) { s += x; i += 1; }
    s
}

#[no_mangle]
pub extern "C" fn zz07(n: i32) -> i32 {
    let a = n;
    let b = n + 1;
    match (a, b) {
        (1, 2) => 10,
        (_, 3) => 20,
        _ => 30,
    }
}

struct ZZS { a: i32, b: i64 }

#[no_mangle]
pub extern "C" fn zz08(n: i32) -> i64 {
    let mut s: ZZS = ZZS { a: n, b: 0i64 };
    s.a += 1;
    s.b += s.a as i64;
    s.b
}

#[no_mangle]
pub extern "C" fn zz09(n: i32) -> i32 {
    let mut r = 0;
    if n < 0 {
        r = 1;
    } else if n == 0 {
        r = 2;
    } else if n < 10 {
        r = 3;
    } else {
        r = 4;
    }
    r
}

#[no_mangle]
pub extern "C" fn zz10(n: i32) -> i32 {
    let a = n > 0 && n < 10;
    let b = n == 0 || n > 100;
    if a || b { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn zz11(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(n);
    v.swap(0, 2);
    v[0] * 100 + v[2]
}

#[no_mangle]
pub extern "C" fn zz12(n: i32) -> i32 {
    let s: String = "abcdef";
    let t: String = s[1..4];
    if t == "bcd" { 1 + n } else { 0 }
}

#[no_mangle]
pub extern "C" fn zz13(n: i32) -> i32 {
    let e: GG = GG::B;
    let mut r = 0;
    match e {
        GG::B if n > 5 => { r = 1; }
        GG::B => { r = 2; }
        _ => { r = 3; }
    }
    r
}

#[no_mangle]
pub extern "C" fn zz14(n: i32) -> i32 {
    let e: GG = GG::B;
    if matches!(e, GG::A | GG::B) { 1 + n } else { 0 }
}

#[no_mangle]
pub extern "C" fn zz15(n: i32) -> i32 {
    let a = n as i64;
    let b = (a << 2i64) as i32;
    b % 7 + (n & 3)
}

fn zz16_div(a: i32, b: i32) -> Option<i32> {
    if b == 0 { None } else { Some(a / b) }
}

fn zz16_go(a: i32, b: i32) -> Option<i32> {
    let x = zz16_div(a, b)?;
    Some(x + 1)
}

#[no_mangle]
pub extern "C" fn zz16(n: i32) -> i32 {
    zz16_go(10, n).unwrap_or(-1)
}

struct ZZR { x: i32, y: i32 }

#[no_mangle]
pub extern "C" fn zz17(n: i32) -> i32 {
    let mut v: Vec<ZZR> = Vec::new();
    v.push(ZZR { x: 1, y: 2 });
    v.push(ZZR { x: n, y: 4 });
    let mut s = 0;
    for i in 0..v.len() {
        let r: ZZR = v[i];
        s += r.x + r.y;
    }
    s
}

enum ZZN { A, B }

#[no_mangle]
pub extern "C" fn zz18(n: i32) -> i32 {
    let mut v: Vec<ZZN> = Vec::new();
    v.push(ZZN::A);
    v.push(ZZN::B);
    let e: ZZN = v[1];
    match e {
        ZZN::B => 8 + n,
        _ => 0,
    }
}

struct ZZL { xs: Vec<String> }

#[no_mangle]
pub extern "C" fn zz19(n: i32) -> i32 {
    let mut s: ZZL = ZZL { xs: Vec<String>::with_cap(2) };
    s.xs.push("ab");
    s.xs.push("c");
    s.xs.len() + n
}

#[no_mangle]
pub extern "C" fn zz20(n: i32) -> i32 {
    let o: Option<ZZN> = Some(ZZN::B);
    let mut r = n;
    if let Some(f) = o {
        if f == ZZN::B { r = 7; }
    }
    r
}

#[no_mangle]
pub extern "C" fn zz21(n: i32) -> f64 {
    let o: Option<f64> = Some(2.5);
    o.map(|x| x * 2.0).unwrap_or(0.0) + n as f64
}

#[no_mangle]
pub extern "C" fn zz22(n: i32) -> i32 {
    let v: Vec<i32> = vec![1, 2, 3, 4, 5];
    v.iter().filter(|x| *x > 2).count() as i32 + n
}

#[no_mangle]
pub extern "C" fn zz23(n: i32) -> i32 {
    let w: Vec<ZZR> = vec![ZZR { x: 1, y: 2 }, ZZR { x: 3, y: 4 }];
    let a = w.iter().any(|r| r.x == 3);
    let b = w.iter().all(|r| r.y > 0);
    if a && b { 1 + n } else { 0 }
}

fn zz24_mk(name: String) -> String {
    format!("v{}", name)
}

#[no_mangle]
pub extern "C" fn zz24(n: i32) -> i32 {
    let s: String = zz24_mk("abc");
    if s == "vabc" { 1 + n } else { 0 }
}

enum ZZSV { P { a: i32, b: i32 }, Q }

#[no_mangle]
pub extern "C" fn zz25(n: i32) -> i32 {
    let e: ZZSV = ZZSV::P { a: n, b: n + 1 };
    match e {
        ZZSV::P { a, b } => a + b,
        _ => 0,
    }
}

fn zz26_add(p: &mut i32, d: i32) {
    *p += d;
}

#[no_mangle]
pub extern "C" fn zz26(n: i32) -> i32 {
    let mut x = n;
    zz26_add(&mut x, 4);
    x
}

#[no_mangle]
pub extern "C" fn zz27(n: i32) -> i32 {
    let mut s = 0;
    for i in 1..=n { s += i; }
    s
}

struct ZZN2 { name: String }

#[no_mangle]
pub extern "C" fn zz28(n: i32) -> i32 {
    let mut r: ZZN2 = ZZN2 { name: "aa" };
    r.name = "bb";
    if r.name == "bb" { 1 + n } else { 0 }
}

#[no_mangle]
pub extern "C" fn zz29(n: i32) -> i32 {
    let o: Option<ZZN> = Some(ZZN::A);
    let mut r = n;
    if let Some(f) = o {
        match f {
            ZZN::A => { r = 4; }
            _ => { r = 5; }
        }
    }
    r
}

#[no_mangle]
pub extern "C" fn zz30(n: i32) -> i64 {
    let v: Vec<i64> = vec![10i64, 20i64, 30i64];
    let a = v.first().unwrap_or(0i64);
    let b = v.last().unwrap_or(0i64);
    a + b + n as i64
}

fn zz31_pair(n: i32) -> Option<(i32, i32)> {
    if n < 0 { return None; }
    return Some((n, n + 1));
}

#[no_mangle]
pub extern "C" fn zz31(n: i32) -> i32 {
    let mut r = 0;
    if let Some((a, b)) = zz31_pair(n) { r = a + b; }
    r
}

fn zz32_tup(a: i32, b: i32) -> (i32, i32) {
    (a * 2, b * 3)
}

#[no_mangle]
pub extern "C" fn zz32(n: i32) -> i32 {
    let (x, y) = zz32_tup(n, n + 1);
    x + y
}

enum ZZG { On, Off }

struct ZZBox { k: ZZG, v: i32 }

#[no_mangle]
pub extern "C" fn zz33(n: i32) -> i32 {
    let b: ZZBox = ZZBox { k: ZZG::On, v: n };
    let mut r = 0;
    match b.k {
        ZZG::On => { r = b.v + 1; }
        _ => { r = 0; }
    }
    r
}

fn zz34_push(p: &mut Vec<i32>, x: i32) {
    p.push(x);
}

#[no_mangle]
pub extern "C" fn zz34(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    zz34_push(&mut v, n);
    v.len() * 10 + v[1]
}

#[no_mangle]
pub extern "C" fn zz35(n: i32) -> i32 {
    let s: String = "abcdef";
    let t: String = s[2..];
    if t == "cdef" { 1 + n } else { 0 }
}

#[no_mangle]
pub extern "C" fn zz36(n: i32) -> f64 {
    let mut v: Vec<f64> = Vec::new();
    v.push(1.0);
    v.push(2.0);
    v[1] = n as f64 + 0.5;
    v[0] + v[1]
}

#[no_mangle]
pub extern "C" fn zz37(n: i32) -> i64 {
    let o: Option<i64> = Some(n as i64 * 2);
    o.unwrap_or(-1i64) + 1i64
}

fn zz38_next(n: i32, i: i32) -> Option<i64> {
    if i < n { Some(i as i64) } else { None }
}

#[no_mangle]
pub extern "C" fn zz38(n: i32) -> i64 {
    let mut i = 0;
    let mut s: i64 = 0;
    while let Some(x) = zz38_next(n, i) { s += x; i += 1; }
    s
}

#[no_mangle]
pub extern "C" fn zz39(n: i32) -> i32 {
    let o: Option<i32> = Some(n);
    let a = if matches!(o, Some(_)) { 1 } else { 0 };
    let b = if matches!(o, None) { 10 } else { 0 };
    a + b
}

#[no_mangle]
pub extern "C" fn zz40(n: i32) -> i32 {
    let v: Vec<String> = vec!["a", "bb", "ccc"];
    let mut s = 0;
    for i in 0..v.len() {
        if i == n { break; }
        let t: String = v[i];
        s += t.len();
    }
    s
}

struct ZZU { a: i32, b: i32, c: i32 }

#[no_mangle]
pub extern "C" fn zz41(n: i32) -> i32 {
    let base: ZZU = ZZU { a: 1, b: 2, c: 3 };
    let q: ZZU = ZZU { b: n, ..base };
    q.a + q.b + q.c
}

enum ZZStr { No, Yes(String) }

#[no_mangle]
pub extern "C" fn zz42(n: i32) -> i32 {
    let e: ZZStr = ZZStr::Yes("fn");
    match e {
        ZZStr::Yes(s) => {
            if s == "fn" { 5 + n } else { 0 }
        }
        _ => 0,
    }
}

#[no_mangle]
pub extern "C" fn zz43(n: i32) -> i32 {
    let w: Vec<ZZR> = vec![ZZR { x: 1, y: 0 }, ZZR { x: 3, y: 0 }, ZZR { x: 2, y: 0 }];
    w.iter().filter(|r| r.x > 1).count() as i32 + n
}

#[no_mangle]
pub extern "C" fn zz44(n: i32) -> i32 {
    let o: Option<i64> = Some(n as i64);
    match o {
        Some(x) => {
            if x > 3i64 { 1 } else { 2 }
        }
        None => 0,
    }
}

fn zz45_gcd(a: i32, b: i32) -> i32 {
    if b == 0 { a } else { zz45_gcd(b, a % b) }
}

#[no_mangle]
pub extern "C" fn zz45(n: i32) -> i32 {
    zz45_gcd(n, 12)
}

#[no_mangle]
pub extern "C" fn zz46(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    let a = v.len();
    v.clear();
    let b = if v.is_empty() { 1 } else { 0 };
    a + b + n
}

#[no_mangle]
pub extern "C" fn zz47(n: i32) -> i32 {
    let o: Option<String> = Some("ab");
    let a = if o.is_some() { 1 } else { 0 };
    let b: Option<String> = None;
    let c = if b.is_none() { 2 } else { 0 };
    a + c + n
}

enum ZZQ { A, B }

#[no_mangle]
pub extern "C" fn zz48(n: i32) -> i32 {
    let o: Option<ZZQ> = None;
    match o {
        None => 3 + n,
        _ => 0,
    }
}

enum ZZS2 { V(i32), W }

#[no_mangle]
pub extern "C" fn zz49(n: i32) -> i32 {
    let e: ZZS2 = ZZS2::V(n);
    match e {
        ZZS2::V(x) => x * 2,
        _ => 0,
    }
}

#[no_mangle]
pub extern "C" fn zz50(n: i32) -> i32 {
    let v: Vec<ZZQ> = vec![ZZQ::A, ZZQ::B];
    let a = v.iter().any(|e| matches!(e, ZZQ::B));
    let b = v.iter().all(|e| matches!(e, ZZQ::A) || matches!(e, ZZQ::B));
    if a && b { 1 + n } else { 0 }
}

fn zz51_mk(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v
}

fn zz51_sum(v: Vec<i32>) -> i32 {
    let mut s = 0;
    for i in 0..v.len() { s += v[i]; }
    s
}

#[no_mangle]
pub extern "C" fn zz51(n: i32) -> i32 {
    let v: Vec<i32> = zz51_mk(n);
    zz51_sum(v)
}

#[no_mangle]
pub extern "C" fn zz52(n: i32) -> f64 {
    let a = n as i64 * 3i64;
    (a as f64) / 2.0
}

#[no_mangle]
pub extern "C" fn zz53(n: i32) -> i32 {
    let mut x = n;
    let mut c = 0;
    while x > 0 {
        x -= 2;
        c += 1;
        if x == 1 { break; }
    }
    c * 10 + x
}

struct ZZRec { name: String, k: ZZQ }

fn zz54_mk() -> ZZRec {
    ZZRec { name: "xy", k: ZZQ::A }
}

#[no_mangle]
pub extern "C" fn zz54(n: i32) -> i32 {
    let r: ZZRec = zz54_mk();
    let mut s = 0;
    if r.name == "xy" { s += 1; }
    match r.k {
        ZZQ::A => { s += 2; }
        _ => { s += 0; }
    }
    s + n
}

#[no_mangle]
pub extern "C" fn zz55(n: i32) -> i64 {
    let v: Vec<i64> = vec![1i64, 2i64, 3i64, 4i64];
    let mut s: i64 = 0;
    for i in 0..v.len() {
        if v[i] % 2i64 == 0i64 { continue; }
        s += v[i];
    }
    s + n as i64
}

#[no_mangle]
pub extern "C" fn zz56(n: i32) -> i64 {
    let v: Vec<i64> = vec![10i64, 20i64];
    let mut r: i64 = -1i64;
    if let Some(x) = v.get(1) { r = x; }
    r + n as i64
}

#[no_mangle]
pub extern "C" fn zz57(n: i32) -> i32 {
    let o: Option<i32> = Some(6);
    o.map(|x| x + 1).unwrap() + n
}

#[no_mangle]
pub extern "C" fn zz58(n: i32) -> i32 {
    let e: ZZS2 = ZZS2::V(3);
    if matches!(e, ZZS2::V(_)) { 1 + n } else { 0 }
}

#[no_mangle]
pub extern "C" fn zz59(n: i32) -> i32 {
    let v: Vec<String> = vec!["a", "bb"];
    let a = v.iter().any(|s| s == "bb");
    let b = v.iter().all(|s| s != "");
    if a && b { 1 + n } else { 0 }
}

struct ZZInner { xs: Vec<ZZR> }

#[no_mangle]
pub extern "C" fn zz60(n: i32) -> i32 {
    let mut q: ZZInner = ZZInner { xs: Vec<ZZR>::with_cap(2) };
    q.xs.push(ZZR { x: n, y: 1 });
    q.xs.push(ZZR { x: 2, y: 3 });
    let r: ZZR = q.xs[1];
    r.x + r.y + q.xs.len()
}

#[no_mangle]
pub extern "C" fn zz61(n: i32) -> i32 {
    let o: Option<(i32, i32)> = if n > 0 { Some((n, n + 1)) } else { None };
    let mut r = 0;
    if let Some((a, b)) = o { r = a + b; }
    r
}

fn zz62_pair(n: i32) -> Option<(i32, i32)> {
    if n < 0 { return None; }
    if n > 0 { return Some((n, n * 2)); }
    Some((0, 0))
}

#[no_mangle]
pub extern "C" fn zz62(n: i32) -> i32 {
    let Some((a, b)) = zz62_pair(n) else { return 0; };
    a + b
}

#[no_mangle]
pub extern "C" fn zz63(n: i32) -> i32 {
    let s: String = "abc";
    let t: String = s.clone();
    if t == "abc" { 1 + n } else { 0 }
}

struct ZZO { v: Option<i32> }

#[no_mangle]
pub extern "C" fn zz64(n: i32) -> i32 {
    let r: ZZO = ZZO { v: Some(n) };
    let mut s = 0;
    if r.v.is_some() { s += 1; }
    if let Some(x) = r.v { s += x; }
    s
}

enum ZZU8 { V(u8), W }

#[no_mangle]
pub extern "C" fn zz65(n: i32) -> i32 {
    let e: ZZU8 = ZZU8::V(n as u8);
    match e {
        ZZU8::V(x) => x as i32,
        _ => 0,
    }
}

enum ZZSv { P { name: String, v: i32 }, Q }

#[no_mangle]
pub extern "C" fn zz66(n: i32) -> i32 {
    let e: ZZSv = ZZSv::P { name: "ok", v: n };
    match e {
        ZZSv::P { name, v } => {
            if name == "ok" { v + 1 } else { 0 }
        }
        _ => 0,
    }
}

#[no_mangle]
pub extern "C" fn zz67(n: i32) -> i32 {
    let w: Vec<ZZR> = vec![ZZR { x: 1, y: 5 }, ZZR { x: 2, y: 6 }];
    if w.iter().any(|r| r.x == 2 && r.y == 6) { 1 + n } else { 0 }
}

#[no_mangle]
pub extern "C" fn zz68(n: i32) -> i32 {
    let o: Option<i32> = Some(n);
    let mut r = 0;
    if let Some(x) = o {
        if x > 5 { r = 1; } else if x > 0 { r = 2; } else { r = 3; }
    } else {
        r = 4;
    }
    r
}

#[no_mangle]
pub extern "C" fn zz69(n: i32) -> i32 {
    let mut i = 0;
    let mut s = 0;
    loop {
        if i >= n { break; }
        s += i;
        i += 1;
    }
    s
}

fn zz70_cls(n: i32) -> i32 {
    if n < 0 { return -1; }
    if n == 0 { return 0; }
    n * 2
}

#[no_mangle]
pub extern "C" fn zz70(n: i32) -> i32 {
    zz70_cls(n) + 1
}

#[no_mangle]
pub extern "C" fn zz71(n: i32) -> i64 {
    let mut v: Vec<i64> = vec![1i64, 2i64, 3i64];
    v[1] = n as i64 * 10i64;
    let mut s: i64 = 0;
    for i in 0..v.len() { s += v[i]; }
    s
}

struct ZZF { x: f64, y: f64 }

#[no_mangle]
pub extern "C" fn zz72(n: i32) -> f64 {
    let p: ZZF = ZZF { x: n as f64, y: 0.5 };
    p.x * p.y + p.y
}

#[no_mangle]
pub extern "C" fn zz73(n: i32) -> i32 {
    let s: String = "abcdef";
    let a = n;
    let b = n + 3;
    let t: String = s[a..b];
    if t == "bcd" { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn zz74(n: i32) -> i32 {
    let b: bool = n > 2 && n < 10;
    if b { 1 } else { 0 }
}

const ZZK: i32 = 2;

#[no_mangle]
pub extern "C" fn zz75(n: i32) -> i32 {
    match n {
        0 | 1 => 10,
        ZZK => 20,
        _ => 30,
    }
}

#[no_mangle]
pub extern "C" fn zz76(n: i32) -> i32 {
    let mut w: Vec<ZZR> = vec![ZZR { x: 1, y: 2 }];
    let before = w.len();
    w.clear();
    let after = if w.is_empty() { 1 } else { 0 };
    before + after + n
}

struct ZZNm { s: String }

#[no_mangle]
pub extern "C" fn zz77(n: i32) -> i32 {
    let a: ZZNm = ZZNm { s: "hi" };
    let b: String = "hi";
    if a.s == b { 1 + n } else { 0 }
}

#[no_mangle]
pub extern "C" fn zz78(n: i32) -> i32 {
    let v: Vec<ZZN> = vec![ZZN::A, ZZN::B];
    let mut r = n;
    if let Some(ZZN::B) = v.get(1) { r = 1; }
    r
}

#[no_mangle]
pub extern "C" fn zz79(n: i32) -> i32 {
    let w: Vec<ZZR> = vec![ZZR { x: 1, y: 2 }, ZZR { x: 3, y: 4 }];
    let mut s = n;
    for (i, r) in w.iter().enumerate() {
        s += i as i32 * r.x;
    }
    s
}

#[no_mangle]
pub extern "C" fn zz80(n: i32) -> i32 {
    let mut v: Vec<i32> = vec![1, 2, 3, 4];
    v.swap(0, 3);
    v.swap(1, 2);
    let mut s = 0;
    for i in 0..v.len() { s += v[i]; }
    s + v[0] * 1000 + v[3] + n
}

fn zz81_f(a: i64, b: i64) -> i64 {
    if a > b { a - b } else { b - a }
}

#[no_mangle]
pub extern "C" fn zz81(n: i32) -> i64 {
    zz81_f(n as i64, 3i64)
}

#[no_mangle]
pub extern "C" fn zz82(n: i32) -> f64 {
    let mut s = 0.0;
    let mut i = 0;
    while i < 10 {
        i += 1;
        if i as f64 > n as f64 { break; }
        s += 0.5;
    }
    s
}

#[no_mangle]
pub extern "C" fn zz83(n: i32) -> i32 {
    let s: String = "hello";
    let u: String = s[1..3];
    let t: String = u.to_string();
    if t == "el" { 1 + n } else { 0 }
}

#[no_mangle]
pub extern "C" fn zz84(n: i32) -> i32 {
    let a: ZZBox = ZZBox { k: ZZG::On, v: 0 };
    let b: ZZBox = ZZBox { k: ZZG::Off, v: 0 };
    if a.k == ZZG::On && b.k == ZZG::Off { 1 + n } else { 0 }
}

#[no_mangle]
pub extern "C" fn zz85(n: i32) -> i32 {
    if matches!(n, 2 | 4 | 6) { 1 } else { 0 }
}

struct ZZS3 { a: String, b: String }

#[no_mangle]
pub extern "C" fn zz86(n: i32) -> i32 {
    let r: ZZS3 = ZZS3 { a: "x", b: "y" };
    if r.a == "x" && r.b == "y" { 1 + n } else { 0 }
}

#[no_mangle]
pub extern "C" fn zz87(n: i32) -> f64 {
    let o: Option<f64> = Some(1.5);
    let mut r = n as f64;
    if let Some(x) = o { r = x + 0.5; }
    r
}

#[no_mangle]
pub extern "C" fn zz88(n: i32) -> i32 {
    let v: Vec<i64> = vec![2i64, 4i64, 6i64];
    let a = v.iter().any(|x| x % 2i64 == 0i64);
    let b = v.iter().all(|x| *x > 0i64);
    if a && b { 1 + n } else { 0 }
}

struct ZZB { bits: i32 }

#[no_mangle]
pub extern "C" fn zz89(n: i32) -> i32 {
    let mut r: ZZB = ZZB { bits: 0 };
    r.bits |= 5;
    r.bits <<= 1;
    r.bits &= 15;
    r.bits ^ 3 + n
}

fn zz90_sq(x: i32) -> i32 { x * x }

fn zz90_add(a: i32, b: i32) -> i32 { a + b }

#[no_mangle]
pub extern "C" fn zz90(n: i32) -> i32 {
    zz90_add(zz90_sq(n), zz90_sq(n + 1))
}

enum K91 { A, B }

#[no_mangle]
pub extern "C" fn zz91(n: i32) -> i32 {
    let v: Vec<i32> = vec![7; 4];
    let mut r: i32 = v.len() as i32;
    r = r + v[0] + v[3];
    let ks: Vec<K91> = vec![K91::B; 3];
    let k0: K91 = ks[2];
    if k0 == K91::B {
        r = r + 100;
    }
    let mut s: Vec<String> = vec![String::new(); 2];
    s.push("ab".to_string());
    r = r + s.len() as i32;
    r + n
}

fn zz92_mk(n: i32) -> Option<i32> {
    if n > 0 {
        Some(n)
    } else {
        None
    }
}

#[no_mangle]
pub extern "C" fn zz92(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Some(x) = zz92_mk(n) {
        r = x;
    } else if n > 100 {
        r = 3;
    } else {
        r = 4;
    }
    if n > 100 {
        r = r + 10;
    } else if let Some(y) = zz92_mk(n - 1) {
        r = r + y;
    } else {
        r = r + 20;
    }
    r
}

fn zz93_t1(n: i32) -> i32 {
    let o: Option<i32> = if n > 0 { Some(n) } else { None };
    if let Some(x) = o {
        x + 1
    } else {
        return 0;
    }
}

fn zz93_t2(n: i32) -> i32 {
    let o: Option<i32> = if n > 0 { Some(n) } else { None };
    if let Some(x) = o {
        let mut r: i32 = 0;
        if x > 2 {
            r = x + 1;
        } else {
            r = x - 1;
        }
        r
    } else {
        return 0;
    }
}

fn zz93_t3(n: i32) -> i32 {
    let o: Option<i32> = if n > 0 { Some(n) } else { None };
    let r: i32 = n + 1;
    if let Some(x) = o {
        x + r
    } else {
        r
    }
}

fn zz93_mk(n: i32) -> Option<i32> {
    if n > 0 {
        Some(n)
    } else {
        None
    }
}

fn zz93_t4(n: i32) -> i32 {
    if let Some(x) = zz93_mk(n) {
        x * 2
    } else {
        -1
    }
}

#[no_mangle]
pub extern "C" fn zz93(n: i32) -> i32 {
    zz93_t1(n) * 1000 + zz93_t2(n) * 100 + zz93_t3(n) * 10 + zz93_t4(n)
}

#[no_mangle]
pub extern "C" fn zz94(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    a.push(n + 1);
    let mut b: Vec<i32> = a.clone();
    let mut r: i32 = b[0] + b[1];
    b.push(9);
    r = r + b.len() as i32 + a.len() as i32;
    r
}

#[no_mangle]
pub extern "C" fn zz95(n: i32) -> i32 {
    let mut a: Vec<String> = Vec::new();
    a.push("x".to_string());
    let b: Vec<String> = a.clone();
    let mut r: i32 = n;
    if b[0] == "x" {
        r = r + 1;
    }
    r + b.len() as i32
}

struct ZZC { xs: Vec<i32>, k: i32 }

#[no_mangle]
pub extern "C" fn zz96(n: i32) -> i32 {
    let mut a: ZZC = ZZC { xs: Vec::new(), k: n };
    a.xs.push(n);
    let b: ZZC = a.clone();
    b.xs[0] + b.k + a.xs.len() as i32
}

#[no_mangle]
pub extern "C" fn vextgrow(k: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    let mut w: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < k {
        w.push(i + 2);
        i += 1;
    }
    v.extend(w);
    let mut r: i32 = v.len() as i32;
    if v.len() > 0 {
        r = r * 10 + v[v.len() - 1];
    }
    r
}

enum ESE { ESA(i32), ESB(i32) }

fn esebump(t: ESE) -> i32 {
    match t {
        ESE::ESA(v) => v + 1,
        ESE::ESB(v) => v + 2,
    }
}

#[no_mangle]
pub extern "C" fn enumself(n: i32) -> i32 {
    let mut e: ESE = ESE::ESA(n);
    e = ESE::ESB(esebump(e));
    esebump(e)
}

struct SST { a: i32, b: i32 }

fn sstsum(s: SST) -> i32 {
    s.a + s.b
}

enum M2T { MA(i32), MB(i32) }

struct M2P { n: i32 }

impl M2P {
    fn tok(&self, i: i32) -> Option<M2T> {
        if i >= 0 { Some(M2T::MA(self.n)) } else { Some(M2T::MB(self.n)) }
    }
}

fn putword(bs: &mut Vec<String>, n: i32) {
    if n > 0 {
        bs.push("aa".to_string());
    } else {
        bs.push("b".to_string());
    }
}

#[no_mangle]
pub extern "C" fn mutpushstr(n: i32) -> i32 {
    let mut v: Vec<String> = Vec::new();
    putword(&mut v, n);
    let mut r: i32 = 0;
    if v.len() > 0 {
        let s: String = v[0].clone();
        r = s.len() as i32;
    }
    r
}

struct RVI { n: i32 }

#[no_mangle]
pub extern "C" fn reviter(n: i32) -> i32 {
    let mut v: Vec<RVI> = Vec::new();
    v.push(RVI { n: 1 });
    v.push(RVI { n: 2 });
    let mut s: i32 = 0;
    for a in v.iter().rev() {
        s = s * 10 + a.n;
    }
    s + n - n
}

#[no_mangle]
pub extern "C" fn tupstr(n: i32) -> i32 {
    let mut v: Vec<(String, i32)> = Vec::new();
    v.push(("ab".to_string(), 3));
    let mut r: i32 = 0;
    if v.len() > 0 {
        let s: String = v[0].0.clone();
        if s == "ab" {
            r = 1;
        }
        if s.len() as i32 == 2 {
            r = r + 10;
        }
        if v[0].1 == 3 {
            r = r + 100;
        }
    }
    r + n - n
}

#[no_mangle]
pub extern "C" fn mcalland(n: i32) -> i32 {
    let p: M2P = M2P { n: n };
    let mut r = 0;
    if matches!(p.tok(0), Some(M2T::MA(_))) && matches!(p.tok(1), Some(M2T::MA(_))) {
        r = 5;
    }
    r
}

#[no_mangle]
pub extern "C" fn structself(n: i32) -> i32 {
    let mut s: SST = SST { a: n, b: 2 };
    s = SST { a: sstsum(s), b: s.a };
    sstsum(s)
}

#[no_mangle]
pub extern "C" fn shadstr(k: i32) -> i32 {
    let s0: String = "abc".to_string();
    let s: String = if k > 0 { s0.clone() } else { "xy".to_string() };
    s.len() as i32
}
"#;

pub fn calls() -> String {
    String::from(r#"
const a1 = e.alloc(7), a2 = e.alloc(1);
console.log('alloc_ok=' + (a1 >= 1024) + '/' + (a2 > a1) + '/' + ((a2 - a1) === 16));
console.log('add=' + e.add(21, 21));
console.log('fib=' + e.fib(10));
console.log('fact=' + e.fact_loop(20n));
console.log('avg=' + e.avg(3.0, 8.0));
console.log('sum=' + e.sum_upto(10000n));
console.log('supd=' + e.supd(3));
console.log('vtup=' + e.vtup(3));
console.log('pick=' + e.pick(250) + '/' + e.pick(-5));
console.log('bits=' + e.clear_bits(255, 15));
console.log('half=' + e.half_f(21.5).toFixed(1));
console.log('st=' + e.st(3, 4));
console.log('hyp2=' + e.hyp2(3.0, 4.0));
console.log('pick_e=' + e.pick_e(21) + '/' + e.pick_e(250));
console.log('pos1=' + e.pos1(1) + '/' + e.pos1(9));
console.log('posn=' + e.posn(20));
console.log('copy_e=' + e.copy_e());
console.log('for_sum=' + e.for_sum(10));
console.log('for_cont=' + e.for_cont(10));
console.log('for_brk=' + e.for_brk(10));
console.log('for_nested=' + e.for_nested(5));
console.log('mix2=' + e.mix2(10));
console.log('konst=' + e.konst(22));
console.log('konst2=' + e.konst2());
console.log('vsum=' + e.vsum(5));
console.log('iftup=' + e.iftup(5) + '/' + e.iftup(-1));
console.log('gifstr=' + e.gifstr(0) + '/' + e.gifstr(1));
console.log('forenum=' + e.forenum(3));
console.log('anyenum=' + e.anyenum(0));
console.log('mutst=' + e.mutst(3));
console.log('anystr=' + e.anystr(0));
console.log('allstr=' + e.allstr(0));
console.log('getenum=' + e.getenum(1) + '/' + e.getenum(0));
console.log('gue=' + e.gue(3) + '/' + e.gue(1));
console.log('muts=' + e.muts(0));
console.log('enums=' + e.enums(3));
console.log('ens=' + e.ens(3));
console.log('gmap=' + e.gmap(3) + '/' + e.gmap(1));
console.log('mguard=' + e.mguard(7) + '/' + e.mguard(2) + '/' + e.mguard(-1));
console.log('cunw=' + e.cunw(4));
console.log('muts2=' + e.muts2(0));
console.log('mutf=' + e.mutf(3));
console.log('clrp=' + e.clrp(3));
console.log('fbc=' + e.fbc(3));
console.log('wtu=' + e.wtu(3));
console.log('wls=' + e.wls(3));
console.log('oq=' + e.oq(3) + '/' + e.oq(-1));
console.log('msom=' + e.msom(0));
console.log('vsassign=' + e.vsassign(0));
console.log('fec=' + e.fec(3));
console.log('fcassign=' + e.fcassign(3));
console.log('mcollfor=' + e.mcollfor(3));
console.log('sumf=' + e.sumf(3));
console.log('push64=' + e.push64(3));
console.log('mutenum=' + e.mutenum(3));
console.log('mapcount=' + e.mapcount(3));
console.log('idxcopy=' + e.idxcopy(3));
console.log('forlen=' + e.forlen(3));
console.log('whilelen=' + e.whilelen(3));
console.log('allobj=' + e.allobj(0));
console.log('oi64=' + e.oi64(3));
console.log('vecread=' + e.vecread(3));
console.log('matchor=' + e.matchor(0));
console.log('anyobj=' + e.anyobj(0));
console.log('enassign=' + e.enassign(3));
console.log('vecsread=' + e.vecsread(3));
console.log('filte=' + e.filte(3));
console.log('mnone=' + e.mnone(0));
console.log('omap64=' + e.omap64(3));
console.log('isemptyobj=' + e.isemptyobj(0));
console.log('fldvec=' + e.fldvec(3));
console.log('fldstr=' + e.fldstr(0));
console.log('oes=' + e.oes(0));
console.log('sfvec=' + e.sfvec(0));
console.log('anyi64=' + e.anyi64(0));
console.log('oif64=' + e.oif64(5) + '/' + e.oif64(-1));
console.log('oiff=' + e.oiff(5) + '/' + e.oiff(-1));
console.log('get64=' + e.get64(3) + '/' + e.get64(1));
console.log('getf=' + e.getf(3) + '/' + e.getf(1));
console.log('vecfread=' + e.vecfread(3));
console.log('sti64=' + e.sti64(3));
console.log('clri64=' + e.clri64(3));
console.log('ifl64=' + e.ifl64(5) + '/' + e.ifl64(-1));
console.log('wl64=' + e.wl64(0));
console.log('msom64=' + e.msom64(0));
console.log('swp=' + e.swp(3));
console.log('ovvar=' + e.ovvar(0));
console.log('oest=' + e.oest(0));
console.log('eclr=' + e.eclr(0));
console.log('fori64=' + e.fori64(3));
console.log('oexp=' + e.oexp(3));
console.log('ovfel=' + e.ovfel(0));
console.log('filti64=' + e.filti64(3));
console.log('sclr=' + e.sclr(0));
console.log('ofth=' + e.ofth(3));
console.log('iflexp=' + e.iflexp(5) + '/' + e.iflexp(-1));
console.log('guecap=' + e.guecap(3));
console.log('ome=' + e.ome(3));
console.log('anyf=' + e.anyf(0));
console.log('fcompound=' + e.fcompound(3));
console.log('alli64=' + e.alli64(0));
console.log('incl=' + e.incl(3));
console.log('oiflet=' + e.oiflet(1) + '/' + e.oiflet(-1));
console.log('filtf=' + e.filtf(3));
console.log('menum=' + e.menum(0));
console.log('gif64=' + e.gif64(0) + '/' + e.gif64(1));
console.log('giff=' + e.giff(0) + '/' + e.giff(1));
console.log('mslit=' + e.mslit(0));
console.log('forbstr=' + e.forbstr(3));
console.log('structri64=' + e.structri64(0));
console.log('wlc=' + e.wlc(1));
console.log('omsnone=' + e.omsnone(3));
console.log('strneq=' + e.strneq(0));
console.log('eforbrk=' + e.eforbrk(3));
console.log('mapterm=' + e.mapterm(3));
console.log('lf=' + e.lf(3));
console.log('lastunw=' + e.lastunw(3));
console.log('vsf=' + e.vsf(3));
console.log('vsi=' + e.vsi(3));
console.log('ofis=' + e.ofis(0));
console.log('svstruct=' + e.svstruct(3));
console.log('forbrkrange=' + e.forbrkrange(3));
console.log('optstriflet=' + e.optstriflet(0));
console.log('firstunw=' + e.firstunw(3));
console.log('oexp64=' + e.oexp64(3));
console.log('otv=' + e.otv(0));
console.log('otvn=' + e.otvn(0));
console.log('lf64=' + e.lf64(3));
console.log('lfi64=' + e.lfi64(3));
console.log('optmapis=' + e.optmapis(0));
console.log('loopbrk=' + e.loopbrk(3));
console.log('structf=' + e.structf(3));
console.log('strvar=' + e.strvar(0));
console.log('forrange=' + e.forrange(3));
console.log('optmapelse=' + e.optmapelse(3));
console.log('oenone=' + e.oenone(0));
console.log('boolcomb=' + e.boolcomb(5) + '/' + e.boolcomb(0) + '/' + e.boolcomb(99));
console.log('whileand=' + e.whileand(3));
console.log('castmix=' + e.castmix(3));
console.log('modbit=' + e.modbit(3));
console.log('structenum=' + e.structenum(3));
console.log('optfmap=' + e.optfmap(3));
console.log('vecpushwhile=' + e.vecpushwhile(3));
console.log('strfieldassign=' + e.strfieldassign(0));
console.log('forfieldcompound=' + e.forfieldcompound(3));
console.log('vwrap=' + e.vwrap());
console.log('vf=' + e.vf());
console.log('div=' + e.div_or0(10, 4) + '/' + e.div_or0(10, 0) + '/' + e.div_or1(10, 4) + '/' + e.div_or1(10, 0));
console.log('cls=' + e.cls(48) + '/' + e.cls(10) + '/' + e.cls(97) + '/' + e.cls(65));
console.log('clos=' + e.clos(10) + '/' + e.clos(2));
console.log('me=' + e.me(21) + '/' + e.me(250));
console.log('or_arm=' + e.or_arm(0) + '/' + e.or_arm(1) + '/' + e.or_arm(2));
console.log('otail=' + e.otail(7) + '/' + e.otail(-3) + '/' + e.otail(0));
console.log('otup=' + e.otup(5) + '/' + e.otup(-1));
console.log('en=' + e.en(21) + '/' + e.en(250));
console.log('scmp=' + e.scmp(1) + '/' + e.scmp(-1) + '/' + e.scmp(0));
const enc = new TextEncoder();
const tb = enc.encode("fn");
new Uint8Array(e.memory.buffer).set(tb, 3000);
const xb = enc.encode("xx");
new Uint8Array(e.memory.buffer).set(xb, 3100);
console.log('slit=' + e.slit(3000, tb.length) + '/' + e.slit(3100, xb.length));
console.log('cfld=' + e.cfld(0) + '/' + e.cfld(5));
console.log('cpay=' + e.cpay(1) + '/' + e.cpay(0));
console.log('cpayv=' + e.cpayv(1) + '/' + e.cpayv(0));
console.log('cbad=' + e.cbad());
console.log('nst=' + e.nst(7) + '/' + e.nst(-1) + '/' + e.nst(999));
console.log('nstpat=' + e.nstpat(0) + '/' + e.nstpat2(0));
console.log('refp=' + e.refp(21));
console.log('refs=' + e.refs(1) + '/' + e.refs(0));
console.log('sfld=' + e.sfld(0) + '/' + e.sfld(1) + '/' + e.sfld(2));
console.log('vstr=' + e.vstr(0) + '/' + e.vstr(1));
console.log('rret=' + e.rret(1) + '/' + e.rret(3));
console.log('vret=' + e.vret(3) + '/' + e.vret(0));
console.log('eret=' + e.eret(3) + '/' + e.eret(0));
console.log('est=' + e.est(1) + '/' + e.est(0));
console.log('emb=' + e.emb(1) + '/' + e.emb(0));
console.log('opts=' + e.opts(1) + '/' + e.opts(0));
console.log('optl=' + e.optl(0));
console.log('optt=' + e.optt(0));
console.log('optr=' + e.optr(1) + '/' + e.optr(0));
console.log('optp=' + e.optp(5));
console.log('ofld=' + e.ofld(3));
console.log('ofld2=' + e.ofld2(5));
console.log('oif=' + e.oif(1) + '/' + e.oif(0));
console.log('oif2=' + e.oif2(1) + '/' + e.oif2(0));
console.log('chain=' + e.chain(0) + '/' + e.chain(1));
console.log('mself=' + e.mself(5));
console.log('tupm=' + e.tupm(0) + '/' + e.tupm(1) + '/' + e.tupm(5));
console.log('ascii=' + e.ascii(48) + '/' + e.ascii(97) + '/' + e.ascii(65) + '/' + e.ascii(200));
console.log('sslice=' + e.sslice(0, 5) + '/' + e.sslice(5, 10) + '/' + e.sslice(0, 3));
console.log('ifl=' + e.ifl(0) + '/' + e.ifl(5));
console.log('fmt1=' + e.fmt1(0));
console.log('sv=' + e.sv(3));
console.log('svs=' + e.svs(3));
console.log('ek=' + e.ek(0) + '/' + e.ek(1) + '/' + e.ek(2));
console.log('lbl=' + e.lbl(0) + '/' + e.lbl(1) + '/' + e.lbl(2));
console.log('lels=' + e.lels(5) + '/' + e.lels(-1));
console.log('vcn=' + e.vcn(5));
console.log('vecn=' + e.vecn(7));
console.log('vcf=' + e.vcf(5));
console.log('vprm=' + e.vprm(6));
console.log('vretc=' + e.vretc(4));
console.log('sparam=' + e.sparam(5));
console.log('cassign=' + e.cassign(3));
console.log('cfield=' + e.cfield(5));
console.log('cidx=' + e.cidx(3));
console.log('ecmp=' + e.ecmp(1) + '/' + e.ecmp(0));
console.log('efld=' + e.efld(1) + '/' + e.efld(0));
console.log('dref=' + e.dref(9) + '/' + e.dref(1));
console.log('slen=' + e.slen(1) + '/' + e.slen(0));
console.log('empty=' + e.empty(5));
console.log('sret=' + e.sret(1) + '/' + e.sret(0));
console.log('sassign=' + e.sassign(1) + '/' + e.sassign(0));
console.log('rstru=' + e.rstru(9));
console.log('iflet=' + e.iflet(2) + '/' + e.iflet(0));
console.log('ifletp=' + e.ifletp(3) + '/' + e.ifletp(-1));
console.log('vsret=' + e.vsret(2));
console.log('meth=' + e.meth(3));
console.log('emeth=' + e.emeth(0) + '/' + e.emeth(1));
console.log('meth2=' + e.meth2(2));
console.log('vfield=' + e.vfield(3));
console.log('vfarg=' + e.vfarg(5));
console.log('svfield=' + e.svfield(1) + '/' + e.svfield(0));
console.log('imatch=' + e.imatch(0) + '/' + e.imatch(1) + '/' + e.imatch(2) + '/' + e.imatch(3) + '/' + e.imatch(5));
console.log('imatch2=' + e.imatch2(0) + '/' + e.imatch2(9));
console.log('imcall=' + e.imcall(0) + '/' + e.imcall(1) + '/' + e.imcall(5));
console.log('itera=' + e.itera(3));
console.log('iteran=' + e.iteran(3));
console.log('iterf=' + e.iterf(3));
console.log('iterfn=' + e.iterfn(3));
console.log('itinto=' + e.itinto(3));
console.log('mtch=' + e.mtch(0) + '/' + e.mtch(1) + '/' + e.mtch(2));
console.log('mitm=' + e.mitm(60) + '/' + e.mitm(62) + '/' + e.mitm(0));
console.log('mmsel=' + e.mmsel(5) + '/' + e.mmsel(0));
console.log('mnest=' + e.mnest(5) + '/' + e.mnest(0));
console.log('mcall=' + e.mcall(20) + '/' + e.mcall(5) + '/' + e.mcall(-1));
console.log('mcoll=' + e.mcoll(3));
console.log('mcolls=' + e.mcolls(3));
console.log('mtchp=' + e.mtchp(5) + '/' + e.mtchp(-1));
console.log('mutp=' + e.mutp(5));
console.log('rtest=' + e.rtest(10, 2) + '/' + e.rtest(10, 0));
console.log('restup=' + e.restup(10) + '/' + e.restup(-1));
console.log('usetup=' + e.usetup(5) + '/' + e.usetup(-1));
console.log('cblock=' + e.cblock(2));
console.log('mfld=' + e.mfld(1) + '/' + e.mfld(0));
console.log('mfld2=' + e.mfld2(1) + '/' + e.mfld2(0));
console.log('sfldlen=' + e.sfldlen(1));
console.log('wlet=' + e.wlet(3) + '/' + e.wlet(0));
console.log('wbind=' + e.wbind(0));
console.log('vclear=' + e.vclear(5));
console.log('for_incl=' + e.for_incl(5));
console.log('forit=' + e.forit(3));
console.log('glet=' + e.glet(0) + '/' + e.glet(1) + '/' + e.glet(5));
console.log('gifget=' + e.gifget(0) + '/' + e.gifget(1));
console.log('forstr=' + e.forstr(3));
console.log('gopt=' + e.gopt(0) + '/' + e.gopt(1));
console.log('gunw=' + e.gunw(3));
console.log('clon=' + e.clon(4));
console.log('shortc=' + e.shortc(0) + '/' + e.shortc(5) + '/' + e.shortc(-5));
console.log('shortc2=' + e.shortc2(0) + '/' + e.shortc2(5) + '/' + e.shortc2(-5));
console.log('vgrow=' + e.vgrow(5));
console.log('vgs=' + e.vgs(4));
console.log('methstr=' + e.methstr(1));
console.log('optn=' + e.optn(1));
console.log('optu=' + e.optu(10));
console.log('optv=' + e.optv(10, 2) + '/' + e.optv(10, 0));
console.log('clon2=' + e.clon2(1) + '/' + e.clon2(0));
console.log('vgf=' + e.vgf(5));
console.log('tos=' + e.tos(4));
console.log('rvec=' + e.rvec(3) + '/' + e.rvec(-1));
console.log('rstr=' + e.rstr(1) + '/' + e.rstr(-1));
console.log('rnamed=' + e.rnamed(2) + '/' + e.rnamed(-1));
console.log('litstr=' + e.litstr(4));
console.log('misc=' + e.misc(0));
console.log('ifle=' + e.ifle(2) + '/' + e.ifle(1));
console.log('strfld=' + e.strfld(0));
console.log('cpath=' + e.cpath(3) + '/' + e.cpath(0));
console.log('slice=' + e.slicen(5));
console.log('sparam2=' + e.sparam2(5));
console.log('tup=' + e.tup(2) + '/' + e.tup(7));
console.log('tup2=' + e.tup2(5) + '/' + e.tup2(-3));
console.log('tupsc=' + e.tupsc(1, 2) + '/' + e.tupsc(3, 9) + '/' + e.tupsc(9, 4) + '/' + e.tupsc(9, 9));
console.log('x_enum64=' + e.x_enum64(5));
console.log('x_firstlast=' + e.x_firstlast(1));
console.log('x_forlen=' + e.x_forlen(3));
console.log('x_guard=' + e.x_guard(7));
console.log('x_iflet=' + e.x_iflet(3));
console.log('x_matches=' + e.x_matches(2));
console.log('x_mutvec=' + e.x_mutvec(4));
console.log('x_optfmap=' + e.x_optfmap(4));
console.log('x_optstr=' + e.x_optstr(1));
console.log('x_strfld=' + e.x_strfld(2));
console.log('x_strenum=' + e.x_strenum(1));
console.log('x_veccomp=' + e.x_veccomp(10));
console.log('x_vecread=' + e.x_vecread(2));
console.log('x_vecsum=' + e.x_vecsum(3));
console.log('x_whilelet=' + e.x_whilelet(3));
console.log('y_anyall=' + e.y_anyall(6));
console.log('y_clear=' + e.y_clear(5));
console.log('y_consteval=' + e.y_consteval(0));
console.log('y_enumvec=' + e.y_enumvec(3));
console.log('y_f64struct=' + e.y_f64struct(2));
console.log('y_foreachstr=' + e.y_foreachstr(3));
console.log('y_loop=' + e.y_loop(5));
console.log('y_matchers=' + e.y_matchers(0));
console.log('y_matchstr=' + e.y_matchstr(3));
console.log('y_mutstr=' + e.y_mutstr(3));
console.log('y_strslice=' + e.y_strslice(3));
console.log('y_structvec=' + e.y_structvec(2));
console.log('y_supd=' + e.y_supd(2));
console.log('y_swap=' + e.y_swap(3));
console.log('y_tup=' + e.y_tup(4));
console.log('z_clear_struct=' + e.z_clear_struct(5));
console.log('z_enum_field_match=' + e.z_enum_field_match(2));
console.log('z_enum_u8=' + e.z_enum_u8(7));
console.log('z_for_incl=' + e.z_for_incl(4));
console.log('z_get_else=' + e.z_get_else(0));
console.log('z_opt_enum_field=' + e.z_opt_enum_field(2));
console.log('z_opt_enum_if=' + e.z_opt_enum_if(3));
console.log('z_opt_f64_if=' + e.z_opt_f64_if(3));
console.log('z_opt_string_is_some=' + e.z_opt_string_is_some(1));
console.log('z_option_tuple_while=' + e.z_option_tuple_while(3));
console.log('z_shortcircuit=' + e.z_shortcircuit(5));
console.log('z_string_neq=' + e.z_string_neq(0));
console.log('z_vec_f64_assign=' + e.z_vec_f64_assign(3));
console.log('z_vec_string_push=' + e.z_vec_string_push(3));
console.log('z_vec_tuple_any=' + e.z_vec_tuple_any(3));
console.log('nestmatch=' + e.nestmatch(3));
console.log('idxfield=' + e.idxfield(5));
console.log('eliflet=' + e.eliflet(5));
console.log('ifletnest=' + e.ifletnest(5) + '/' + e.ifletnest(0));
console.log('vlit=' + e.vlit(5));
console.log('egd=' + e.egd(7) + '/' + e.egd(1));
console.log('zz01=' + e.zz01(5n));
console.log('zz02=' + e.zz02(4).toFixed(1));
console.log('zz03=' + e.zz03(3));
console.log('zz04=' + e.zz04(3));
console.log('zz05=' + e.zz05(3));
console.log('zz06=' + e.zz06(3));
console.log('zz07=' + e.zz07(1) + '/' + e.zz07(2) + '/' + e.zz07(9));
console.log('zz08=' + e.zz08(4));
console.log('zz09=' + e.zz09(-5) + '/' + e.zz09(0) + '/' + e.zz09(5) + '/' + e.zz09(50));
console.log('zz10=' + e.zz10(5) + '/' + e.zz10(0) + '/' + e.zz10(50));
console.log('zz11=' + e.zz11(3));
console.log('zz12=' + e.zz12(3));
console.log('zz13=' + e.zz13(7) + '/' + e.zz13(1));
console.log('zz14=' + e.zz14(3));
console.log('zz15=' + e.zz15(5));
console.log('zz16=' + e.zz16(2) + '/' + e.zz16(0));
console.log('zz17=' + e.zz17(3));
console.log('zz18=' + e.zz18(3));
console.log('zz19=' + e.zz19(3));
console.log('zz20=' + e.zz20(3));
console.log('zz21=' + e.zz21(3).toFixed(1));
console.log('zz22=' + e.zz22(3));
console.log('zz23=' + e.zz23(3));
console.log('zz24=' + e.zz24(5));
console.log('zz25=' + e.zz25(3));
console.log('zz26=' + e.zz26(3));
console.log('zz27=' + e.zz27(4));
console.log('zz28=' + e.zz28(3));
console.log('zz29=' + e.zz29(3));
console.log('zz30=' + e.zz30(3));
console.log('zz31=' + e.zz31(3) + '/' + e.zz31(-1));
console.log('zz32=' + e.zz32(2));
console.log('zz33=' + e.zz33(4));
console.log('zz34=' + e.zz34(7));
console.log('zz35=' + e.zz35(3));
console.log('zz36=' + e.zz36(2).toFixed(1));
console.log('zz37=' + e.zz37(5));
console.log('zz38=' + e.zz38(3));
console.log('zz39=' + e.zz39(0));
console.log('zz40=' + e.zz40(2));
console.log('zz41=' + e.zz41(10));
console.log('zz42=' + e.zz42(3));
console.log('zz43=' + e.zz43(3));
console.log('zz44=' + e.zz44(5) + '/' + e.zz44(1));
console.log('zz45=' + e.zz45(18));
console.log('zz46=' + e.zz46(3));
console.log('zz47=' + e.zz47(3));
console.log('zz48=' + e.zz48(3));
console.log('zz49=' + e.zz49(4));
console.log('zz50=' + e.zz50(3));
console.log('zz51=' + e.zz51(3));
console.log('zz52=' + e.zz52(5).toFixed(1));
console.log('zz53=' + e.zz53(7));
console.log('zz54=' + e.zz54(3));
console.log('zz55=' + e.zz55(3));
console.log('zz56=' + e.zz56(3));
console.log('zz57=' + e.zz57(3));
console.log('zz58=' + e.zz58(3));
console.log('zz59=' + e.zz59(3));
console.log('zz60=' + e.zz60(4));
console.log('zz61=' + e.zz61(3) + '/' + e.zz61(-1));
console.log('zz62=' + e.zz62(3) + '/' + e.zz62(-1));
console.log('zz63=' + e.zz63(3));
console.log('zz64=' + e.zz64(4));
console.log('zz65=' + e.zz65(7));
console.log('zz66=' + e.zz66(2));
console.log('zz67=' + e.zz67(3));
console.log('zz68=' + e.zz68(7));
console.log('zz69=' + e.zz69(4));
console.log('zz70=' + e.zz70(5));
console.log('zz71=' + e.zz71(4));
console.log('zz72=' + e.zz72(4).toFixed(1));
console.log('zz73=' + e.zz73(1));
console.log('zz74=' + e.zz74(5));
console.log('zz75=' + e.zz75(2));
console.log('zz76=' + e.zz76(3));
console.log('zz77=' + e.zz77(3));
console.log('zz78=' + e.zz78(3));
console.log('zz79=' + e.zz79(3));
console.log('zz80=' + e.zz80(3));
console.log('zz81=' + e.zz81(8));
console.log('zz82=' + e.zz82(4).toFixed(1));
console.log('zz83=' + e.zz83(3));
console.log('zz84=' + e.zz84(3));
console.log('zz85=' + e.zz85(4));
console.log('zz86=' + e.zz86(3));
console.log('zz87=' + e.zz87(3).toFixed(1));
console.log('zz88=' + e.zz88(3));
console.log('zz89=' + e.zz89(3));
console.log('zz90=' + e.zz90(3));
console.log('zz91=' + e.zz91(3) + '/' + e.zz91(-5));
console.log('zz92=' + e.zz92(21) + '/' + e.zz92(150) + '/' + e.zz92(0));
console.log('zz93=' + e.zz93(3) + '/' + e.zz93(0) + '/' + e.zz93(-2));
console.log('zz94=' + e.zz94(3) + '/' + e.zz94(-2));
console.log('zz95=' + e.zz95(3));
console.log('zz96=' + e.zz96(3) + '/' + e.zz96(-1));
console.log('vextgrow=' + e.vextgrow(3) + '/' + e.vextgrow(0));
console.log('shadstr=' + e.shadstr(1) + '/' + e.shadstr(0));
console.log('enumself=' + e.enumself(4));
console.log('structself=' + e.structself(5));
console.log('mcalland=' + e.mcalland(0));
console.log('mutpushstr=' + e.mutpushstr(1) + '/' + e.mutpushstr(0));
console.log('reviter=' + e.reviter(0));
console.log('tupstr=' + e.tupstr(0));
"#)
}