use std::collections::{BTreeMap, HashMap};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert(String::from("a"), n);
    m.insert(String::from("bb"), n + 1);
    let ck: i32 = m.keys().count() as i32;
    let cv: i32 = m.values().count() as i32;
    let ci: i32 = m.iter().count() as i32;
    let sv: i32 = m.values().sum();
    let mut bt: BTreeMap<String, i64> = BTreeMap::new();
    bt.insert(String::from("x"), 10);
    bt.insert(String::from("y"), 20);
    bt.insert(String::from("z"), 30);
    let sb: i64 = bt.values().sum();
    let cb: i32 = bt.keys().count() as i32;
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if ck == 2 { r = r + bit; } bit = bit * 2;
    if cv == 2 { r = r + bit; } bit = bit * 2;
    if ci == 2 { r = r + bit; } bit = bit * 2;
    if sv == n * 2 + 1 { r = r + bit; } bit = bit * 2;
    if sb == 60 { r = r + bit; } bit = bit * 2;
    if cb == 3 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
