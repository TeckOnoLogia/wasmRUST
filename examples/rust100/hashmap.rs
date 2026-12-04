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
    let mut s: HashMap<String, String> = HashMap::new();
    s.insert("x".to_string(), "alpha".to_string());
    s.insert("y".to_string(), "beta".to_string());
    if let Some(t) = s.get("x") {
        acc = acc + t.len() as i32;
    }
    acc + m.len() as i32 + s.len() as i32
}
