use std::collections::HashMap;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert(format!("a{}", n), n);
    m.insert(format!("b{}", n), n + 1);
    let ka: String = format!("a{}", n);
    let kb: String = format!("b{}", n);
    let mut r: i32 = 0;
    if let Some(x) = m.get_mut(&ka) {
        *x = *x + 10;
        r = r + *x;
    }
    if let Some(y) = m.get_mut(&kb) {
        *y = *y * 2;
        r = r + *y;
    }
    if let Some(z) = m.get_mut(&ka) {
        r = r + *z;
    }
    let ks: String = format!("c{}", n);
    if let Some(_q) = m.get_mut(&ks) {
        r = r + 1000;
    }
    let mut sm: HashMap<String, String> = HashMap::new();
    sm.insert(format!("s{}", n), format!("ab{}", n));
    let kss: String = format!("s{}", n);
    if let Some(v) = sm.get_mut(&kss) {
        *v = format!("{}x", *v);
    }
    if let Some(w) = sm.get(&kss) {
        r = r + w.len() as i32 * 100;
    }
    r + m.len() as i32 * 10000 + sm.len() as i32 * 100000
}
