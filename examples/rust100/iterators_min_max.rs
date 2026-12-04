#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(2);
    v.push(9);
    v.push(-4);
    let mut r: i32 = 0;
    if let Some(mx) = v.iter().max() {
        r = r + mx;
    }
    if let Some(mn) = v.iter().min() {
        r = r + mn * 10;
    }
    let mut e: Vec<i32> = Vec::new();
    if let Some(x) = e.iter().max() {
        r = r + 1000 + x;
    } else {
        r = r + 7;
    }
    let mut a: Vec<i64> = Vec::new();
    a.push(5i64);
    a.push(n as i64 + 100);
    if let Some(x2) = a.iter().max() {
        r = r + (*x2 as i32) * 100;
    }
    r + n * 0
}
