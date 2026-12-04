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
