use std::collections::{BTreeMap, BTreeSet};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: BTreeMap<String, i32> = BTreeMap::new();
    m.insert("c".to_string(), 3);
    m.insert("a".to_string(), 1);
    m.insert("b".to_string(), 2);
    m.insert("aa".to_string(), 7);
    m.insert("ab".to_string(), 8);
    let mut acc: i32 = 0;
    for (k, v) in &m {
        acc = acc * 10 + v;
        let _ = k.len();
    }
    m.insert("0".to_string(), 9);
    let mut acc2: i32 = 0;
    for (k2, v2) in &m {
        acc2 = acc2 * 10 + v2;
        let _ = k2.len();
    }
    let mut s: BTreeSet<String> = BTreeSet::new();
    s.insert("bb".to_string());
    s.insert("a".to_string());
    s.insert("ccc".to_string());
    let mut sl: i32 = 0;
    for x in &s {
        sl = sl * 10 + x.len() as i32;
    }
    acc * 1000000 + acc2 * 100 + sl + n * 0
}
