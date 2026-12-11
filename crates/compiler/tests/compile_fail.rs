use compiler::compile;

fn fails(src: &str, needle: &str) {
    match compile(src) {
        Ok(_) => panic!("programm haette abgelehnt werden muessen (erwartet: {needle})"),
        Err(e) => assert!(
            e.msg.contains(needle),
            "meldung '{}' enthaelt '{}' nicht",
            e.msg,
            needle
        ),
    }
}

fn fails_big_stack(src: &str, needle: &str) {
    let s = src.to_string();
    let n = needle.to_string();
    let h = std::thread::Builder::new()
        .stack_size(8 * 1024 * 1024)
        .spawn(move || fails(&s, &n))
        .expect("thread");
    h.join().expect("join");
}

fn ok(src: &str) {
    match compile(src) {
        Ok(_) => {}
        Err(e) => panic!("programm haette kompilieren muessen: {}", e.msg),
    }
}

const MOVE_LET: &str = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: String = String::from("x");
    let b: String = a;
    let l: i32 = a.len() as i32;
    l + b.len() as i32 + n * 0
}
"#;

const MOVE_METHOD: &str = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: String = String::from("x");
    let b: String = a;
    a.push_str("y");
    b.len() as i32 + n * 0
}
"#;

const MOVE_FORMAT: &str = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: String = String::from("x");
    let b: String = a;
    let s: String = format!("{}{}", a, b);
    s.len() as i32 + n * 0
}
"#;

const MOVE_STMT: &str = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: String = String::from("x");
    let b: String = a;
    print!("{}", a);
    b.len() as i32 + n * 0
}
"#;

#[test]
fn move_use_after_move_string() {
    fails(MOVE_LET, "verwendung nach move: 'a'");
    fails(MOVE_METHOD, "verwendung nach move: 'a'");
    fails(MOVE_FORMAT, "verwendung nach move: 'a'");
    fails(MOVE_STMT, "verwendung nach move: 'a'");
}

#[test]
fn move_double_move() {
    fails(
        r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: String = String::from("x");
    let b: String = a;
    let c: String = a;
    b.len() as i32 + c.len() as i32 + n * 0
}
"#,
        "verwendung nach move: 'a'",
    );
}

#[test]
fn move_vec_use_after_move() {
    fails(
        r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    let w: Vec<i32> = v;
    let l: i32 = v.len() as i32;
    l + w.len() as i32 + n * 0
}
"#,
        "verwendung nach move: 'v'",
    );
}

#[test]
fn move_clone_ist_erlaubt() {
    ok(r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: String = String::from("x");
    let b: String = a.clone();
    let l: i32 = a.len() as i32;
    l + b.len() as i32 + n * 0
}
"#);
    ok(r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    let w: Vec<i32> = v.clone();
    let l: i32 = v.len() as i32;
    l + w.len() as i32 + n * 0
}
"#);
}

#[test]
fn move_copy_typs_sind_erlaubt() {
    ok(r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: i32 = 5;
    let y: i32 = x;
    let f: f64 = 1.5;
    let g: f64 = f;
    x + y + (f + g) as i32 + n * 0
}
"#);
}

#[test]
fn move_zuweisung_setzt_zurueck() {
    ok(r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: String = String::from("x");
    let b: String = a;
    a = String::from("zz");
    let c: String = a;
    b.len() as i32 + c.len() as i32 + n * 0
}
"#);
}

#[test]
fn move_neudeklaration_setzt_zurueck() {
    ok(r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: String = String::from("x");
    let b: String = a;
    let a: String = String::from("yy");
    let c: String = a;
    b.len() as i32 + c.len() as i32 + n * 0
}
"#);
}

#[test]
fn move_arme_sind_exklusiv() {
    ok(r#"
enum E {
    A(i32),
    B,
}

fn pick(e: E) -> i32 {
    let s: String = String::from("ab");
    let mut r: i32 = 0;
    match e {
        E::A(_v) => {
            let a: String = s;
            r = a.len() as i32;
        }
        E::B => {
            let b: String = s;
            r = b.len() as i32;
        }
    }
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    pick(E::A(1)) + pick(E::B) + n * 0
}
"#);
}

#[test]
fn bestehende_diagnosen_bleiben() {
    fails(
        r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unbekannt + n
}
"#,
        "unbekannte variable",
    );
    fails(
        r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = 1.5;
    n + a
}
"#,
        "typ 'i32' mit init vom typ 'f64'",
    );
    fails(
        r#"
enum K {
    A,
    B,
    C,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let k: K = K::A;
    match k {
        K::A => 1,
        K::B => 2,
    }
}
"#,
        "nicht alle varianten",
    );
}

#[test]
fn nll_move_in_verzweigung_propagiert() {
    fails(
        r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("xy");
    let mut t: i32 = 0;
    if n > 0 {
        let a: String = s;
        t = a.len() as i32;
    } else {
        t = 1;
    }
    let b: String = s;
    b.len() as i32 + t + n * 0
}
"#,
        "verwendung nach move: 's'",
    );
    fails(
        r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("xy");
    let mut t: i32 = 0;
    if n > 0 {
        t = 1;
    }
    if n < 0 {
        let a: String = s;
        t = a.len() as i32;
    }
    let b: String = s;
    b.len() as i32 + t + n * 0
}
"#,
        "verwendung nach move: 's'",
    );
}

#[test]
fn nll_neuzuweisung_nach_verzweigung_ist_ok() {
    ok(r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = String::from("xy");
    let mut t: i32 = 0;
    if n > 0 {
        let a: String = s;
        t = a.len() as i32;
    } else {
        let c: String = s;
        t = c.len() as i32;
    }
    s = String::from("z");
    let b: String = s;
    b.len() as i32 + t + n * 0
}
"#);
    ok(r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("xy");
    let mut t: i32 = 0;
    if n > 0 {
        let a: String = s.clone();
        t = a.len() as i32;
    } else {
        t = s.len() as i32;
    }
    let b: String = s;
    b.len() as i32 + t + n * 0
}
"#);
}

#[test]
fn wildcard_let_bewegt_nicht() {
    ok(r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("xy");
    let _ = s;
    let a: String = s;
    a.len() as i32 + n * 0
}
"#);
}

#[test]
fn match_stmt_move_propagiert() {
    fails(
        r#"
enum E { A, B }

fn f(e: E) -> i32 {
    let s: String = String::from("xy");
    match e {
        E::A => { let a: String = s; let _ = a.len(); }
        E::B => {}
    }
    let b: String = s;
    b.len() as i32
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(E::A) + f(E::B) + n * 0 }
"#,
        "verwendung nach move: 's'",
    );
}

#[test]
fn match_ausdruck_move_propagiert() {
    fails(
        r#"
enum E { A, B }

fn f(e: E) -> i32 {
    let s: String = String::from("xy");
    let r: i32 = match e {
        E::A => { let a: String = s; a.len() as i32 }
        E::B => 2,
    };
    let b: String = s;
    b.len() as i32 + r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(E::A) + f(E::B) + n * 0 }
"#,
        "verwendung nach move: 's'",
    );
}

#[test]
fn match_divergierender_arm_propagiert_nicht() {
    ok(r#"
enum E { A, B }

fn f(e: E) -> i32 {
    let s: String = String::from("xy");
    let mut r: i32 = 0;
    match e {
        E::A => { let a: String = s; r = a.len() as i32; return r; }
        E::B => {}
    }
    let b: String = s;
    b.len() as i32 + r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(E::A) + f(E::B) + n * 0 }
"#);
}

#[test]
fn partial_move_feld() {
    fails(
        r#"
struct B { name: String, n: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: B = B { name: String::from("xy"), n: 3 };
    let a: String = b.name;
    let l: i32 = b.name.len() as i32;
    a.len() as i32 + l + b.n + n * 0
}
"#,
        "verwendung nach move: 'b.name'",
    );
    fails(
        r#"
struct B { name: String, n: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: B = B { name: String::from("xy"), n: 3 };
    let a: String = b.name;
    let c: String = b.name;
    a.len() as i32 + c.len() as i32 + b.n + n * 0
}
"#,
        "verwendung nach move: 'b.name'",
    );
}

#[test]
fn partial_move_ganzes_struct() {
    fails(
        r#"
struct B { name: String, n: i32 }
fn take(b: B) -> i32 { b.n }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: B = B { name: String::from("xy"), n: 3 };
    let a: String = b.name;
    take(b) + a.len() as i32 + n * 0
}
"#,
        "verwendung nach move: 'b' (feld wurde bewegt)",
    );
}

#[test]
fn partial_move_andere_felder_und_neuzuweisung() {
    ok(r#"
struct B { name: String, n: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: B = B { name: String::from("xy"), n: 3 };
    let a: String = b.name;
    a.len() as i32 + b.n + n * 0
}
"#);
    ok(r#"
struct B { name: String, n: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut b: B = B { name: String::from("xy"), n: 3 };
    let a: String = b.name;
    b.name = String::from("zzz");
    a.len() as i32 + b.name.len() as i32 + n * 0
}
"#);
    ok(r#"
struct B { name: String, n: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: B = B { name: String::from("xy"), n: 3 };
    let a: String = b.name.clone();
    a.len() as i32 + b.name.len() as i32 + b.n + n * 0
}
"#);
}

#[test]
fn nll_move_in_schleife_propagiert() {
    fails(
        r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("xy");
    let mut k: i32 = 0;
    while k < 2 {
        let a: String = s;
        k = k + a.len() as i32;
    }
    let b: String = s;
    b.len() as i32 + k + n * 0
}
"#,
        "verwendung nach move: 's'",
    );
    fails(
        r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("xy");
    let mut k: i32 = 0;
    loop {
        if k >= 2 {
            let a: String = s;
            k = k + a.len() as i32;
            break;
        }
        k = k + 1;
    }
    let b: String = s;
    b.len() as i32 + k + n * 0
}
"#,
        "verwendung nach move: 's'",
    );
    fails(
        r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut k: i32 = 0;
    while k < 2 {
        v.push(k);
        k = k + 1;
    }
    let w: Vec<i32> = v;
    let mut x: i32 = 0;
    while x < 1 {
        let y: Vec<i32> = v;
        x = x + y.len() as i32;
    }
    w.len() as i32 + x + n * 0
}
"#,
        "verwendung nach move: 'v'",
    );
}

#[test]
fn nll_schleife_neuzuweisung_ist_ok() {
    ok(r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = String::from("xy");
    let mut k: i32 = 0;
    loop {
        if k >= 2 { break; }
        let a: String = s;
        k = k + a.len() as i32;
        s = String::from("z");
    }
    let b: String = s;
    b.len() as i32 + k + n * 0
}
"#);
    ok(r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("xy");
    let mut k: i32 = 0;
    while k < 2 {
        let a: String = s.clone();
        k = k + a.len() as i32;
    }
    let b: String = s;
    b.len() as i32 + k + n * 0
}
"#);
}

#[test]
fn try_into_ohne_try_from_lehnt_ab() {
    let src = r#"
struct Small { v: i32 }

fn score(n: i32) -> Result<i32, String> {
    let s: Small = n.try_into()?;
    Ok(s.v)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: i32 = score(n).unwrap_or(0);
    v
}
"#;
    fails(src, "keine 'try_from'-implementierung");
}

#[test]
fn fragezeichen_ohne_from_lehnt_ab() {
    let src = r#"
struct MyErr { msg: String }

fn inner(x: i32) -> Result<i32, i32> {
    if x < 0 { return Err(0 - x); }
    Ok(x * 2)
}

fn outer(x: i32) -> Result<i32, MyErr> {
    let v: i32 = inner(x)?;
    Ok(v + 1)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Ok(v) = outer(n) { r = v; }
    r
}
"#;
    fails(src, "kein 'From'-impl");
}

#[test]
fn unbekanntes_makro_lehnt_ab() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    n + unknown_macro!(2)
}
"#;
    fails(src, "unbekanntes makro");
}

#[test]
fn makro_arity_lehnt_ab() {
    let src = r#"
macro_rules! two {
    ($a:expr, $b:expr) => {
        $a + $b
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    two!(n)
}
"#;
    fails(src, "passen zu keiner regel");
}

#[test]
fn yield_now_ausserhalb_async_lehnt_ab() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    yield_now().await;
    n
}
"#;
    fails(src, "nur als 'yield_now().await'");
}

#[test]
fn while_let_tuple_mit_yield_lehnt_ab() {
    let src = r#"
fn pair(n: i32) -> Option<(i32, i32)> {
    if n > 0 { Some((n, n + 1)) } else { None }
}

async fn f(n: i32) -> i32 {
    let mut s: i32 = 0;
    while let Some((a, b)) = pair(n) {
        yield_now().await;
        s = s + a + b;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(f(n))
}
"#;
    fails(src, "while let mit tuple-muster und yield");
}
#[test]
fn join_mit_nicht_aufruf_lehnt_ab() {
    let src = r#"
async fn one(id: i32) -> i32 {
    let mut a: i32 = id;
    yield_now().await;
    a = a + 1;
    a
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(one(n), 2);
    a + b
}
"#;
    fails(src, "muss ein aufruf einer async-fn sein");
}

#[test]
fn join_als_wert_lehnt_ab() {
    let src = r#"
async fn one(id: i32) -> i32 {
    let mut a: i32 = id;
    yield_now().await;
    a = a + 1;
    a
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: i32 = join!(one(n), one(n));
    x
}
"#;
    fails(src, "nur als 'let (a, b) = join!");
}


#[test]
fn impl_mit_const_argument_ohne_const_struct_lehnt_ab() {
    let src = r#"struct Plain {
    x: i32,
}

impl Plain<4> {
    fn get(&self) -> i32 {
        self.x
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: Plain = Plain { x: n };
    p.get()
}
"#;
    fails(src, "unbekannten typ 'Plain$4'");
}
#[test]
fn array_laenge_ohne_const_parameter_lehnt_ab() {
    let src = r#"
struct Bad {
    data: [i32; M],
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    n
}
"#;
    fails(src, "const-parameter oder literales");
}

#[test]
fn const_argument_ohne_const_parameter_lehnt_ab() {
    let src = r#"
struct Plain {
    x: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: Plain<4> = Plain { x: n };
    p.x
}
"#;
    fails(src, "kein struct mit 'const'-parameter");
}

#[test]
fn async_string_return_lehnt_ab() {
    let src = r#"
async fn f(n: i32) -> String {
    yield_now().await;
    String::from("x")
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(f(n)).len() as i32 + n * 0
}
"#;
    fails(src, "rückgabetyp 'String' wird nicht unterstützt");
}
#[test]
fn loop_mit_innerem_break_aber_ohne_eigenen_lehnt_ab() {
    let src = r#"
async fn bad(n: i32) -> i32 {
    loop {
        while n > 0 { break; }
        yield_now().await;
    }
    n
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(bad(n))
}
"#;
    fails(src, "loop mit yield braucht ein 'break'");
}
#[test]
fn let_in_schleife_mit_yield_lehnt_ab() {
    let src = r#"
async fn f(n: i32) -> i32 {
    let mut i: i32 = 0;
    while i < n {
        let k: i32 = i * 2;
        yield_now().await;
        i = i + k;
    }
    i
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(f(n))
}
"#;
    fails(src, "let in einem block mit yield");
}

#[test]
fn let_im_if_mit_yield_lehnt_ab() {
    let src = r#"
async fn f(n: i32) -> i32 {
    let mut s: i32 = 0;
    if n > 0 {
        let k: i32 = n * 2;
        yield_now().await;
        s = k;
    } else {
        s = 1;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(f(n))
}
"#;
    fails(src, "let in einem block mit yield");
}
#[test]
fn async_vec_lokal_lehnt_ab() {
    let src = r#"
async fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    let mut s: i32 = 0;
    for x in v.iter() {
        s = s + *x;
        yield_now().await;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(f(n))
}
"#;
    fails(src, "nur skalare typen");
}

#[test]
fn let_in_for_mit_yield_lehnt_ab() {
    let src = r#"
async fn f(n: i32) -> i32 {
    let mut s: i32 = 0;
    for i in 0..n {
        let k: i32 = i * 2;
        yield_now().await;
        s = s + k;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(f(n))
}
"#;
    fails(src, "let in einem block mit yield");
}

#[test]
fn let_im_iflet_mit_yield_lehnt_ab() {
    let src = r#"
fn maybe(n: i32) -> Option<i32> {
    if n > 0 { Some(n) } else { None }
}

async fn f(n: i32) -> i32 {
    let mut s: i32 = 0;
    if let Some(x) = maybe(n) {
        let k: i32 = x * 2;
        yield_now().await;
        s = k;
    } else {
        s = 1;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(f(n))
}
"#;
    fails(src, "let in einem block mit yield");
}

#[test]
fn loop_mit_yield_ohne_break_lehnt_ab() {
    let src = r#"
async fn bad(n: i32) -> i32 {
    loop {
        yield_now().await;
        n = n + 1;
    }
    n
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(bad(n))
}
"#;
    fails(src, "loop mit yield braucht ein 'break'");
}

#[test]
fn break_ausserhalb_schleife_lehnt_ab() {
    let src = r#"
async fn bad(n: i32) -> i32 {
    if n > 0 { break; }
    yield_now().await;
    n
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(bad(n))
}
"#;
    fails(src, "'break' ausserhalb einer schleife");
}

#[test]
fn async_block_task_mit_aussen_mutation_lehnt_ab() {
    let src = r#"
async fn tick() -> i32 { let mut b: i32 = 1; yield_now().await; b }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: i32 = 0;
    let (a, b) = join!(async { m = m + 1; yield_now().await; m }, tick());
    a * 100 + b
}
"#;
    fails(src, "kann äußere variable 'm' nicht mutieren");
}
#[test]
fn async_block_task_mit_string_rueckgabe_lehnt_ab() {
    let src = r#"
async fn tick() -> i32 { let mut b: i32 = 1; yield_now().await; b }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(async { yield_now().await; "x" }, tick());
    a * 100 + b
}
"#;
    fails(src, "skalare rückgabe");
}

#[test]
fn async_block_task_ohne_tail_lehnt_ab() {
    let src = r#"
async fn tick() -> i32 { let mut b: i32 = 1; yield_now().await; b }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(async { yield_now().await; }, tick());
    a * 100 + b
}
"#;
    fails(src, "rumpf muss mit einem tail-ausdruck enden");
}

#[test]
fn async_return_ohne_wert_lehnt_ab() {
    let src = r#"
async fn f(n: i32) -> i32 {
    yield_now().await;
    if n < 0 { return; }
    n
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(f(n))
}
"#;
    fails(src, "'return;' ohne wert");
}

#[test]
fn async_enum_cmp_falscher_typ_lehnt_ab() {
    let src = r#"enum E {
    A,
    B,
}

enum F {
    A,
    B,
}

fn maybe_e(n: i32) -> Option<E> {
    if n > 0 { Some(E::B) } else { None }
}

async fn f(n: i32) -> i32 {
    let mut acc: i32 = 0;
    if let Some(k) = maybe_e(n) {
        yield_now().await;
        if k == F::A { acc = 2; } else { acc = 3; }
    } else {
        acc = 7;
    }
    acc
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(f(n))
}
"#;
    fails(src, "enum-vergleich: 'F::…' mit operand vom typ 'E'");
}


#[test]
fn async_iflet_struct_payload_mit_vec_feld_lehnt_ab() {
    let src = r#"struct Bad {
    xs: Vec<i32>,
    v: i32,
}

fn maybe_b(n: i32) -> Option<Bad> {
    if n > 0 {
        let mut xs: Vec<i32> = Vec::new();
        xs.push(n);
        Some(Bad { xs: xs, v: n })
    } else {
        None
    }
}

async fn f(n: i32) -> i32 {
    let mut acc: i32 = 0;
    if let Some(b) = maybe_b(n) {
        yield_now().await;
        acc = b.v;
    } else {
        acc = 7;
    }
    acc
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(f(n))
}
"#;
    fails(src, "nur mit skalaren/String-/enum-feldern");
}
#[test]
fn array_laenge_nicht_literal_lehnt_ab() {
    let src = r#"fn sum4(n: i32) -> [i32; n] {
    [n, n, n, n]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 4] = sum4(n);
    a[0]
}
"#;
    fails(src, "array-länge: unbekannter const-wert 'n'");
}

#[test]
fn const_enum_argument_ohne_const_parameter_lehnt_ab() {
    let src = r#"
enum Plain {
    A,
    B,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: Plain<4> = Plain::A;
    match p {
        Plain::A => 1 + n * 0,
        Plain::B => 2,
    }
}
"#;
    fails(src, "kein enum mit 'const'-parameter gefunden");
}

#[test]
fn const_fn_turbofish_ohne_const_parameter_lehnt_ab() {
    let src = r#"
fn plain(n: i32) -> i32 {
    n + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    plain::<3>(n)
}
"#;
    fails(src, "kein fn mit 'const'-parameter gefunden");
}

#[test]
fn const_fn_ohne_turbofish_lehnt_ab() {
    let src = r#"
fn addn<const N: usize>(x: i32) -> i32 {
    x + N as i32
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    addn(n)
}
"#;
    fails(src, "unbekannte funktion 'addn'");
}

#[test]
fn array_literal_laenge_passt_nicht_lehnt_ab() {
    let src = r#"const K: usize = 2;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; K + 1] = [n, 1];
    a[0] + a[1]
}
"#;
    fails(src, "array-länge 3 erwartet, 2 elemente angegeben");
}

#[test]
fn const_param_laenge_mismatch_lehnt_ab() {
    let src = r#"fn build<const N: usize>(x: i32) -> i32 {
    let a: [i32; N] = [x, 1, 2];
    a.len() as i32 + a[0]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    build::<2>(n)
}
"#;
    fails(src, "array-länge 2 erwartet (const N=2), 3 elemente angegeben");
}

#[test]
fn array_argument_laenge_mismatch_lehnt_ab() {
    let src = r#"fn take3(a: [i32; 3]) -> i32 {
    a[0] + a[1] + a[2]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    take3([n, 1])
}
"#;
    fails(src, "argument 0: array-länge 3 erwartet, 2 elemente angegeben");
}

#[test]
fn array_rueckgabe_laenge_mismatch_lehnt_ab() {
    let src = r#"fn make3(n: i32) -> [i32; 3] {
    [n, 1, 2]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 2] = make3(n);
    a[0]
}
"#;
    fails(src, "rückgabe-array-länge 2 erwartet, fn 'make3' liefert 3");
}

#[test]
fn array_variable_laenge_mismatch_lehnt_ab() {
    let src = r#"fn pass3(a: [i32; 3]) -> i32 {
    let b: [i32; 2] = a;
    b[0]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 3] = [n, 1, 2];
    pass3(a)
}
"#;
    fails(src, "variable 'a' hat array-länge 3, 2 erwartet");
}

#[test]
fn partial_ord_vec_option_enum_ohne_derive_lehnt_ab() {
    let src = r#"enum K { A, B }
#[derive(PartialEq, PartialOrd)]
struct V { xs: Vec<Option<K>> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut x: V = V { xs: Vec::new() };
    let mut y: V = V { xs: Vec::new() };
    x.xs.push(Some(K::A));
    y.xs.push(Some(K::B));
    if x < y { 1 } else { 0 }
}
"#;
    fails(src, "enum 'K' erfordert derive(PartialOrd)");
}

#[test]
fn slice_deref_mut_compound_ohne_vec_lehnt_ab() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct W { a: i32 }
impl Deref for W {
    type Target = i32;
    fn deref(&self) -> &i32 { &self.a }
}
impl DerefMut for W {
    fn deref_mut(&mut self) -> &mut i32 { &mut self.a }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut w: W = W { a: n };
    (*w)[0] += 1;
    w.a
}
"#;
    fails(src, "typ hat kein slice-DerefMut auf ein Vec-feld");
}

#[test]
fn dyn_ref_struct_field_ohne_impl_lehnt_ab() {
    let src = r#"trait Shape { fn area(&self) -> i32; }
struct Sq { s: i32 }
impl Shape for Sq { fn area(&self) -> i32 { self.s * self.s } }
struct Foo { q: i32 }
struct Holder<'a> { sh: &'a dyn Shape, z: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let f: Foo = Foo { q: n };
    let h: Holder = Holder { sh: &f, z: 1 };
    h.sh.area() + h.z
}
"#;
    fails(src, "dyn 'Shape': 'Foo' implementiert den trait nicht");
}

#[test]
fn typecheck_fehler_span_position() {
    let src = "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let x: i32 = foo;\n    x\n}\n";
    let e = compiler::compile(src).err().expect("muss scheitern");
    assert_eq!(e.phase, compiler::PHASE_TYPECHECK, "{}", e.msg);
    assert_eq!(e.line, 2, "funktions-position ({}:{}: {})", e.line, e.col, e.msg);
    assert_eq!(e.col, 19, "funktions-name 'run' ({}:{}: {})", e.line, e.col, e.msg);
    assert_eq!(e.len, 3, "span-laenge 'run' ({}:{}: {})", e.line, e.col, e.msg);
    let src2 = "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let b: bool = n;\n    0\n}\n";
    let e2 = compiler::compile(src2).err().expect("muss scheitern");
    assert_eq!(e2.phase, compiler::PHASE_TYPECHECK, "{}", e2.msg);
    assert_eq!(e2.line, 2, "funktions-position fuer let-fehler: {}", e2.msg);
    assert_eq!(e2.col, 19);
    assert_eq!(e2.len, 3);
    let src3 = "struct D { v: i32 }\nimpl Drop for D {\n    fn drop(&mut self) {\n    }\n}\n#[derive(Clone, Copy)]\nstruct C { v: i32 }\nimpl Drop for C {\n    fn drop(&mut self) {\n    }\n}\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    n\n}\n";
    let e3 = compiler::compile(src3).err().expect("muss scheitern");
    assert_eq!(e3.phase, compiler::PHASE_TYPECHECK, "{}", e3.msg);
    assert_eq!(e3.line, 7, "typdeklaration C: {}", e3.msg);
    assert_eq!(e3.col, 8);
    assert_eq!(e3.len, 1);
}

#[test]
fn parse_fehler_span_laenge() {
    let src = "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { if n == { 1 } else { 2 } }\n";
    let e = compiler::compile(src).err().expect("muss scheitern");
    assert_eq!(e.phase, compiler::PHASE_PARSE, "{}", e.msg);
    assert_eq!(e.len, 4, "keyword 'else' ({}:{}: {})", e.line, e.col, e.msg);
    let src2 = "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { let x: i32 = == n; x }\n";
    let e2 = compiler::compile(src2).err().expect("muss scheitern");
    assert_eq!(e2.phase, compiler::PHASE_PARSE, "{}", e2.msg);
    assert_eq!(e2.len, 2, "operator '==' ({}:{}: {})", e2.line, e2.col, e2.msg);
    let src3 = "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n + }\n";
    let e3 = compiler::compile(src3).err().expect("muss scheitern");
    assert_eq!(e3.phase, compiler::PHASE_PARSE, "{}", e3.msg);
    assert_eq!(e3.len, 1, "'}}' ({}:{}: {})", e3.line, e3.col, e3.msg);
}

#[test]
fn variablenname_suggestion_meinten_sie() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let name: i32 = n;
    let x: i32 = naem + 1;
    x
}
"#;
    fails(src, "meinten Sie 'name'?");
    fails(src, "in fn 'run'");
}

#[test]
fn funktionsname_suggestion_meinten_sie() {
    let src = r#"fn helper(a: i32) -> i32 {
    a + 1
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    helpr(n)
}
"#;
    fails(src, "meinten Sie 'helper'?");
    fails(src, "in fn 'run'");
}

#[test]
fn variablenname_suggestion_bei_keinem_treffer() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    zzz + n
}
"#;
    fails(src, "unbekannte variable 'zzz' (in fn 'run'");
    assert!(!format!("{:?}", compiler::compile(src).err()).contains("meinten Sie"));
}

#[test]
fn feldname_suggestion_meinten_sie() {
    let src = r#"struct P { v: i32, name: String }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { v: n, name: String::from("a") };
    p.nmae.len() as i32
}
"#;
    fails(src, "meinten Sie 'name'?");
}

#[test]
fn feldname_suggestion_bei_keinem_treffer() {
    let src = r#"struct P { v: i32, name: String }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { v: n, name: String::from("a") };
    p.zzz.len() as i32
}
"#;
    fails(src, "unbekanntes feld 'zzz' (fn");
}

#[test]
fn mut_ref_nicht_dyn_feld_lehnt_ab() {
    let src = r#"struct V { a: &mut i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    n
}
"#;
    fails(src, "&mut feld nur für dyn unterstützt");
}

#[test]
fn dyn_struct_field_ohne_impl_lehnt_ab() {
    let src = r#"trait Shape { fn area(&self) -> i32; }
struct Sq { s: i32 }
impl Shape for Sq { fn area(&self) -> i32 { self.s * self.s } }
struct Foo { q: i32 }
struct Box2 { sh: Box<dyn Shape> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: Box2 = Box2 { sh: Box::new(Foo { q: n }) };
    b.sh.area()
}
"#;
    fails(src, "dyn 'Shape': 'Foo' implementiert den trait nicht");
}

#[test]
fn dyn_struct_field_quelle_lehnt_ab() {
    let src = r#"trait Shape { fn area(&self) -> i32; }
struct Sq { s: i32 }
impl Shape for Sq { fn area(&self) -> i32 { self.s * self.s } }
struct Box2 { sh: Box<dyn Shape> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut b: Box2 = Box2 { sh: Box::new(Sq { s: n }) };
    b.sh = Box::new(n);
    b.sh.area()
}
"#;
    fails(src, "dyn-feld-quelle ist keine struct-variable");
}

#[test]
fn slice_deref_mut_range_string_typ_lehnt_ab() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct S { ss: Vec<String> }
impl Deref for S {
    type Target = [String];
    fn deref(&self) -> &[String] { &self.ss }
}
impl DerefMut for S {
    fn deref_mut(&mut self) -> &mut [String] { &mut self.ss[1..3] }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: S = S { ss: Vec::new() };
    s.ss.push(String::from("a"));
    s.ss.push(String::from("b"));
    s.ss.push(String::from("c"));
    (*s)[0] = 5;
    s.ss[1].len() as i32
}
"#;
    fails(src, "string-operand nötig");
}

#[test]
fn dyn_dispatch_argumentanzahl_lehnt_ab() {
    let src = r#"trait Shape { fn scaled(&self, k: i32) -> i32; }
struct Sq { s: i32 }
impl Shape for Sq { fn scaled(&self, k: i32) -> i32 { self.s * k } }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let sq: Sq = Sq { s: n };
    let a: &dyn Shape = &sq;
    a.scaled()
}
"#;
    fails(src, "dyn-dispatch: 'scaled' erwartet 1 argument(e), 0 gegeben");
}

#[test]
fn dyn_dispatch_argumenttyp_lehnt_ab() {
    let src = r#"trait Shape { fn scaled(&self, k: i32) -> i32; }
struct Sq { s: i32 }
impl Shape for Sq { fn scaled(&self, k: i32) -> i32 { self.s * k } }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let sq: Sq = Sq { s: n };
    let a: &dyn Shape = &sq;
    a.scaled(1.5)
}
"#;
    fails(src, "dyn-dispatch: argument 1 ist 'f64', 'i32' erwartet");
}

#[test]
fn slice_deref_mut_subslice_vecvec_typ_lehnt_ab() {
    let src = r#"struct S { vs: Vec<Vec<i32>> }
impl std::ops::Deref for S {
    type Target = [Vec<i32>];
    fn deref(&self) -> &[Vec<i32>] { &self.vs }
}
impl std::ops::DerefMut for S {
    fn deref_mut(&mut self) -> &mut [Vec<i32>] { &mut self.vs[1..3] }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: S = S { vs: Vec::new() };
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    s.vs.push(a);
    (*s)[0] = 5;
    s.vs[1][0]
}
"#;
    fails(src, "struct-literal oder struct-variable als vec-element nötig");
}

#[test]
fn slice_deref_mut_subslice_named_typ_lehnt_ab() {
    let src = r#"struct P { v: i32 }
struct S { ps: Vec<P> }
impl std::ops::Deref for S {
    type Target = [P];
    fn deref(&self) -> &[P] { &self.ps }
}
impl std::ops::DerefMut for S {
    fn deref_mut(&mut self) -> &mut [P] { &mut self.ps[1..3] }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: S = S { ps: Vec::new() };
    s.ps.push(P { v: n });
    s.ps.push(P { v: n + 1 });
    s.ps.push(P { v: n + 2 });
    (*s)[0] = 5;
    s.ps[1].v
}
"#;
    fails(src, "struct-literal oder struct-variable als vec-element nötig");
}

#[test]
fn slice_deref_mut_ohne_impl_lehnt_ab() {
    let src = r#"struct V { xs: Vec<i32> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: V = V { xs: Vec::new() };
    v.xs.push(n);
    (*v)[0] = 5;
    v.xs[0]
}
"#;
    fails(src, "typ hat kein slice-DerefMut auf ein Vec-feld (impl fehlt");
}

#[test]
fn slice_deref_mut_auf_nicht_vec_lehnt_ab() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct V { a: i32 }
impl Deref for V {
    type Target = i32;
    fn deref(&self) -> &i32 { &self.a }
}
impl DerefMut for V {
    fn deref_mut(&mut self) -> &mut i32 { &mut self.a }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: V = V { a: n };
    (*v)[0] = 5;
    v.a
}
"#;
    fails(src, "typ hat kein slice-DerefMut auf ein Vec-feld (impl fehlt oder ziel ist kein Vec");
}

#[test]
fn partial_ord_struct_vec_vec_feld_lehnt_ab() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct V { xs: Vec<Vec<i32>> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut x: V = V { xs: Vec::new() };
    let mut y: V = V { xs: Vec::new() };
    let mut x1: Vec<i32> = Vec::new();
    x1.push(n);
    let mut y1: Vec<i32> = Vec::new();
    y1.push(n + 1);
    x.xs.push(x1);
    y.xs.push(y1);
    if x < y { 1 } else { 0 }
}
"#;
    fails(src, "'<' auf Vec<@vvec(i32)>-feldern nicht unterstützt");
}

#[test]
fn partial_ord_vec_struct_ohne_derive_lehnt_ab() {
    let src = r#"struct P { a: i32 }
#[derive(PartialEq, PartialOrd)]
struct V { xs: Vec<P> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut x: V = V { xs: Vec::new() };
    let mut y: V = V { xs: Vec::new() };
    x.xs.push(P { a: n });
    y.xs.push(P { a: n + 1 });
    if x < y { 1 } else { 0 }
}
"#;
    fails(src, "vergleich erfordert derive(PartialOrd)");
}

#[test]
fn partial_ord_vec_option_struct_mit_vec_feld_lehnt_ab() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct P { a: i32, ys: Vec<i32> }
#[derive(PartialEq, PartialOrd)]
struct V { xs: Vec<Option<P>> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut x: V = V { xs: Vec::new() };
    let mut y: V = V { xs: Vec::new() };
    x.xs.push(Some(P { a: n, ys: Vec::new() }));
    y.xs.push(Some(P { a: n + 1, ys: Vec::new() }));
    if x < y { 1 } else { 0 }
}
"#;
    fails(src, "Vec-Feld in Vec<Struct> nicht '<'-fähig");
}

#[test]
fn partial_ord_vec_struct_mit_vec_feld_lehnt_ab() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct P { a: i32, xs: Vec<i32> }
#[derive(PartialEq, PartialOrd)]
struct V { xs: Vec<P> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut x: V = V { xs: Vec::new() };
    let mut y: V = V { xs: Vec::new() };
    x.xs.push(P { a: n, xs: Vec::new() });
    y.xs.push(P { a: n + 1, xs: Vec::new() });
    if x < y { 1 } else { 0 }
}
"#;
    fails(src, "Vec-Feld in Vec<Struct> nicht '<'-fähig");
}

#[test]
fn partial_ord_vec_vec_feld_lehnt_ab() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct V { xs: Vec<Vec<i32>> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut x: V = V { xs: Vec::new() };
    let mut y: V = V { xs: Vec::new() };
    x.xs.push(vec![n]);
    y.xs.push(vec![n + 1]);
    if x < y { 1 } else { 0 }
}
"#;
    fails(src, "'<' auf Vec<@vvec(i32)>-feldern nicht unterstützt");
}

#[test]
fn partial_ord_enum_option_vec_payload_lehnt_ab() {
    let src = r#"enum K2 { A, B(i32) }
#[derive(PartialEq, PartialOrd)]
enum K { A, B(Vec<Vec<K2>>) }
#[derive(PartialEq, PartialOrd)]
enum E { A, B(Option<Vec<K>>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut i1: Vec<K2> = Vec::new();
    i1.push(K2::B(n));
    let mut i2: Vec<K2> = Vec::new();
    i2.push(K2::B(n + 1));
    let mut xs: Vec<K> = Vec::new();
    xs.push(K::B(vec![i1]));
    let mut ys: Vec<K> = Vec::new();
    ys.push(K::B(vec![i2]));
    let x: E = E::B(Some(xs));
    let y: E = E::B(Some(ys));
    if x < y { 1 } else { 0 }
}
"#;
    fails(src, "typ 'K2': vergleich erfordert derive(PartialOrd)");
}

#[test]
fn partial_ord_enum_vec_payload_lehnt_ab() {
    let src = r#"enum K2 { A, B(i32) }
#[derive(PartialEq, PartialOrd)]
enum K { A, B(Vec<Vec<K2>>) }
#[derive(PartialEq, PartialOrd)]
enum E { A, B(Vec<K>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut i1: Vec<K2> = Vec::new();
    i1.push(K2::B(n));
    let mut i2: Vec<K2> = Vec::new();
    i2.push(K2::B(n + 1));
    let mut xs: Vec<K> = Vec::new();
    xs.push(K::B(vec![i1]));
    let mut ys: Vec<K> = Vec::new();
    ys.push(K::B(vec![i2]));
    let x: E = E::B(xs);
    let y: E = E::B(ys);
    if x < y { 1 } else { 0 }
}
"#;
    fails(src, "typ 'K2': vergleich erfordert derive(PartialOrd)");
}

#[test]
fn partial_ord_ohne_derive_lehnt_ab() {
    let src = r#"struct P { a: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: P = P { a: n };
    let y: P = P { a: n + 1 };
    if x < y { 1 } else { 0 }
}
"#;
    fails(src, "typ 'P': vergleich erfordert derive(PartialOrd)");
}

#[test]
fn bound_clone_ohne_derive_lehnt_ab() {
    let src = r#"struct NC { x: i32 }
fn f<T: Clone>(x: T) -> i32 { 1 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(NC { x: n }) }
"#;
    fails(src, "typ 'NC' implementiert 'Clone' nicht");
}

#[test]
fn bound_partial_eq_ohne_derive_lehnt_ab() {
    let src = r#"struct P { x: i32 }
fn same<T: PartialEq>(a: T, b: T) -> bool { a == b }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    if same(P { x: n }, P { x: n }) { 1 } else { 0 }
}
"#;
    fails(src, "typ 'P' implementiert 'PartialEq' nicht");
}

#[test]
fn bound_partial_ord_ohne_derive_lehnt_ab() {
    let src = r#"struct P { x: i32 }
fn f<T: PartialOrd>(x: T) -> i32 { 1 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(P { x: n }) }
"#;
    fails(src, "typ 'P' implementiert 'PartialOrd' nicht");
}

#[test]
fn bound_copy_ohne_derive_lehnt_ab() {
    let src = r#"struct P { x: i32 }
fn f<T: Copy>(x: T) -> T { x }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { let p = f(P { x: n }); p.x }
"#;
    fails(src, "typ 'P' implementiert 'Copy' nicht");
}

#[test]
fn array_call_variable_laenge_mismatch_lehnt_ab() {
    let src = r#"fn take3(a: [i32; 3]) -> i32 {
    a[0]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 2] = [n, 1];
    take3(a)
}
"#;
    fails(src, "argument 0: variable 'a' hat array-länge 2, 3 erwartet");
}

#[test]
fn array_call_rueckgabe_laenge_mismatch_lehnt_ab() {
    let src = r#"fn make2(n: i32) -> [i32; 2] {
    [n, 1]
}

fn take3(a: [i32; 3]) -> i32 {
    a[0]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    take3(make2(n))
}
"#;
    fails(src, "argument 0: rückgabe-array-länge 3 erwartet, fn 'make2' liefert 2");
}

#[test]
fn array_laenge_division_durch_null_lehnt_ab() {
    let src = r#"const K: usize = 6;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; K / 0] = [n, 1, 2];
    a[0]
}
"#;
    fails(src, "array-länge: division durch null");
}

#[test]
fn array_laenge_negativ_lehnt_ab() {
    let src = r#"const K: usize = 2;
const M: usize = 6;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; K - M] = [n, 1];
    a[0]
}
"#;
    fails(src, "array-länge muss nicht negativ sein");
}

#[test]
fn option_vec_unbekannter_elementtyp_lehnt_ab() {
    let src = r#"
fn maybe(n: i32) -> Option<Vec<Q>> {
    None
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = maybe(n) {
        r = v.len() as i32;
    }
    r
}
"#;
    fails(src, "option vec-elem-typ 'Q' unbekannt");
}

#[test]
fn option_if_zweig_ohne_wert_lehnt_ab() {
    let src = r#"fn f(n: i32) -> Option<i32> {
    if n > 0 {
        let mut a: i32 = n;
        a = a + 1;
    } else {
        None
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Some(a) = f(n) {
        r = a;
    }
    r
}
"#;
    fails(src, "option-if-zweig braucht wert");
}

#[test]
fn heap_bases_nicht_funktionsuebergreifend() {
    let src = r#"
fn a(n: i32) -> i32 {
    let mut h: BinaryHeap<i32> = BinaryHeap::new();
    h.push(n);
    let mut r: i32 = 0;
    if let Some(x) = h.peek() {
        r = *x;
    }
    r
}

fn b(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    let mut r: i32 = 0;
    if let Some(x) = v.peek() {
        r = *x;
    }
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    a(n) + b(n)
}
"#;
    fails(src, "'peek' nur für BinaryHeap-variablen");
}

#[test]
fn string_map_closure_return_nur_im_block_lehnt_ab() {
    let src = r#"fn make(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = make(n);
    let w: Vec<String> = v
        .iter()
        .map(|x| if *x > 0 { return format!("a"); } else { format!("b") })
        .collect();
    w.len() as i32
}
"#;
    fails(src, "nur im block-body");
}

#[test]
fn for_map_mit_enumerate_lehnt_ab() {
    let src = r#"fn make() -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = make();
    let mut s: i32 = 0;
    for (i, x) in v.iter().enumerate().map(|y| *y) {
        s = s + i + x;
    }
    s + n * 0
}
"#;
    fails(src, "enumerate' zusammen mit map/filter");
}

#[test]
fn for_filter_mit_take_lehnt_ab() {
    let src = r#"fn make() -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = make();
    let mut s: i32 = 0;
    for x in v.iter().filter(|y| **y > 0).take(2) {
        s = s + *x;
    }
    s + n * 0
}
"#;
    fails(src, "take/skip zusammen mit map/filter");
}

#[test]
fn macro_repetition_mehrere_metavariablen_lehnt_ab() {
    let src = r#"macro_rules! bad {
    ($($x:expr, $y:expr),*) => {
        $($x),*
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    bad!(n, 1)
}
"#;
    fails(src, "repetition mit mehreren metavariablen");
}

#[test]
fn format_exp_spec_nur_fuer_floats() {
    let src = r#"fn f(n: i32) -> i32 {
    let s: String = format!("{:.2e}", n);
    s.len() as i32
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    f(n)
}
"#;
    fails(src, "nur für f32/f64-argumente unterstützt");
}

#[test]
fn format_float_zero_flag_compile_fail() {
    let src = r#"fn f(n: i32) -> i32 {
    let x: f64 = 1.5;
    let s: String = format!("{:08}", x);
    s.len() as i32 + n
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    f(n)
}
"#;
    fails(src, "zero-flag");
}

#[test]
fn dyn_mut_ohne_mut_variable_lehnt_ab() {
    let src = r#"trait Bump {
    fn bump(&mut self);
}

struct A {
    x: i32,
}

impl Bump for A {
    fn bump(&mut self) {
        self.x = self.x + 1;
    }
}

fn do_bump(b: &mut dyn Bump) {
    b.bump();
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: A = A { x: n };
    do_bump(&mut a);
    a.x
}
"#;
    fails(src, "nicht mutable");
}

#[test]
fn dyn_in_methode_lehnt_ab() {
    let src = r#"trait Speak {
    fn speak(&self) -> i32;
}

struct A {
    x: i32,
}

impl A {
    fn use_it(&self, s: &dyn Speak) -> i32 {
        s.speak()
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: A = A { x: n };
    a.use_it(&a)
}
"#;
    fails(src, "dyn-trait-parameter in methoden nicht unterstützt");
}

#[test]
fn generisches_struct_argument_aus_aufruf() {
    let src = r#"struct P {
    x: i32,
}

fn mk(n: i32) -> P {
    P { x: n }
}

fn idp<T>(v: T) -> T {
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: P = idp(mk(n));
    b.x
}
"#;
    compiler::compile(src).expect("generisches argument aus aufruf");
}

#[test]
fn for_chain_unterschiedliche_elemente_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    let mut b: Vec<String> = Vec::new();
    b.push(format!("x"));
    let mut s: i32 = 0;
    for x in a.iter().chain(b.iter()) {
        s = s + x;
    }
    s
}
"#;
    fails(src, "alle quellen brauchen denselben element-typ");
}

#[test]
fn for_chain_mit_range_quelle_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    let mut s: i32 = 0;
    for x in a.iter().chain(0..3) {
        s = s + x;
    }
    s
}
"#;
    fails(src, "for-chain: quelle 1 nicht unterstützt");
}

#[test]
fn chain_collect_mit_anderem_elementtyp_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    let mut b: Vec<i32> = Vec::new();
    b.push(3);
    let w: Vec<String> = a.iter().chain(b.iter()).collect();
    w.len() as i32
}
"#;
    fails(src, "chain-collect mit anderem elementtyp");
}

#[test]
fn chain_map_collect_named_ziel_lehnt_ab() {
    let src = r#"struct P {
    x: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    let mut b: Vec<i32> = Vec::new();
    b.push(3);
    let w: Vec<P> = a
        .iter()
        .chain(b.iter())
        .map(|x| P { x: *x })
        .collect();
    let mut s: i32 = 0;
    for p in w.iter() {
        s = s + p.x;
    }
    s
}
"#;
    fails(src, "vec-zuweisung in 'w'");
}

#[test]
fn macro_literal_fragment_lehnt_ab() {
    let src = r#"macro_rules! add_lit {
    ($a:literal, $b:literal) => {
        $a + $b
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    add_lit!(n, 5)
}
"#;
    fails(src, "passt nicht zu ':literal'");
}

#[test]
fn macro_fragment_unbekannt_lehnt_ab() {
    let src = r#"macro_rules! bad {
    ($x:foo) => {
        $x
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    bad!(n)
}
"#;
    fails(src, "fragment ':foo' wird nicht unterstützt");
}

#[test]
fn macro_ohne_fragment_lehnt_ab() {
    let src = r#"macro_rules! bad {
    ($x) => {
        $x + 1
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    bad!(n)
}
"#;
    fails(src, "braucht ein fragment");
}

#[test]
fn named_bound_methode_fehlt_lehnt_ab() {
    let src = r#"trait Getter {
    fn get(&self) -> i32;
}

struct R {
    z: i32,
}

fn twice<T: Getter>(v: T) -> i32 {
    v.get() * 2
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: R = R { z: n };
    twice(r)
}
"#;
    fails(src, "methode 'get' fehlt");
}

#[test]
fn named_bound_unbekannt_lehnt_ab() {
    let src = r#"struct R {
    z: i32,
}

fn f<T: Nope>(v: T) -> i32 {
    v.z
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: R = R { z: n };
    f(r)
}
"#;
    fails(src, "bound 'Nope' wird nicht unterstützt");
}

#[test]
fn chain_rev_mit_take_lehnt_ab() {
    let src = r#"fn make(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: Vec<i32> = make(n);
    let mut b: Vec<i32> = Vec::new();
    b.push(3);
    let mut s: i32 = 0;
    for x in a.iter().chain(b.iter()).rev().take(1) {
        s = s + *x;
    }
    s
}
"#;
    fails(src, "take'/'skip' zusammen mit 'rev'");
}

#[test]
fn chain_rev_sum_mit_take_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    let mut b: Vec<i32> = Vec::new();
    b.push(3);
    a.iter().chain(b.iter()).rev().take(1).sum()
}
"#;
    fails(src, "take/skip zusammen mit rev nicht unterstützt");
}

#[test]
fn filter_collect_mit_anderem_elementtyp_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    let w: Vec<String> = a.iter().filter(|x| **x > 0).collect();
    w.len() as i32
}
"#;
    fails(src, "filter-collect mit anderem elementtyp");
}

#[test]
fn bound_copy_mit_string_feld_lehnt_ab() {
    let src = r#"struct P {
    x: i32,
    s: String,
}

fn cp<T: Copy>(v: T) -> T {
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: n, s: format!("a") };
    let q: P = cp(p);
    q.x
}
"#;
    fails(src, "ist nicht Copy");
}

#[test]
fn bound_ord_mit_float_feld_lehnt_ab() {
    let src = r#"struct P {
    x: f64,
    y: i32,
}

fn passthru<T: Ord>(v: T) -> T {
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: 1.5, y: n };
    let q: P = passthru(p);
    q.y
}
"#;
    fails(src, "ist nicht Ord");
}

#[test]
fn bound_ord_mit_vec_float_lehnt_ab() {
    let src = r#"struct V {
    x: i32,
    items: Vec<f64>,
}

fn passthru<T: Ord>(v: T) -> T {
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: V = V { x: n, items: Vec::new() };
    let q: V = passthru(p);
    q.x
}
"#;
    fails(src, "Vec<f64> ist nicht Ord");
}

#[test]
fn bound_default_enum_ohne_default_lehnt_ab() {
    let src = r#"enum E {
    A,
    B(i32),
}

fn dummy<T: Default>(v: T) -> i32 {
    1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e: E = E::A;
    dummy(e) + n
}
"#;
    fails(src, "#[default]-variante");
}

#[test]
fn bound_partial_eq_mit_vec_named_feld_lehnt_ab() {
    let src = r#"struct Pt {
    x: i32,
}

enum K {
    A,
    S(&str),
}

struct P {
    x: i32,
    o: Option<K>,
}

struct Q {
    v: Vec<P>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: Q = Q { v: Vec::new() };
    let q: Q = Q { v: Vec::new() };
    same(p, q) as i32
}
"#;
    fails(src, "Vec<P> ist nicht PartialEq-fähig");
}

#[test]
fn bound_partial_eq_option_enum_payload_lehnt_ab() {
    let src = r#"struct Pt {
    x: i32,
}

enum K {
    A,
    S(&str),
}

struct Q {
    k: Option<K>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: Q = Q { k: None };
    let q: Q = Q { k: None };
    same(p, q) as i32
}
"#;
    fails(src, "Option<K> ist nicht PartialEq-fähig");
}

#[test]
fn bound_partial_eq_enum_string_payload_lehnt_ab() {
    let src = r#"struct Pt {
    x: i32,
}

enum E {
    A,
    S(&str),
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: E = E::A;
    let b: E = E::A;
    same(a, b) as i32 + n
}
"#;
    fails(src, "mit String-/Vec-/Custom-payload ist nicht PartialEq-fähig");
}

#[test]
fn block_init_ohne_tail_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = { let mut k: i32 = 0; };
    a + n
}
"#;
    fails(src, "block-init braucht einen wert-ausdruck");
}

#[test]
fn bound_partial_eq_mit_vec_enum_string_payload_lehnt_ab() {
    let src = r#"struct Pt {
    x: i32,
}

enum E {
    A,
    S(&str),
}

struct Q {
    v: Vec<E>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: Q = Q { v: Vec::new() };
    let q: Q = Q { v: Vec::new() };
    same(p, q) as i32
}
"#;
    fails(src, "Vec<E> ist nicht PartialEq-fähig");
}

#[test]
fn const_init_nicht_const_fn_lehnt_ab() {
    let src = r#"fn nope(x: i32) -> i32 {
    x
}

const E: i32 = nope(1);

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    E + n
}
"#;
    fails(src, "ist keine const fn");
}

#[test]
fn const_enum_payload_arity_lehnt_ab() {
    let src = r#"enum Color {
    R,
    B(i32),
}

const fn score(c: Color) -> i32 {
    match c {
        Color::R => 1,
        Color::B(x) => x + 3,
    }
}

const X: i32 = score(Color::B(1, 2));

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    X + n
}
"#;
    fails(src, "erwartet 1 werte, 2 angegeben");
}

#[test]
fn macro_repetition_plus_ohne_argument_lehnt_ab() {
    let src = r#"macro_rules! sum_plus {
    ($($x:expr),+) => {
        0 $( + $x )+
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    sum_plus!()
}
"#;
    fails(src, "passen zu keiner regel");
}

#[test]
fn concat_nicht_literal_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = concat!(n, "x");
    s.len() as i32 + n
}
"#;
    fails(src, "kein literales argument");
}

#[test]
fn static_mut_nur_skalar_lehnt_ab() {
    let src = r#"static mut TEXT: String = String::from("x");

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    n
}
"#;
    fails(src, "static mut nur für i32/i64/f32/f64/bool");
}

#[test]
fn string_const_ohne_literal_lehnt_ab() {
    let src = r#"const BAD: &str = 5;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    n
}
"#;
    fails(src, "string-const nur mit string-literal");
}

#[test]
fn inline_mod_cfg_feature_lehnt_ab() {
    let src = r#"#[cfg(feature = "x")]
mod extra {
    pub fn f() -> i32 {
        1
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    n
}
"#;
    fails(src, "nur als cfg(test)/cfg(not(test))");
}

#[test]
fn drop_verwendung_danach_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = format!("x");
    drop(s);
    let l: i32 = s.len() as i32;
    l + n
}
"#;
    fails(src, "verwendung nach move");
}

#[test]
fn mem_swap_ohne_mut_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = n;
    let mut b: i32 = 10;
    std::mem::swap(&mut a, &mut b);
    a + b
}
"#;
    fails(src, "braucht mut-variablen");
}

#[test]
fn mem_take_ohne_mut_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = format!("x");
    let old: String = std::mem::take(&mut s);
    old.len() as i32 + n
}
"#;
    fails(src, "mem::take braucht eine mut-variable");
}

#[test]
fn maybe_uninit_nicht_skalar_lehnt_ab() {
    let src = r#"use std::mem::MaybeUninit;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: MaybeUninit<String> = MaybeUninit::uninit();
    let v = unsafe { x.assume_init() };
    v.len() as i32 + n
}
"#;
    fails(src, "MaybeUninit nur für skalare typen");
}

#[test]
fn maybe_uninit_write_ohne_mut_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let y: i32 = 0;
    y.write(n);
    y + n
}
"#;
    fails(src, "braucht eine mut-variable");
}

#[test]
fn float_from_bits_falscher_argumenttyp_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: f64 = f64::from_bits(1.5);
    v as i32 + n
}
"#;
    fails(src, "erwartet ein argument vom typ 'i64'");
}

#[test]
fn float_to_bits_falscher_ergebnis_typ_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let f: f32 = 1.0f32;
    let b: i64 = f.to_bits();
    b as i32 + n
}
"#;
    fails(src, "'to_bits' ergibt 'i32', anderer typ erwartet");
}

#[test]
fn mul_add_falscher_argumenttyp_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let f: f32 = 1.0f32;
    let v: f32 = f.mul_add(2.0f64, 1.0f64);
    v as i32 + n
}
"#;
    fails(src, "'mul_add' erwartet argumente vom typ 'f32'");
}

#[test]
fn inner_attribute_feature_lehnt_ab() {
    let src = r#"#![feature(never_type)]

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    n
}
"#;
    fails(src, "wird auf stable rustc abgelehnt");
}

#[test]
fn count_ones_falscher_ergebnis_typ_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: i32 = n;
    let b: i64 = x.count_ones();
    b as i32
}
"#;
    fails(src, "'count_ones' ergibt 'i32', anderer typ erwartet");
}

#[test]
fn reverse_bits_falscher_ergebnis_typ_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: i32 = n;
    let b: i64 = x.reverse_bits();
    b as i32
}
"#;
    fails(src, "'reverse_bits' ergibt 'i32', anderer typ erwartet");
}

#[test]
fn unsigned_abs_falscher_ergebnis_typ_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: i32 = n;
    let b: i64 = x.unsigned_abs();
    b as i32
}
"#;
    fails(src, "'unsigned_abs' ergibt 'i32', anderer typ erwartet");
}

#[test]
fn checked_add_falscher_argumenttyp_lehnt_ab() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: i32 = n;
    let y: i64 = 2;
    let mut r: i32 = 0;
    if let Some(v) = x.checked_add(y) {
        r = v;
    }
    r
}
"#;
    fails(src, "'checked_add' erwartet ein argument vom typ 'i32'");
}

#[test]
fn e0509_drop_partial_move_lehnt_ab() {
    let s1 = r#"enum E2 { A, B(String) }
impl Drop for E2 { fn drop(&mut self) {} }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e: E2 = E2::B(String::from("a"));
    let mut r: i32 = 0;
    match e { E2::A => {}, E2::B(x) => { r = x.len() as i32; } }
    r + n * 0
}
"#;
    fails(s1, "E0509");
    let s2 = r#"struct Inner { v: i32 }
impl Drop for Inner { fn drop(&mut self) {} }
enum E3 { A, B(Inner) }
impl Drop for E3 { fn drop(&mut self) {} }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e: E3 = E3::B(Inner { v: 3 });
    let mut r: i32 = 0;
    match e { E3::A => {}, E3::B(x) => { r = x.v; } }
    r + n * 0
}
"#;
    fails(s2, "E0509");
    let s3 = r#"struct Inner { v: i32 }
impl Drop for Inner { fn drop(&mut self) {} }
enum N { A, B(Inner) }
struct S { e: N }
impl Drop for S { fn drop(&mut self) {} }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: S = S { e: N::B(Inner { v: 3 }) };
    let mut r: i32 = 0;
    match s.e { N::A => {}, N::B(x) => { r = x.v; } }
    r + n * 0
}
"#;
    fails(s3, "E0509");
    let s4 = r#"struct Inner { v: i32 }
impl Drop for Inner { fn drop(&mut self) {} }
enum E3 { A, B(Inner) }
impl Drop for E3 { fn drop(&mut self) {} }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e: E3 = E3::B(Inner { v: 3 });
    let r: i32 = match e { E3::A => 0, E3::B(x) => x.v };
    r + n * 0
}
"#;
    fails(s4, "E0509");
    let s5 = r#"struct Inner { v: i32 }
impl Drop for Inner { fn drop(&mut self) {} }
enum E3 { A, B(Inner) }
impl Drop for E3 { fn drop(&mut self) {} }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e: E3 = E3::B(Inner { v: 3 });
    let mut r: i32 = 0;
    if let E3::B(x) = e { r = x.v; }
    r + n * 0
}
"#;
    fails(s5, "E0509");
    let ok1 = r#"enum E1 { A, B(i32) }
impl Drop for E1 { fn drop(&mut self) {} }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e: E1 = E1::B(n);
    let r: i32 = match e { E1::A => 0, E1::B(x) => x };
    r
}
"#;
    ok(ok1);
    let ok2 = r#"struct Inner { v: i32 }
impl Drop for Inner { fn drop(&mut self) {} }
enum E3 { A, B(Inner) }
impl Drop for E3 { fn drop(&mut self) {} }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e: E3 = E3::B(Inner { v: 3 });
    match e { E3::A => {}, E3::B(_) => {} }
    n * 0
}
"#;
    ok(ok2);
    let ok3 = r#"struct Inner { v: i32 }
impl Drop for Inner { fn drop(&mut self) {} }
enum N { A, B(Inner) }
struct S { e: N }
impl Drop for S { fn drop(&mut self) {} }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: S = S { e: N::B(Inner { v: 3 }) };
    match s.e { N::A => {}, N::B(_) => {} }
    n * 0
}
"#;
    ok(ok3);
    let ok4 = r#"enum EC { A, B(Option<i32>) }
impl Drop for EC { fn drop(&mut self) {} }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e: EC = EC::B(Some(7));
    let r: i32 = match e { EC::A => 0, EC::B(v) => v.unwrap_or(-1) };
    r + n * 0
}
"#;
    ok(ok4);
}

#[test]
fn cfg_predicates_drop_lehnt_ab() {
    let s1 = r#"#[cfg(any())]
fn gone_one() -> i32 { 1 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    gone_one() + n * 0
}
"#;
    fails(s1, "unbekannte funktion 'gone_one'");
    let s2 = r#"#[cfg(target_os = "linux")]
fn gone_two() -> i32 { 1 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    gone_two() + n * 0
}
"#;
    fails(s2, "unbekannte funktion 'gone_two'");
    let s3 = r#"#[cfg(not(target_arch = "wasm32"))]
fn gone_three() -> i32 { 1 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    gone_three() + n * 0
}
"#;
    fails(s3, "unbekannte funktion 'gone_three'");
    let s4 = r#"#[cfg(feature = "nope")]
fn gone_four() -> i32 { 1 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    gone_four() + n * 0
}
"#;
    fails(s4, "unbekannte funktion 'gone_four'");
    let s5 = r#"#[cfg(any(test, debug_assertions))]
fn gone_five() -> i32 { 1 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    gone_five() + n * 0
}
"#;
    fails(s5, "unbekannte funktion 'gone_five'");
    let s6 = r#"#[cfg(any(unix, windows))]
fn gone_six() -> i32 { 1 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    gone_six() + n * 0
}
"#;
    fails(s6, "unbekannte funktion 'gone_six'");
}

#[test]
fn lint_attr_unbekannt_lehnt_ab() {
    let faelle = [
        "#[export_name = \"x\"]\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n }
",
        "#[global_allocator]\nstatic A: i32 = 0;\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n }
",
        "#[link_section = \".data\"]\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n }
",
    ];
    for src in faelle {
        let e = compiler::compile(src).expect_err("unbekanntes attribut muss abgelehnt werden");
        assert!(
            e.msg.contains("attribut unterstützt nur 'no_mangle'"),
            "meldung: {}",
            e.msg
        );
    }
}

#[test]
fn matches_nested_bind_payload_erlaubt() {
    let src = r#"#[derive(Clone, PartialEq)]
enum Inner { U, W, M(i32) }
#[derive(Clone, PartialEq)]
enum E { V(Inner), N }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: E = E::V(Inner::W);
    if matches!(b, E::V(Inner::M(v))) { return 1; }
    n
}
"#;
    compiler::compile(src).expect("nested bind-payload ist in matches! ein wildcard");
}

#[test]
fn box_feld_lesen_lehnt_ab() {
    let src = "struct B { x: Box<i32> }
#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let b: B = B { x: Box::new(1) };\n    let v: i32 = *b.x;\n    v + n * 0\n}
";
    let e = compiler::compile(src).expect_err("Box-feld-lesen muss abgelehnt werden");
    assert!(
        e.msg.contains("Box-feld"),
        "meldung: {}",
        e.msg
    );
}

#[test]
fn macro_literal_rep_mismatch_lehnt_ab() {
    let faelle = [
        "macro_rules! p { (plus $($x:expr),+) => { 0 $(+ $x)* }; }
#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { p!(plus) + n * 0 }
",
        "macro_rules! s { (sum $($x:expr),*) => { 0 $(+ $x)* }; }
#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { s!(bogus 1) + n * 0 }
",
    ];
    for src in faelle {
        let e = compiler::compile(src).expect_err("macro-mismatch muss abgelehnt werden");
        assert!(
            e.msg.contains("passen zu keiner regel"),
            "meldung: {}",
            e.msg
        );
    }
}

#[test]
fn question_option_string_lehnt_ab() {
    fails(
        r#"fn f(o: Option<String>) -> Option<String> {
    let s = o?;
    Some(s)
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { n * 0 }
"#,
        "'?' auf Option nur mit skalarem payload",
    );
}

#[test]
fn question_option_ohne_option_rueckgabe_lehnt_ab() {
    fails(
        r#"fn f(o: Option<i32>) -> i32 {
    let v = o?;
    v
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { n * 0 }
"#,
        "'?' auf Option braucht 'fn -> Option<T>'-rückgabe",
    );
}

#[test]
fn parser_verschachtelung_parens_lehnt_ab() {
    let mut src = String::from("#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { ");
    let mut i = 0;
    while i < 80 {
        src.push('(');
        i += 1;
    }
    src.push('1');
    let mut j = 0;
    while j < 80 {
        src.push(')');
        j += 1;
    }
    src.push_str(" + n }
");
    fails_big_stack(&src, "verschachtelung zu tief");
}

#[test]
fn parser_verschachtelung_bloecke_lehnt_ab() {
    let mut src = String::from("pub fn f() -> i32 { ");
    let mut i = 0;
    while i < 80 {
        src.push_str("if true { ");
        i += 1;
    }
    src.push('1');
    let mut j = 0;
    while j < 80 {
        src.push_str(" }");
        j += 1;
    }
    src.push_str(" }
#[no_mangle]\npub extern \"C\" fn run() -> i32 { f() }
");
    fails_big_stack(&src, "verschachtelung zu tief");
}

#[test]
fn result_vec_payload_lehnt_ab() {
    fails(
        "fn f() -> Result<Vec<i32>, i32> { Ok(vec![1]) }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let res = f();\n    if res.is_ok() { n } else { 0 }\n}\n",
        "Result-lokale nur mit skalar/String/benanntem Ok und Err",
    );
}

#[test]
fn result_annotation_passt_nicht() {
    fails(
        "fn f(n: i32) -> Result<i32, i32> { Ok(n) }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let res: Result<i64, i32> = f(n);\n    res.unwrap_or(0) as i32\n}\n",
        "Result-annotation passt nicht",
    );
}

#[test]
fn result_match_nicht_exhaustiv() {
    fails(
        "fn f(n: i32) -> Result<i32, i32> { Ok(n) }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    match f(n) {\n        Ok(v) => v,\n    }\n}\n",
        "nicht alle Result-varianten",
    );
}

#[test]
fn result_annotation_string_passt_nicht() {
    fails(
        "fn f(n: i32) -> Result<i32, i32> { Ok(n) }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let res: Result<String, i32> = f(n);\n    if res.is_ok() { n } else { 0 }\n}\n",
        "Result-annotation passt nicht",
    );
}
