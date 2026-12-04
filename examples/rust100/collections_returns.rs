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
