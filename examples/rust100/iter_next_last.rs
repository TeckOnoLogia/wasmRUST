#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(7);
    let mut s: Vec<String> = Vec::new();
    s.push(format!("ab{}", n));
    let mut r: i32 = 0;
    if let Some(a) = v.iter().next() {
        r = r + a;
    }
    if let Some(b) = v.iter().last() {
        r = r + b * 10;
    }
    if let Some(q) = s.iter().next() {
        r = r + q.len() as i32 * 100;
    }
    if let Some(c) = v.into_iter().last() {
        r = r + c * 1000;
    }
    r
}
