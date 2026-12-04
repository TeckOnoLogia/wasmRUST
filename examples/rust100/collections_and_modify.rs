use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".to_string(), 1);
    let c1: i32 = *m.entry("a".to_string()).and_modify(|v| { *v += 10; }).or_insert(0);
    let c2: i32 = *m.entry("b".to_string()).and_modify(|v| { *v += 10; }).or_insert(5);
    let c3: i32 = *m.entry("b".to_string()).and_modify(|v| { *v *= 2; }).or_default();
    let c4: i32 = *m.entry("c".to_string()).and_modify(|v| { *v += 100; }).or_default();
    let c5: i32 = *m.entry("a".to_string()).and_modify(|v| { *v = *v + 2; }).or_insert(0);
    c1 * 100000 + c2 * 10000 + c3 * 1000 + c4 * 100 + c5 * 10 + m.len() as i32 + n * 0
}
