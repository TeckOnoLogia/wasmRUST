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
    let mut t: BTreeMap<String, String> = BTreeMap::new();
    t.insert("x".to_string(), "alpha".to_string());
    if let Some(s) = t.get("x") {
        acc = acc + s.len() as i32;
    }
    acc + m.len() as i32 + t.len() as i32
}
