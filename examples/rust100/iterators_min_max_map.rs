#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n * 100);
    v.push(2);
    v.push(9);
    v.push(-4);
    let mut r: i32 = 0;
    if let Some(mx) = v.iter().map(|x| x * 3).max() {
        r = r + mx;
    }
    if let Some(mn) = v.iter().map(|x| x - 10).min() {
        r = r + mn * 10;
    }
    if let Some(a) = v.iter().map(|x| x / 2).max() {
        r = r + a * 100;
    }
    let mut q: Vec<i64> = Vec::new();
    q.push(5i64);
    q.push(n as i64 + 100);
    if let Some(z) = q.iter().map(|x| x * 2).min() {
        r = r + (z as i32) * 1000;
    }
    r + n * 0
}
