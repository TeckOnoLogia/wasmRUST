use std::collections::BTreeSet;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: BTreeSet<String> = BTreeSet::new();
    s.insert("a".to_string());
    s.insert("b".to_string());
    s.insert("a".to_string());
    let mut r: i32 = s.len() as i32 * 100;
    if s.contains("a") {
        r = r + 10;
    }
    if s.contains("zz") {
        r = r + 1000;
    }
    s.remove("b");
    if s.contains("b") {
        r = r + 10000;
    }
    r + s.len() as i32 + n
}
