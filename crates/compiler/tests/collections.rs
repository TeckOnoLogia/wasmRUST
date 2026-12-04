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
fn hm_insert_contains_get_remove_i32() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_hm_i32_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".to_string(), n);
    m.insert("b".to_string(), n + 1);
    m.insert("a".to_string(), n + 10);
    let mut acc: i32 = m.len() as i32 * 1000;
    if m.contains_key("a") {
        acc = acc + 100;
    }
    if m.contains_key("zz") {
        acc = acc + 200;
    }
    if let Some(v) = m.get("a") {
        acc = acc + v;
    } else {
        acc = acc + 9000;
    }
    if let Some(w) = m.get("zz") {
        acc = acc + w;
    } else {
        acc = acc + 7;
    }
    m.remove("b");
    if m.contains_key("b") {
        acc = acc + 10000;
    }
    acc + m.len() as i32
}
"#;
    assert_run(src, &dir, "hm_i32", &[(0, 2118), (5, 2123), (-3, 2115)]);
}

#[test]
fn hm_string_values() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_hm_str_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, String> = HashMap::new();
    m.insert("x".to_string(), "alpha".to_string());
    m.insert("y".to_string(), "beta".to_string());
    let mut acc: i32 = m.len() as i32;
    if let Some(s) = m.get("x") {
        acc = acc + s.len() as i32 * 10;
    }
    if let Some(s2) = m.get("y") {
        acc = acc + s2.len() as i32;
    }
    if let Some(s3) = m.get("q") {
        acc = acc + 500;
    } else {
        acc = acc + 1;
    }
    acc + n
}
"#;
    assert_run(src, &dir, "hm_str", &[(0, 57), (5, 62), (-3, 54)]);
}

#[test]
fn hm_remove_und_reinsert() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_hm_re_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("k".to_string(), 1);
    m.insert("j".to_string(), 2);
    m.remove("k");
    let mut r: i32 = m.len() as i32 * 10;
    if m.contains_key("k") {
        r = r + 100;
    }
    if let Some(v) = m.get("j") {
        r = r + v;
    }
    m.insert("k".to_string(), n);
    if let Some(w) = m.get("k") {
        r = r + w * 1000;
    }
    r + m.len() as i32
}
"#;
    assert_run(src, &dir, "hm_re", &[(0, 14), (5, 5014), (-3, -2986)]);
}

#[test]
fn hm_get_nur_im_if_let() {
    let err = compiler::compile(
        "use std::collections::HashMap;\nfn f(n: i32) -> i32 { let mut m: HashMap<String, i32> = HashMap::new(); m.insert(\"a\".to_string(), n); let x: i32 = m.get(\"a\"); x }",
    )
    .err()
    .expect("get ausserhalb von if let muss abgelehnt werden");
    assert!(
        err.msg.contains("if let Some(x) = m.get(k)"),
        "msg: {}",
        err.msg
    );
}


#[test]
fn hs_insert_contains_remove() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_hs_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashSet;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: HashSet<String> = HashSet::new();
    s.insert("a".to_string());
    s.insert("b".to_string());
    s.insert("a".to_string());
    let mut r: i32 = s.len() as i32 * 100;
    if s.contains("a") {
        r = r + 10;
    }
    if s.contains("zz") {
        r = r + 1000;
    }
    s.remove("b");
    if s.contains("b") {
        r = r + 10000;
    }
    r + s.len() as i32 + n
}
"#;
    assert_run(src, &dir, "hs", &[(0, 211), (5, 216), (-3, 208)]);
}

#[test]
fn hs_get_lehnt_ab() {
    let err = compiler::compile(
        "use std::collections::HashSet;\nfn f(n: i32) -> i32 { let mut s: HashSet<String> = HashSet::new(); s.insert(\"a\".to_string()); let x: i32 = s.get(\"a\"); x }",
    )
    .err()
    .expect("HashSet::get muss abgelehnt werden");
    assert!(err.msg.contains("HashSet hat kein 'get'"), "msg: {}", err.msg);
}


#[test]
fn btreemap_builtins() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_btmap_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::BTreeMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: BTreeMap<String, i32> = BTreeMap::new();
    m.insert("a".to_string(), n);
    m.insert("b".to_string(), n + 1);
    m.insert("a".to_string(), n + 10);
    let mut acc: i32 = m.len() as i32 * 1000;
    if m.contains_key("a") {
        acc = acc + 100;
    }
    if m.contains_key("zz") {
        acc = acc + 200;
    }
    if let Some(v) = m.get("a") {
        acc = acc + v;
    } else {
        acc = acc + 9000;
    }
    if let Some(w) = m.get("zz") {
        acc = acc + w;
    } else {
        acc = acc + 7;
    }
    m.remove("b");
    if m.contains_key("b") {
        acc = acc + 10000;
    }
    acc + m.len() as i32
}
"#;
    assert_run(src, &dir, "btmap", &[(0, 2118), (5, 2123), (-3, 2115)]);
}

#[test]
fn btreemap_string_werte() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_btstr_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::BTreeMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: BTreeMap<String, String> = BTreeMap::new();
    m.insert("x".to_string(), "alpha".to_string());
    m.insert("y".to_string(), "beta".to_string());
    m.remove("y");
    let mut acc: i32 = m.len() as i32;
    if let Some(s) = m.get("x") {
        acc = acc + s.len() as i32 * 10;
    }
    if let Some(t) = m.get("y") {
        acc = acc + t.len() as i32;
    } else {
        acc = acc + 1;
    }
    acc + n
}
"#;
    assert_run(src, &dir, "btstr", &[(0, 52), (5, 57), (-3, 49)]);
}

#[test]
fn btreeset_builtins() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_btset_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::BTreeSet;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: BTreeSet<String> = BTreeSet::new();
    s.insert("a".to_string());
    s.insert("b".to_string());
    s.insert("a".to_string());
    let mut r: i32 = s.len() as i32 * 100;
    if s.contains("a") {
        r = r + 10;
    }
    if s.contains("zz") {
        r = r + 1000;
    }
    s.remove("b");
    if s.contains("b") {
        r = r + 10000;
    }
    r + s.len() as i32 + n
}
"#;
    assert_run(src, &dir, "btset", &[(0, 211), (5, 216), (-3, 208)]);
}


#[test]
fn vecdeque_push_front_back() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_deq_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::VecDeque;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut d: VecDeque<i32> = VecDeque::new();
    d.push_back(n);
    d.push_back(n + 1);
    d.push_front(7);
    d.push_front(3);
    let mut r: i32 = d.len() as i32 * 10000;
    r = r + d[0] * 1000 + d[1] * 100 + d[2] * 10 + d[3];
    let f: i32 = d.iter().fold(0, |acc, x| acc * 10 + x);
    r + f
}
"#;
    assert_run(src, &dir, "deq", &[(0, 47402), (5, 47512), (-3, 47336)]);
}

#[test]
fn linkedlist_push_front_back() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ll_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::LinkedList;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut l: LinkedList<i32> = LinkedList::new();
    l.push_back(1);
    l.push_back(2);
    l.push_front(9);
    let f: i32 = l.iter().fold(0, |acc, x| acc * 10 + x);
    l.len() as i32 * 1000 + f + n
}
"#;
    assert_run(src, &dir, "ll", &[(0, 3912), (5, 3917), (-3, 3909)]);
}

#[test]
fn binaryheap_push_und_len() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_heap_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::BinaryHeap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut h: BinaryHeap<i32> = BinaryHeap::new();
    let mut r: i32 = 0;
    if h.is_empty() {
        r = r + 1;
    }
    h.push(n);
    h.push(n + 5);
    r + h.len() as i32 * 10 + n
}
"#;
    assert_run(src, &dir, "heap", &[(0, 21), (5, 26), (-3, 18)]);
}


#[test]
fn vecdeque_pop_front_back() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_deqpop_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::VecDeque;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut d: VecDeque<i32> = VecDeque::new();
    d.push_back(n);
    d.push_back(n + 1);
    d.push_front(7);
    let mut r: i32 = 0;
    if let Some(a) = d.pop_front() {
        r = r * 10 + a;
    }
    if let Some(b) = d.pop_back() {
        r = r * 10 + b;
    }
    if let Some(c) = d.pop_front() {
        r = r * 10 + c;
    }
    if let Some(x) = d.pop_back() {
        r = r + 9000 + x;
    } else {
        r = r * 10 + 1;
    }
    r + d.len() as i32 + n
}
"#;
    assert_run(src, &dir, "deqpop", &[(0, 7101), (5, 7656), (-3, 6768)]);
}

#[test]
fn linkedlist_pop_front_back() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_llpop_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::LinkedList;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut l: LinkedList<i32> = LinkedList::new();
    l.push_back(n);
    l.push_back(n + 2);
    l.push_front(9);
    let mut r: i32 = 0;
    if let Some(a) = l.pop_front() {
        r = r * 10 + a;
    }
    if let Some(b) = l.pop_back() {
        r = r * 10 + b;
    }
    if let Some(c) = l.pop_front() {
        r = r * 10 + c;
    }
    if let Some(x) = l.pop_front() {
        r = r + 9000 + x;
    } else {
        r = r * 10 + 1;
    }
    r + l.len() as i32 + n
}
"#;
    assert_run(src, &dir, "llpop", &[(0, 9201), (5, 9756), (-3, 8868)]);
}

#[test]
fn binaryheap_pop_peek_max() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_heappop_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::BinaryHeap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut h: BinaryHeap<i32> = BinaryHeap::new();
    h.push(n);
    h.push(n + 5);
    h.push(3);
    let mut r: i32 = 0;
    if let Some(p) = h.peek() {
        r = r + p * 1000;
    }
    if let Some(a) = h.pop() {
        r = r + a * 100;
    }
    if let Some(b) = h.pop() {
        r = r + b * 10;
    }
    if let Some(c) = h.pop() {
        r = r + c;
    }
    if let Some(x) = h.pop() {
        r = r + 9000 + x;
    } else {
        r = r + 1;
    }
    r + h.len() as i32
}
"#;
    assert_run(src, &dir, "heappop", &[(0, 5531), (5, 11054), (-3, 3318)]);
}

#[test]
fn vec_peek_ohne_binaryheap_lehnt_ab() {
    let err = compiler::compile(
        "fn f(n: i32) -> i32 { let mut v: Vec<i32> = Vec::new(); v.push(n); let mut r: i32 = 0; if let Some(x) = v.peek() { r = x; } r }",
    )
    .err()
    .expect("Vec::peek ohne BinaryHeap muss abgelehnt werden");
    assert!(err.msg.contains("BinaryHeap"), "msg: {}", err.msg);
}


#[test]
fn vecdeque_linkedlist_front_back() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_frontback_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::{VecDeque, LinkedList};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut d: VecDeque<i32> = VecDeque::new();
    let mut r: i32 = 0;
    if let Some(x) = d.front() {
        r = r + 9000 + x;
    } else {
        r = r + 1;
    }
    d.push_back(n);
    d.push_back(n + 1);
    d.push_front(7);
    if let Some(a) = d.front() {
        r = r + a * 100;
    }
    if let Some(b) = d.back() {
        r = r + b * 10;
    }
    let mut l: LinkedList<i32> = LinkedList::new();
    l.push_back(3);
    l.push_back(n + 2);
    if let Some(c) = l.front() {
        r = r + c;
    }
    if let Some(e) = l.back() {
        r = r + e * 1000;
    }
    r + d.len() as i32 + l.len() as i32
}
"#;
    assert_run(src, &dir, "frontback", &[(0, 2719), (5, 7769), (-3, -311)]);
}

#[test]
fn entry_or_insert_und_or_insert_with() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_entry_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".to_string(), 1);
    let va: i32 = *m.entry("a".to_string()).or_insert(5);
    let vb: i32 = *m.entry("b".to_string()).or_insert(7);
    let vc: i32 = *m.entry("b".to_string()).or_insert(9);
    let vd: i32 = *m.entry("c".to_string()).or_insert_with(|| n + 2);
    va * 10000 + vb * 1000 + vc * 100 + vd + m.len() as i32
}
"#;
    assert_run(src, &dir, "entry", &[(0, 17705), (5, 17710), (-3, 17702)]);
}

#[test]
fn entry_auf_hashset_lehnt_ab() {
    let err = compiler::compile(
        "use std::collections::HashSet;\nfn f(n: i32) -> i32 { let mut s: HashSet<String> = HashSet::new(); s.insert(\"a\".to_string()); let x: i32 = *s.entry(\"a\".to_string()).or_insert(n); x }",
    )
    .err()
    .expect("entry auf HashSet muss abgelehnt werden");
    assert!(err.msg.contains("entry"), "msg: {}", err.msg);
}


#[test]
fn hm_insert_remove_option_rueckgaben() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_hmret_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".to_string(), 1);
    let mut r: i32 = 0;
    if let Some(o) = m.insert("a".to_string(), 9 + n) {
        r = r * 10 + o;
    } else {
        r = r + 1000;
    }
    if let Some(o2) = m.insert("b".to_string(), 5) {
        r = r + 9000 + o2;
    } else {
        r = r * 10 + 2;
    }
    if let Some(o3) = m.remove(&"a".to_string()) {
        r = r * 10 + o3;
    } else {
        r = r + 3000;
    }
    if let Some(o4) = m.remove(&"zz".to_string()) {
        r = r + 7000 + o4;
    } else {
        r = r * 10 + 3;
    }
    let mut b: i32 = 0;
    if let Some(v) = m.get(&"b".to_string()) {
        b = b + v;
    }
    r * 100 + b + m.len() as i32 * 10 + n
}
"#;
    assert_run(src, &dir, "hmret", &[(0, 129315), (5, 134320), (-3, 126312)]);
}



#[test]
fn hm_iteration_und_or_default() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_hmit_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::{HashMap, HashSet};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".to_string(), 1);
    m.insert("b".to_string(), 2);
    m.insert("c".to_string(), 3);
    let mut sum: i32 = 0;
    let mut klen: i32 = 0;
    let mut cnt: i32 = 0;
    for (k, v) in &m {
        sum = sum + v;
        klen = klen + k.len() as i32;
        cnt = cnt + 1;
    }
    let d1: i32 = *m.entry("d".to_string()).or_default();
    let d2: i32 = *m.entry("a".to_string()).or_default();
    let mut s: HashSet<String> = HashSet::new();
    s.insert("aa".to_string());
    s.insert("b".to_string());
    let mut sn: i32 = 0;
    let mut sl: i32 = 0;
    for x in s.iter() {
        sn = sn + 1;
        sl = sl + x.len() as i32;
    }
    sum * 100000 + klen * 10000 + cnt * 1000 + d1 * 100 + d2 * 10 + sn + sl + n * 0
}
"#;
    assert_run(src, &dir, "hmit", &[(0, 633015)]);
}



#[test]
fn hm_rueckgabe_aus_funktion() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_hmfn_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;

fn mk(n: i32) -> HashMap<String, i32> {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".to_string(), n);
    m.insert("b".to_string(), n + 1);
    m
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let m: HashMap<String, i32> = mk(n);
    let mut r: i32 = m.len() as i32 * 100;
    if let Some(v) = m.get(&"a".to_string()) {
        r = r + v;
    }
    if let Some(w) = m.get(&"b".to_string()) {
        r = r + w * 10;
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "hmfn", &[(0, 210), (5, 265), (-3, 177)]);
}


#[test]
fn entry_and_modify_deref_mutation() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_am_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".to_string(), 1);
    let c1: i32 = *m.entry("a".to_string()).and_modify(|v| { *v += 10; }).or_insert(0);
    let c2: i32 = *m.entry("b".to_string()).and_modify(|v| { *v += 10; }).or_insert(5);
    let c3: i32 = *m.entry("b".to_string()).and_modify(|v| { *v *= 2; }).or_default();
    let c4: i32 = *m.entry("c".to_string()).and_modify(|v| { *v += 100; }).or_default();
    let c5: i32 = *m.entry("a".to_string()).and_modify(|v| { *v = *v + 2; }).or_insert(0);
    c1 * 100000 + c2 * 10000 + c3 * 1000 + c4 * 100 + c5 * 10 + m.len() as i32 + n * 0
}
"#;
    assert_run(src, &dir, "am", &[(0, 1160133)]);
}

#[test]
fn entry_binding_write_back() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_bind_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::BTreeMap;
use std::collections::HashMap;

struct Bag { m: HashMap<String, i32> }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: BTreeMap<String, i32> = BTreeMap::new();
    let mut i: i32 = 0;
    while i < 6 {
        let mut c = m.entry(format!("k{}", i % 3)).or_insert(0);
        if i % 2 == 0 {
            *c += 1;
        } else {
            *c = *c + 1;
        }
        i += 1;
    }
    let mut d = m.entry("k2".to_string()).or_default();
    *d += 10;
    let mut e = m.entry("k0".to_string()).and_modify(|v| { *v += 1; }).or_insert(99);
    *e += 1;
    let mut f = m.entry("neu".to_string()).or_insert_with(|| n + 2);
    *f += 1;
    let mut h = m.entry("neu2".to_string()).and_modify(|v| { *v += 100; }).or_insert(5);
    *h += 2;
    let mut r: i32 = 0;
    for (k, v) in &m {
        r += *v;
    }
    let mut s: Bag = Bag { m: HashMap::new() };
    let mut g = s.m.entry("x".to_string()).or_insert(3);
    *g += 4;
    for (k, v) in &s.m {
        r += *v;
    }
    r + n * 0
}
"#;
    assert_run(src, &dir, "bind", &[(0, 35), (5, 40), (-3, 32)]);
}

#[test]
fn entry_and_modify_ohne_block_lehnt_ab() {
    let err = compiler::compile(
        "use std::collections::HashMap;\nfn f(n: i32) -> i32 { let mut m: HashMap<String, i32> = HashMap::new(); let c: i32 = *m.entry(\"a\".to_string()).and_modify(|v| v + 1).or_insert(0); c + n }",
    )
    .err()
    .expect("and_modify mit Ausdrucks-Body muss abgelehnt werden");
    assert!(err.msg.contains("block-body"), "msg: {}", err.msg);
}

#[test]
fn entry_and_modify_standalone_lehnt_ab() {
    let err = compiler::compile(
        "use std::collections::HashMap;\nfn f(n: i32) -> i32 { let mut m: HashMap<String, i32> = HashMap::new(); m.entry(\"a\".to_string()).and_modify(|v| { *v += 1; }); n }",
    )
    .err()
    .expect("standalone and_modify muss abgelehnt werden");
    assert!(err.msg.contains("and_modify"), "msg: {}", err.msg);
}


#[test]
fn hm_string_werte_alle_ops() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_hmstr_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, String> = HashMap::new();
    m.insert("a".to_string(), "alpha".to_string());
    m.insert("b".to_string(), "beta".to_string());
    let mut r: i32 = m.len() as i32 * 10000;
    if let Some(old) = m.insert("a".to_string(), "gamma".to_string()) {
        r = r + old.len() as i32 * 1000;
    } else {
        r = r + 7;
    }
    if let Some(o2) = m.insert("c".to_string(), "delta".to_string()) {
        r = r + 9000 + o2.len() as i32;
    } else {
        r = r + 300;
    }
    if let Some(rem) = m.remove(&"b".to_string()) {
        r = r + rem.len() as i32 * 100;
    } else {
        r = r + 5;
    }
    if let Some(v) = m.get(&"a".to_string()) {
        r = r + v.len() as i32;
    }
    let mut tl: i32 = 0;
    for (k, v) in &m {
        tl = tl + k.len() as i32 + v.len() as i32;
    }
    r + tl + m.len() as i32 + n * 0
}
"#;
    assert_run(src, &dir, "hmstr", &[(0, 25719)]);
}



#[test]
fn entry_string_defaults_und_and_modify() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_estrentry_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, String> = HashMap::new();
    m.insert("a".to_string(), "alpha".to_string());
    let mut r: i32 = 0;
    let d1: String = m.entry("a".to_string()).or_default().clone();
    if d1 == "alpha" {
        r = r + 1;
    }
    let d2: String = m.entry("b".to_string()).or_default().clone();
    if d2.is_empty() {
        r = r + 2;
    }
    let d3: String = m.entry("c".to_string()).or_insert("x".to_string()).clone();
    if d3 == "x" {
        r = r + 4;
    }
    let d4: String = m.entry("d".to_string()).or_insert_with(|| "yy".to_string()).clone();
    if d4 == "yy" {
        r = r + 8;
    }
    if *m.entry("a".to_string()).or_default() == "alpha" {
        r = r + 16;
    }
    let c1: String = m.entry("a".to_string()).and_modify(|v| { *v = "beta".to_string(); }).or_insert("z".to_string()).clone();
    if c1 == "beta" {
        r = r + 32;
    }
    let c2: String = m.entry("zz".to_string()).and_modify(|v| { *v = "neu".to_string(); }).or_insert("q".to_string()).clone();
    if c2 == "q" {
        r = r + 64;
    }
    if let Some(v) = m.get(&"a".to_string()) {
        if v == "beta" {
            r = r + 128;
        }
    }
    r + m.len() as i32 * 1000 + n * 0
}
"#;
    assert_run(src, &dir, "estrentry", &[(0, 5255)]);
}


#[test]
fn hm_im_struct_feld() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fmap_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;

struct Store {
    map: HashMap<String, i32>,
    name: String,
}

impl Store {
    fn put(&mut self, k: String, v: i32) {
        self.map.insert(k, v);
    }
    fn total(&self) -> i32 {
        let mut t: i32 = 0;
        for (k, v) in &self.map {
            t = t + k.len() as i32 + v;
        }
        t
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: Store = Store {
        map: HashMap::new(),
        name: "s".to_string(),
    };
    s.map.insert("a".to_string(), 1);
    s.put("b".to_string(), 2);
    let mut r: i32 = s.map.len() as i32 * 1000;
    if s.map.contains_key(&"a".to_string()) {
        r = r + 100;
    }
    if let Some(v) = s.map.get(&"b".to_string()) {
        r = r + v;
    }
    s.map.remove(&"a".to_string());
    r = r + s.total();
    r + n * 0
}
"#;
    assert_run(src, &dir, "fmap", &[(0, 2105)]);
}

#[test]
fn hm_string_struct_feld() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fmapstr_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;

struct S {
    m: HashMap<String, String>,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: S = S { m: HashMap::new() };
    s.m.insert("a".to_string(), "alpha".to_string());
    s.m.insert("b".to_string(), "beta".to_string());
    let mut r: i32 = s.m.len() as i32 * 1000;
    if let Some(old) = s.m.insert("a".to_string(), "gamma".to_string()) {
        r = r + old.len() as i32 * 10;
    }
    if let Some(v) = s.m.get(&"b".to_string()) {
        r = r + v.len() as i32;
    }
    if s.m.contains_key(&"b".to_string()) {
        r = r + 100;
    }
    let mut t: i32 = 0;
    for (k, v) in &s.m {
        t = t + k.len() as i32 + v.len() as i32;
    }
    r + t + n * 0
}
"#;
    assert_run(src, &dir, "fmapstr", &[(0, 2165)]);
}


#[test]
fn entry_ketten_auf_struct_feld() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fentry_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;

struct S {
    m: HashMap<String, i32>,
}

struct T {
    m: HashMap<String, String>,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: S = S { m: HashMap::new() };
    s.m.insert("a".to_string(), 1);
    let a: i32 = *s.m.entry("a".to_string()).and_modify(|v| { *v += 5; }).or_insert(0);
    let b: i32 = *s.m.entry("b".to_string()).or_insert(7);
    let c: i32 = *s.m.entry("b".to_string()).or_default();
    let d: i32 = *s.m.entry("c".to_string()).or_default();
    let e: i32 = *s.m.entry("d".to_string()).or_insert_with(|| 9);
    let mut t: T = T { m: HashMap::new() };
    t.m.insert("x".to_string(), "alpha".to_string());
    let u: String = t.m.entry("x".to_string()).and_modify(|v| { *v = "beta".to_string(); }).or_insert("z".to_string()).clone();
    let w: String = t.m.entry("y".to_string()).or_insert("yy".to_string()).clone();
    let mut r: i32 = a * 100000 + b * 10000 + c * 1000 + d * 100 + e * 10 + s.m.len() as i32;
    if u == "beta" {
        r = r + 1000000;
    }
    if w == "yy" {
        r = r + 2000000;
    }
    r + t.m.len() as i32 * 100 + n * 0
}
"#;
    assert_run(src, &dir, "fentry", &[(0, 3677294)]);
}


#[test]
fn btreemap_iteration_sortiert() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_btsort_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::{BTreeMap, BTreeSet};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: BTreeMap<String, i32> = BTreeMap::new();
    m.insert("c".to_string(), 3);
    m.insert("a".to_string(), 1);
    m.insert("b".to_string(), 2);
    m.insert("aa".to_string(), 7);
    m.insert("ab".to_string(), 8);
    m.insert("a".to_string(), 1);
    let mut acc: i32 = 0;
    let mut kl: i32 = 0;
    for (k, v) in &m {
        acc = acc * 10 + v;
        kl = kl + k.len() as i32;
    }
    m.insert("0".to_string(), 9);
    let mut acc2: i32 = 0;
    for (k2, v2) in &m {
        acc2 = acc2 * 10 + v2;
    }
    let e: i32 = *m.entry("bb".to_string()).or_insert(5);
    let mut acc3: i32 = 0;
    for (k3, v3) in &m {
        acc3 = acc3 * 10 + v3;
    }
    let mut s: BTreeSet<String> = BTreeSet::new();
    s.insert("bb".to_string());
    s.insert("a".to_string());
    s.insert("ccc".to_string());
    let mut sl: i32 = 0;
    for x in &s {
        sl = sl * 10 + x.len() as i32;
    }
    let mut sm: BTreeMap<String, String> = BTreeMap::new();
    sm.insert("b".to_string(), "beta".to_string());
    sm.insert("a".to_string(), "alpha".to_string());
    sm.insert("c".to_string(), "gamma".to_string());
    let mut sr: i32 = 0;
    for (sk, sv) in &sm {
        sr = sr * 100 + sk.len() as i32 * 10 + sv.len() as i32;
    }
    let mut r: i32 = 0;
    if let Some(v) = m.get(&"a".to_string()) {
        r = r + v;
    }
    m.remove(&"b".to_string());
    acc * 100000000 + acc2 * 100000 + acc3 * 1000 + sl * 10 + e + r + m.len() as i32 + n * 0 + sr * 0
}
"#;
    assert_run(src, &dir, "btsort", &[(0, 2064878594)]);
}


#[test]
fn vec_pop_option() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vecpop_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    let mut r: i32 = 0;
    if let Some(x) = v.pop() { r = r + x; }
    if let Some(x) = v.pop() { r = r + x * 10; }
    r = r + v.len() as i32 * 100;
    if let Some(x) = v.pop() { r = r + x * 1000; }
    if let Some(x) = v.pop() { r = r + 99999; }
    r + n * 0
}
"#;
    assert_run(src, &dir, "vecpop", &[(5, 1123), (0, 1123)]);
}


#[test]
fn vec_sort_order() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vsort_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.push(1);
    v.push(2);
    v.sort();
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v[0] == 1 { r = r + bit; } bit = bit * 2;
    if v[1] == 2 { r = r + bit; } bit = bit * 2;
    if v[2] == 3 { r = r + bit; } bit = bit * 2;
    let mut w: Vec<i32> = Vec::new();
    w.push(5);
    w.sort();
    if w[0] == 5 { r = r + bit; } bit = bit * 2;
    let mut e: Vec<i32> = Vec::new();
    e.sort();
    if e.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push("b".to_string());
    s.push("a".to_string());
    s.push("c".to_string());
    s.sort();
    if s[0] == "a" { r = r + bit; } bit = bit * 2;
    if s[1] == "b" { r = r + bit; } bit = bit * 2;
    if s[2] == "c" { r = r + bit; } bit = bit * 2;
    let mut m: Vec<i64> = Vec::new();
    m.push(0i64 - 5i64);
    m.push(7i64);
    m.push(0i64);
    m.sort();
    if m[0] == 0i64 - 5i64 { r = r + bit; } bit = bit * 2;
    if m[2] == 7i64 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "vsort", &[(5, 1023), (0, 1023)]);
}


#[test]
fn vec_insert_shift() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vins_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(3);
    v.insert(1, 2);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v.len() == 3 { r = r + bit; } bit = bit * 2;
    if v[0] == 1 && v[1] == 2 && v[2] == 3 { r = r + bit; } bit = bit * 2;
    v.insert(0, 9);
    if v[0] == 9 && v[3] == 3 { r = r + bit; } bit = bit * 2;
    v.insert(v.len(), 7);
    if v.len() == 5 && v[4] == 7 { r = r + bit; } bit = bit * 2;
    let mut e: Vec<i32> = Vec::new();
    e.insert(0, 42);
    if e.len() == 1 && e[0] == 42 { r = r + bit; } bit = bit * 2;
    let mut w: Vec<i32> = Vec::new();
    w.push(10);
    w.insert(0, w[0] + 5);
    if w[0] == 15 && w[1] == 10 { r = r + bit; } bit = bit * 2;
    let mut g: Vec<i32> = Vec::new();
    let mut k: i32 = 0;
    while k < 10 {
        g.push(k);
        k = k + 1;
    }
    g.insert(5, 100);
    if g.len() == 11 && g[5] == 100 && g[6] == 5 && g[10] == 9 { r = r + bit; } bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push("b".to_string());
    s.push("d".to_string());
    s.insert(1, "c".to_string());
    s.insert(0, "a".to_string());
    if s.len() == 4 { r = r + bit; } bit = bit * 2;
    if s[0] == "a" && s[1] == "b" && s[2] == "c" && s[3] == "d" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "vins", &[(5, 511), (0, 511)]);
}

#[test]
fn vec_retain_filter() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vec_retain_filter_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut k: i32 = 0;
    while k < 6 {
        v.push(k);
        k = k + 1;
    }
    v.retain(|x| *x % 2 == 0);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v.len() == 3 { r = r + bit; } bit = bit * 2;
    if v[0] == 0 && v[1] == 2 && v[2] == 4 { r = r + bit; } bit = bit * 2;
    v.retain(|x| *x > 100);
    if v.len() == 0 { r = r + bit; } bit = bit * 2;
    v.push(7);
    v.retain(|x| *x != 7);
    if v.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push("aa".to_string());
    s.push("b".to_string());
    s.push("ccc".to_string());
    s.retain(|x| x.len() > 1);
    if s.len() == 2 { r = r + bit; } bit = bit * 2;
    if s[0] == "aa" && s[1] == "ccc" { r = r + bit; } bit = bit * 2;
    let mut w: Vec<i32> = Vec::new();
    w.retain(|x| *x > 0);
    if w.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut g: Vec<i32> = Vec::new();
    g.push(1);
    g.push(2);
    g.push(3);
    g.push(4);
    g.retain(|x| *x % 2 == 0);
    g.push(5);
    g.retain(|x| *x < 5);
    if g.len() == 2 && g[0] == 2 && g[1] == 4 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "vec_retain_filter", &[(5, 255), (0, 255)]);
}

#[test]
fn vec_remove_return() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vec_remove_return_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(10);
    v.push(20);
    v.push(30);
    v.push(40);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let a: i32 = v.remove(1);
    if a == 20 { r = r + bit; } bit = bit * 2;
    if v.len() == 3 { r = r + bit; } bit = bit * 2;
    if v[0] == 10 && v[1] == 30 && v[2] == 40 { r = r + bit; } bit = bit * 2;
    let b: i32 = v.remove(0);
    if b == 10 && v[0] == 30 { r = r + bit; } bit = bit * 2;
    let c: i32 = v.remove(v.len() - 1);
    if c == 40 && v.len() == 1 { r = r + bit; } bit = bit * 2;
    v.push(5);
    v.push(6);
    let s: i32 = v.remove(1) + v.remove(1);
    if s == 11 && v.len() == 1 && v[0] == 5 { r = r + bit; } bit = bit * 2;
    let mut w: Vec<i64> = Vec::new();
    w.push(7i64);
    w.push(8i64);
    let x: i64 = w.remove(0);
    if x == 7i64 && w.len() == 1 { r = r + bit; } bit = bit * 2;
    let mut f: Vec<f64> = Vec::new();
    f.push(1.5);
    f.push(2.5);
    let y: f64 = f.remove(1);
    if y == 2.5 && f.len() == 1 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "vec_remove_return", &[(5, 223), (0, 223)]);
}

#[test]
fn vec_sort_by_key_closure() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vec_sort_by_key_closure_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.push(1);
    v.push(2);
    v.sort_by_key(|x| -*x);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v[0] == 3 && v[1] == 2 && v[2] == 1 { r = r + bit; } bit = bit * 2;
    let mut w: Vec<i32> = Vec::new();
    w.push(10);
    w.push(-5);
    w.push(7);
    w.sort_by_key(|x| *x * *x);
    if w[0] == -5 && w[1] == 7 && w[2] == 10 { r = r + bit; } bit = bit * 2;
    let mut u: Vec<i64> = Vec::new();
    u.push(9i64);
    u.push(3i64);
    u.push(6i64);
    u.sort_by_key(|x| -*x);
    if u[0] == 9i64 && u[1] == 6i64 && u[2] == 3i64 { r = r + bit; } bit = bit * 2;
    let mut f: Vec<f64> = Vec::new();
    f.push(2.5);
    f.push(1.5);
    f.push(3.5);
    f.sort_by_key(|x| (*x * 10.0) as i32);
    if f[0] == 1.5 && f[1] == 2.5 && f[2] == 3.5 { r = r + bit; } bit = bit * 2;
    let mut e: Vec<i32> = Vec::new();
    e.sort_by_key(|x| *x);
    if e.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut one: Vec<i32> = Vec::new();
    one.push(5);
    one.sort_by_key(|x| *x);
    if one[0] == 5 { r = r + bit; } bit = bit * 2;
    let mut g: Vec<i32> = Vec::new();
    g.push(4);
    g.push(3);
    g.push(2);
    g.push(1);
    g.sort_by_key(|x| *x);
    if g[0] == 1 && g[3] == 4 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "vec_sort_by_key_closure", &[(5, 127), (0, 127)]);
}

#[test]
fn vec_sort_by_comparator() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vec_sort_by_comparator_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.push(1);
    v.push(2);
    v.sort_by(|a, b| a.cmp(b));
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v[0] == 1 && v[1] == 2 && v[2] == 3 { r = r + bit; } bit = bit * 2;
    v.sort_by(|a, b| b.cmp(a));
    if v[0] == 3 && v[1] == 2 && v[2] == 1 { r = r + bit; } bit = bit * 2;
    let mut w: Vec<i64> = Vec::new();
    w.push(5i64);
    w.push(0i64 - 2i64);
    w.push(9i64);
    w.sort_by(|a, b| a.cmp(b));
    if w[0] == 0i64 - 2i64 && w[1] == 5i64 && w[2] == 9i64 { r = r + bit; } bit = bit * 2;
    let mut e: Vec<i32> = Vec::new();
    e.sort_by(|a, b| a.cmp(b));
    if e.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut one: Vec<i32> = Vec::new();
    one.push(7);
    one.sort_by(|a, b| b.cmp(a));
    if one[0] == 7 { r = r + bit; } bit = bit * 2;
    let mut g: Vec<i32> = Vec::new();
    g.push(2);
    g.push(2);
    g.push(1);
    g.push(2);
    g.sort_by(|a, b| a.cmp(b));
    if g[0] == 1 && g[1] == 2 && g[2] == 2 && g[3] == 2 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "vec_sort_by_comparator", &[(5, 63), (0, 63)]);
}

#[test]
fn vec_swap_skalar_string() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vec_swap_skalar_string_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.swap(0, 2);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v[0] == 3 && v[1] == 2 && v[2] == 1 { r = r + bit; } bit = bit * 2;
    v.swap(1, 1);
    if v[1] == 2 { r = r + bit; } bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push("a".to_string());
    s.push("b".to_string());
    s.swap(0, 1);
    if s[0] == "b" && s[1] == "a" { r = r + bit; } bit = bit * 2;
    let mut f: Vec<f64> = Vec::new();
    f.push(1.5);
    f.push(2.5);
    f.swap(0, 1);
    if f[0] == 2.5 && f[1] == 1.5 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "vec_swap_skalar_string", &[(5, 15), (0, 15)]);
}

#[test]
fn vec_dedup_runs() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dedup_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(1);
    v.push(2);
    v.push(2);
    v.push(2);
    v.push(3);
    v.push(1);
    v.dedup();
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v.len() == 4 { r = r + bit; } bit = bit * 2;
    if v[0] == 1 && v[1] == 2 && v[2] == 3 && v[3] == 1 { r = r + bit; } bit = bit * 2;
    let mut e: Vec<i32> = Vec::new();
    e.dedup();
    if e.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut o: Vec<i32> = Vec::new();
    o.push(5);
    o.dedup();
    if o.len() == 1 && o[0] == 5 { r = r + bit; } bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push("a".to_string());
    s.push("a".to_string());
    s.push("b".to_string());
    s.push("a".to_string());
    s.dedup();
    if s.len() == 3 && s[0] == "a" && s[1] == "b" && s[2] == "a" { r = r + bit; } bit = bit * 2;
    let mut f: Vec<f64> = Vec::new();
    f.push(1.5);
    f.push(1.5);
    f.push(2.5);
    f.dedup();
    if f.len() == 2 && f[0] == 1.5 && f[1] == 2.5 { r = r + bit; } bit = bit * 2;
    let mut z: Vec<i32> = Vec::new();
    z.push(7);
    z.push(7);
    z.dedup();
    z.push(7);
    z.dedup();
    if z.len() == 2 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "dedup", &[(5, 63), (0, 63)]);
}

#[test]
fn std_roundup_a() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_roundup_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("ab");
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let a: String = s.repeat(3);
    if a == "ababab" { r = r + bit; } bit = bit * 2;
    if a.len() == 6 { r = r + bit; } bit = bit * 2;
    let z: String = s.repeat(0);
    if z.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut v: Vec<i32> = Vec::new();
    v.push(10); v.push(20); v.push(30); v.push(40);
    let x: i32 = v.swap_remove(1);
    if x == 20 && v.len() == 3 && v[1] == 40 { r = r + bit; } bit = bit * 2;
    let y: i32 = v.swap_remove(2);
    if y == 30 && v.len() == 2 { r = r + bit; } bit = bit * 2;
    let w: String = String::from("  a b\tc\n d  ");
    let c: i32 = w.split_whitespace().count() as i32;
    if c == 4 { r = r + bit; } bit = bit * 2;
    let e: String = String::from("   ");
    if e.split_whitespace().count() as i32 == 0 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    assert_run(src, &dir, "roundup_a", &[(5, 127), (0, 127)]);
}

#[test]
fn hm_remove_chain_bool() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_hm_rmc_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::collections::HashMap;
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert(String::from("a"), 1);
    let mut r: i32 = 0;
    if m.remove(&String::from("zz")).is_none() { r += 1; }
    if m.remove(&String::from("a")).is_some() { r += 2; }
    r + n * 0
}
"#;
    assert_run(src, &dir, "hm_rmc", &[(0, 3), (7, 3)]);
}

#[test]
fn vec_drain_collect_range() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vdc_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = vec![1, 2, 3, 4];
    let d: Vec<i32> = v.drain(1..3).collect();
    let mut r: i32 = 0;
    if d.len() == 2 { r += 1; }
    if v.len() == 2 { r += 2; }
    r + n * 0
}
"#;
    assert_run(src, &dir, "vdc", &[(0, 3), (7, 3)]);
}
