use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    let mut i: i32 = 0;
    while i < 4 {
        let k: String = format!("k{}", i);
        m.insert(k, i * i);
        i = i + 1;
    }
    let mut total: i32 = 0;
    for (k, v) in m.iter() {
        total = total + k.len() as i32 * 10 + v;
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if m.len() == 4 { r = r + bit; } bit = bit * 2;
    if total == 112 { r = r + bit; } bit = bit * 2;
    if let Some(x) = m.get("k2") { r = r + x; }
    bit = bit * 2;
    if m.contains_key("k3") { r = r + bit; } bit = bit * 2;
    if let Some(o) = m.insert(String::from("k1"), 99) { r = r + o * 1000; }
    bit = bit * 2;
    if let Some(q) = m.get("k1") {
        if *q == 99 { r = r + bit; }
    }
    bit = bit * 2;
    r + n * 0
}
