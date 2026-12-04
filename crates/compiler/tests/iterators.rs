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
fn iter_fold_summe_und_maximum() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_iter_fold_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v.push(3);
    let sum: i32 = v.iter().fold(0, |acc, x| acc + x);
    let maxv: i32 = v.iter().fold(0 - 100, |acc, x| if x > acc { x } else { acc });
    sum * 100 + maxv
}
"#;
    assert_run(src, &dir, "foldsum", &[(0, 403), (5, 1406), (-4, -397)]);
}

#[test]
fn iter_fold_i64_f64_und_capture() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_iter_fold2_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i64> = Vec::new();
    a.push(n as i64);
    a.push(2i64);
    let s: i64 = a.iter().fold(0i64, |acc, x| acc + x * x);
    let mut b: Vec<f64> = Vec::new();
    b.push(n as f64);
    b.push(1.5);
    let k: f64 = 2.0;
    let f: f64 = b.iter().fold(0.0, |acc, x| acc + x * k);
    s as i32 * 100 + f as i32
}
"#;
    assert_run(src, &dir, "foldty", &[(0, 403), (5, 2913), (10, 10423)]);
}

#[test]
fn iter_fold_lehnt_falsche_closure_ab() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let mut v: Vec<i32> = Vec::new(); v.push(n); let s: i32 = v.iter().fold(0, |acc| acc); s }",
    )
    .err()
    .expect("closure mit 1 parameter muss abgelehnt werden");
    assert!(err.msg.contains("2 parametern"), "msg: {}", err.msg);
}

#[test]
fn iter_sum_i32_i64_f64() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_iter_sum_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v.push(3);
    let s: i32 = v.iter().sum();
    let mut a: Vec<i64> = Vec::new();
    a.push(n as i64);
    a.push(2i64);
    let s2: i64 = a.iter().sum();
    let mut b: Vec<f64> = Vec::new();
    b.push(n as f64);
    b.push(1.5);
    let sf: f64 = b.iter().sum();
    s * 100 + s2 as i32 * 10 + sf as i32
}
"#;
    assert_run(src, &dir, "sumty", &[(0, 421), (5, 1476), (10, 2531)]);
}

#[test]
fn iter_map_fold_sum_kette() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_iter_mapf_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v.push(3);
    let d: i32 = v.iter().map(|x| x * 2).sum();
    let f: i32 = v.iter().map(|x| x * 3).fold(0, |acc, x| acc + x);
    d * 100 + f
}
"#;
    assert_run(src, &dir, "mapf", &[(0, 812), (5, 2842), (10, 4872)]);
}

#[test]
fn iter_zip_for() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_iter_zip_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    a.push(n + 1);
    a.push(9);
    let mut b: Vec<i32> = Vec::new();
    b.push(10);
    b.push(100);
    let mut s: i32 = 0;
    for (x, y) in a.iter().zip(b.iter()) {
        s = s + x * y;
    }
    let mut c: Vec<i32> = Vec::new();
    c.push(n);
    c.push(n + 1);
    let mut d: Vec<f64> = Vec::new();
    d.push(1.5);
    d.push(2.5);
    let mut t: f64 = 0.0;
    for (x, y) in c.iter().zip(d.iter()) {
        t = t + x as f64 * y;
    }
    s * 100 + t as i32
}
"#;
    assert_run(src, &dir, "zipf", &[(0, 10002), (5, 65022), (10, 120042)]);
}

#[test]
fn iter_sum_lehnt_string_ab() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let mut v: Vec<String> = Vec::new(); let s: i32 = v.iter().sum(); s }",
    )
    .err()
    .expect("sum auf Vec<String> muss abgelehnt werden");
    assert!(err.msg.contains("Vec<i32|i64|f32|f64>"), "msg: {}", err.msg);
}


#[test]
fn iter_min_max_if_let() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_minmax_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(2);
    v.push(9);
    v.push(-4);
    let mut r: i32 = 0;
    if let Some(mx) = v.iter().max() {
        r = r + mx;
    }
    if let Some(mn) = v.iter().min() {
        r = r + mn * 10;
    }
    let mut e: Vec<i32> = Vec::new();
    if let Some(x) = e.iter().max() {
        r = r + 1000 + x;
    } else {
        r = r + 7;
    }
    let mut a: Vec<i64> = Vec::new();
    a.push(5i64);
    a.push(n as i64 + 100);
    if let Some(x2) = a.iter().max() {
        r = r + (*x2 as i32) * 100;
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "minmax", &[(0, 9976), (5, 10476), (-3, 9676)]);
}

#[test]
fn iter_min_max_lehnt_float_ab() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let mut v: Vec<f64> = Vec::new(); v.push(1.5); let mut r: i32 = 0; if let Some(m) = v.iter().max() { r = m as i32; } r + n }",
    )
    .err()
    .expect("min/max auf f64 muss abgelehnt werden (Ord fehlt)");
    assert!(err.msg.contains("nicht Ord"), "msg: {}", err.msg);
}


#[test]
fn iter_min_max_map_kette() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_minmaxmap_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n * 100);
    v.push(2);
    v.push(9);
    v.push(-4);
    let mut r: i32 = 0;
    if let Some(mx) = v.iter().map(|x| x * 3).max() {
        r = r + mx;
    }
    if let Some(mn) = v.iter().map(|x| x - 10).min() {
        r = r + mn * 10;
    }
    if let Some(a) = v.iter().map(|x| x / 2).max() {
        r = r + a * 100;
    }
    let mut e: Vec<i32> = Vec::new();
    if let Some(x) = e.iter().map(|y| y + 1).max() {
        r = r + 1000 + x;
    } else {
        r = r + 7;
    }
    let mut q: Vec<i64> = Vec::new();
    q.push(5i64);
    q.push(n as i64 + 100);
    if let Some(z) = q.iter().map(|x| x * 2).min() {
        r = r + (z as i32) * 1000;
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "mmmap", &[(0, 10294), (5, 36367), (-3, 7334)]);
}

#[test]
fn iter_min_max_map_lehnt_float_ab() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let mut v: Vec<i32> = Vec::new(); v.push(1); let mut r: i32 = 0; if let Some(m) = v.iter().map(|x| x as f64).max() { r = m as i32; } r + n }",
    )
    .err()
    .expect("map auf f64 muss abgelehnt werden (Ord fehlt)");
    assert!(err.msg.contains("nicht Ord"), "msg: {}", err.msg);
}


#[test]
fn iter_min_max_by_key() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_bykey_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n * 100);
    v.push(3);
    v.push(8);
    v.push(-5);
    let mut r: i32 = 0;
    if let Some(a) = v.iter().max_by_key(|x| -(**x)) {
        r = r + a * 10;
    }
    if let Some(b) = v.iter().min_by_key(|x| (**x) * (**x)) {
        r = r + b * 100;
    }
    let mut e: Vec<i32> = Vec::new();
    if let Some(c) = e.iter().max_by_key(|x| (**x) * 2) {
        r = r + 1000 + c;
    } else {
        r = r + 7;
    }
    let mut q: Vec<i64> = Vec::new();
    q.push(5i64);
    q.push(n as i64 * 3 + 10);
    if let Some(d) = q.iter().max_by_key(|y| -(**y)) {
        r = r + (*d as i32) * 1000;
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "bykey", &[(0, 4957), (5, 5257), (-3, -1693)]);
}

#[test]
fn iter_min_max_by_key_lehnt_float_key_ab() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let mut v: Vec<i32> = Vec::new(); v.push(1); let mut r: i32 = 0; if let Some(m) = v.iter().max_by_key(|x| *x as f64) { r = m; } r + n }",
    )
    .err()
    .expect("float-key muss abgelehnt werden (Ord fehlt)");
    assert!(err.msg.contains("nicht Ord"), "msg: {}", err.msg);
}

#[test]
fn iter_min_max_by_key_lehnt_falsche_arity_ab() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let mut v: Vec<i32> = Vec::new(); v.push(n); let mut r: i32 = 0; if let Some(m) = v.iter().max_by_key(|x, y| x + y) { r = m; } r + n }",
    )
    .err()
    .expect("by_key mit 2 Parametern muss abgelehnt werden");
    assert!(err.msg.contains("genau 1 parameter"), "msg: {}", err.msg);
}


#[test]
fn iter_min_max_by_comparator() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_bycmp_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::cmp::Ordering;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n * 100);
    v.push(3);
    v.push(8);
    v.push(-5);
    let mut r: i32 = 0;
    if let Some(a) = v.iter().min_by(|x, y| x.cmp(y)) {
        r = r + a * 10;
    }
    if let Some(b) = v.iter().max_by(|x, y| x.cmp(y)) {
        r = r + b * 100;
    }
    let mut e: Vec<i32> = Vec::new();
    if let Some(c) = e.iter().min_by(|x, y| y.cmp(x)) {
        r = r + 1000 + c;
    } else {
        r = r + 7;
    }
    let mut q: Vec<i64> = Vec::new();
    q.push(5i64);
    q.push(n as i64 * 3 + 10);
    if let Some(d) = q.iter().max_by(|x, y| x.cmp(y)) {
        r = r + (*d as i32) * 1000;
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "bycmp", &[(0, 10757), (5, 74957), (-3, 2807)]);
}

#[test]
fn ordering_cmp_tags_und_literale() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ord_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::cmp::Ordering;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = 3 + n * 0;
    let b: i32 = 5;
    let o: Ordering = a.cmp(&b);
    let mut r: i32 = 0;
    if o == Ordering::Less {
        r = r + 1;
    }
    if o == Ordering::Equal {
        r = r + 2;
    }
    if o == Ordering::Greater {
        r = r + 4;
    }
    let o2: Ordering = b.cmp(&b);
    if o2 == Ordering::Equal {
        r = r + 8;
    }
    let o3: Ordering = b.cmp(&a);
    if o3 == Ordering::Greater {
        r = r + 16;
    }
    let mut v: Vec<i32> = Vec::new();
    v.push(4 + n * 0);
    v.push(9);
    v.push(2);
    if let Some(m) = v.iter().max_by(|x, y| if x < y { Ordering::Less } else if x == y { Ordering::Equal } else { Ordering::Greater }) {
        r = r + m * 100;
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "ord", &[(0, 925), (5, 925), (-3, 925)]);
}

#[test]
fn iter_min_max_by_lehnt_falschen_rueckgabetyp_ab() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let mut v: Vec<i32> = Vec::new(); v.push(n); let mut r: i32 = 0; if let Some(m) = v.iter().min_by(|x, y| x < y) { r = m; } r + n }",
    )
    .err()
    .expect("bool-comparator muss abgelehnt werden");
    assert!(err.msg.contains("muss Ordering liefern"), "msg: {}", err.msg);
}

#[test]
fn iter_min_max_by_lehnt_falsche_arity_ab() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let mut v: Vec<i32> = Vec::new(); v.push(n); let mut r: i32 = 0; if let Some(m) = v.iter().min_by(|x| x) { r = m; } r + n }",
    )
    .err()
    .expect("min_by mit 1 Parameter muss abgelehnt werden");
    assert!(err.msg.contains("genau 2 parametern"), "msg: {}", err.msg);
}

#[test]
fn iter_take_skip_for() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_adapt_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut k: i32 = 0;
    while k < 6 {
        v.push(k);
        k = k + 1;
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let mut s1: i32 = 0;
    for x in v.iter().take(2) {
        s1 = s1 + x;
    }
    if s1 == 1 { r = r + bit; } bit = bit * 2;
    let mut s2: i32 = 0;
    for x in v.iter().skip(3) {
        s2 = s2 + x;
    }
    if s2 == 12 { r = r + bit; } bit = bit * 2;
    let mut s3: i32 = 0;
    for x in v.iter().skip(1).take(2) {
        s3 = s3 + x;
    }
    if s3 == 3 { r = r + bit; } bit = bit * 2;
    let mut s4: i32 = 0;
    for x in v.iter().take(4).skip(1) {
        s4 = s4 + x;
    }
    if s4 == 6 { r = r + bit; } bit = bit * 2;
    let mut s5: i32 = 0;
    for x in v.iter().take(n as usize) {
        s5 = s5 + 1;
    }
    if s5 == n { r = r + bit; } bit = bit * 2;
    let mut s6: i32 = 0;
    for x in v.iter().take(0) {
        s6 = s6 + x;
    }
    if s6 == 0 { r = r + bit; } bit = bit * 2;
    let mut s7: i32 = 0;
    for x in v.iter().skip(100) {
        s7 = s7 + 1;
    }
    if s7 == 0 { r = r + bit; } bit = bit * 2;
    let mut s8: i32 = 0;
    for x in v.iter().take(100) {
        s8 = s8 + 1;
    }
    if s8 == 6 { r = r + bit; } bit = bit * 2;
    let mut names: Vec<String> = Vec::new();
    names.push("a".to_string());
    names.push("b".to_string());
    names.push("c".to_string());
    let mut s9: i32 = 0;
    for x in names.iter().skip(1).take(1) {
        if x == "b" { s9 = 1; }
    }
    if s9 == 1 { r = r + bit; } bit = bit * 2;
    let mut s10: i32 = 0;
    for x in v.iter().skip(2) {
        s10 = s10 + 1;
    }
    if s10 == 4 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "adapt", &[(5, 1023), (0, 1023)]);
}

#[test]
fn iter_sum_take_skip() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sumts_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < 6 {
        v.push(i + 1);
        i = i + 1;
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let a: i32 = v.iter().take(3).sum();
    if a == 6 { r = r + bit; } bit = bit * 2;
    let b: i32 = v.iter().skip(3).sum();
    if b == 15 { r = r + bit; } bit = bit * 2;
    let c: i32 = v.iter().skip(1).take(2).sum();
    if c == 5 { r = r + bit; } bit = bit * 2;
    let d: i32 = v.iter().take(4).skip(1).sum();
    if d == 9 { r = r + bit; } bit = bit * 2;
    let e: i32 = v.iter().take(n as usize).sum();
    if e == 15 { r = r + bit; } bit = bit * 2;
    let f: i32 = v.iter().map(|x| *x * 2).take(2).sum();
    if f == 6 { r = r + bit; } bit = bit * 2;
    let g: i32 = v.iter().take(0).sum();
    if g == 0 { r = r + bit; } bit = bit * 2;
    let h: i32 = v.iter().skip(100).sum();
    if h == 0 { r = r + bit; } bit = bit * 2;
    let k: i32 = v.iter().take(100).sum();
    if k == 21 { r = r + bit; } bit = bit * 2;
    let m: i64 = v.iter().map(|x| (*x as i64) * 3i64).take(2).sum();
    if m == 9i64 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "sumts", &[(5, 1023), (0, 1007)]);
}

#[test]
fn for_split_iterator() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_split_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"struct Meta {
    name: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s: String = String::from("a,bb,ccc");
    let mut total: i32 = 0;
    let mut cnt: i32 = 0;
    for p in s.split(",") {
        total = total + p.len() as i32;
        cnt = cnt + 1;
    }
    if total == 6 { r = r + bit; } bit = bit * 2;
    if cnt == 3 { r = r + bit; } bit = bit * 2;

    let mut hits: i32 = 0;
    for p in s.split(",") {
        if p == "bb" { hits = hits + 1; }
    }
    if hits == 1 { r = r + bit; } bit = bit * 2;

    let empty: String = String::from("");
    let mut ce: i32 = 0;
    for p in empty.split(",") {
        if p.len() == 0 { ce = ce + 1; }
    }
    if ce == 1 { r = r + bit; } bit = bit * 2;

    let trail: String = String::from("a,");
    let mut ct: i32 = 0;
    let mut last_len: i32 = 0 - 1;
    for p in trail.split(",") {
        ct = ct + 1;
        last_len = p.len() as i32;
    }
    if ct == 2 && last_len == 0 { r = r + bit; } bit = bit * 2;

    let lead: String = String::from(",a");
    let mut cl: i32 = 0;
    let mut first_len: i32 = 0 - 1;
    for p in lead.split(",") {
        if cl == 0 { first_len = p.len() as i32; }
        cl = cl + 1;
    }
    if cl == 2 && first_len == 0 { r = r + bit; } bit = bit * 2;

    let multi: String = String::from("a--b--c");
    let mut cm: i32 = 0;
    for p in multi.split("--") {
        cm = cm + 1;
    }
    if cm == 3 { r = r + bit; } bit = bit * 2;

    let nosep: String = String::from("xyz");
    let mut cn: i32 = 0;
    for p in nosep.split(",") {
        cn = cn + 1;
    }
    if cn == 1 { r = r + bit; } bit = bit * 2;

    let whole: String = String::from("q");
    let mut cw: i32 = 0;
    for p in whole.split("q") {
        if p.len() == 0 { cw = cw + 1; }
    }
    if cw == 2 { r = r + bit; } bit = bit * 2;

    let mut cu: i32 = 0;
    for _ in s.split(",") {
        cu = cu + 1;
    }
    if cu == 3 { r = r + bit; } bit = bit * 2;

    let mut cb: i32 = 0;
    for p in s.split(",") {
        if p == "bb" {
            break;
        }
        cb = cb + 1;
    }
    if cb == 1 { r = r + bit; } bit = bit * 2;

    let mut nested: i32 = 0;
    for p in s.split(",") {
        for q in p.split("b") {
            nested = nested + q.len() as i32;
        }
    }
    if nested == 4 { r = r + bit; } bit = bit * 2;

    let m: Meta = Meta { name: String::from("x,y,z") };
    let mut cf: i32 = 0;
    for p in m.name.split(",") {
        cf = cf + p.len() as i32;
    }
    if cf == 3 { r = r + bit; } bit = bit * 2;

    let mut ck: i32 = 0;
    for p in format!("{}{}", "1", ",2").split(",") {
        ck = ck + p.len() as i32;
    }
    if ck == 2 { r = r + bit; } bit = bit * 2;

    r + n * 0
}
"#;
    assert_run(src, &dir, "split", &[(5, 16383), (0, 16383)]);
}

#[test]
fn for_split_continue() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_split_cont_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("a,b");
    let mut c: i32 = 0;
    for p in s.split(",") {
        if p == "a" {
            continue;
        }
        c = c + 1;
    }
    c + n * 0
}
"#;
    assert_run(src, &dir, "split_cont", &[(5, 1), (0, 1)]);
}
