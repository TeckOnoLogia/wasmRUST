use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, String> = HashMap::new();
    m.insert("a".to_string(), "alpha".to_string());
    let mut r: i32 = 0;
    let d1: String = m.entry("a".to_string()).or_default().clone();
    if d1 == "alpha" {
        r = r + 1;
    }
    let d2: String = m.entry("b".to_string()).or_default().clone();
    if d2.is_empty() {
        r = r + 2;
    }
    let d3: String = m.entry("c".to_string()).or_insert("x".to_string()).clone();
    if d3 == "x" {
        r = r + 4;
    }
    let d4: String = m.entry("d".to_string()).or_insert_with(|| "yy".to_string()).clone();
    if d4 == "yy" {
        r = r + 8;
    }
    if *m.entry("a".to_string()).or_default() == "alpha" {
        r = r + 16;
    }
    let c1: String = m.entry("a".to_string()).and_modify(|v| { *v = "beta".to_string(); }).or_insert("z".to_string()).clone();
    if c1 == "beta" {
        r = r + 32;
    }
    let c2: String = m.entry("zz".to_string()).and_modify(|v| { *v = "neu".to_string(); }).or_insert("q".to_string()).clone();
    if c2 == "q" {
        r = r + 64;
    }
    if let Some(v) = m.get(&"a".to_string()) {
        if v == "beta" {
            r = r + 128;
        }
    }
    r + m.len() as i32 * 1000 + n * 0
}
