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
