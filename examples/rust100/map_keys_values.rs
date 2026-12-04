use std::collections::{BTreeMap, HashMap};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert(String::from("a"), n);
    m.insert(String::from("bb"), n + 1);
    m.insert(String::from("ccc"), n + 2);
    let mut klen: i32 = 0;
    let mut nk: i32 = 0;
    for k in m.keys() {
        klen = klen + k.len() as i32;
        nk = nk + 1;
    }
    let mut vsum: i32 = 0;
    let mut nv: i32 = 0;
    for v in m.values() {
        vsum = vsum + v;
        nv = nv + 1;
    }
    let mut bt: BTreeMap<String, i32> = BTreeMap::new();
    bt.insert(String::from("b"), 2);
    bt.insert(String::from("a"), 1);
    bt.insert(String::from("c"), 3);
    let mut order: i32 = 0;
    let mut pos: i32 = 0;
    for k in bt.keys() {
        if pos == 0 && k == "a" { order = order + 1; }
        if pos == 1 && k == "b" { order = order + 2; }
        if pos == 2 && k == "c" { order = order + 4; }
        pos = pos + 1;
    }
    let mut ssum: i32 = 0;
    for v in bt.values() {
        ssum = ssum + v;
    }
    let mut sm: HashMap<String, String> = HashMap::new();
    sm.insert(String::from("x"), String::from("aa"));
    sm.insert(String::from("y"), String::from("bb"));
    let mut hits: i32 = 0;
    for v in sm.values() {
        if v == "aa" { hits = hits + 1; }
        if v == "bb" { hits = hits + 1; }
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if nk == 3 { r = r + bit; } bit = bit * 2;
    if klen == 6 { r = r + bit; } bit = bit * 2;
    if nv == 3 { r = r + bit; } bit = bit * 2;
    if vsum == n * 3 + 3 { r = r + bit; } bit = bit * 2;
    if order == 7 { r = r + bit; } bit = bit * 2;
    if ssum == 6 { r = r + bit; } bit = bit * 2;
    if hits == 2 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
