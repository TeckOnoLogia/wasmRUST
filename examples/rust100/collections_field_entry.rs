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
