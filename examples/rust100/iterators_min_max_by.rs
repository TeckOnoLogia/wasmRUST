use std::cmp::Ordering;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n * 100);
    v.push(3);
    v.push(8);
    v.push(-5);
    let mut r: i32 = 0;
    if let Some(a) = v.iter().min_by(|x, y| x.cmp(y)) {
        r = r + a * 10;
    }
    if let Some(b) = v.iter().max_by(|x, y| x.cmp(y)) {
        r = r + b * 100;
    }
    let mut q: Vec<i64> = Vec::new();
    q.push(5i64);
    q.push(n as i64 * 3 + 10);
    if let Some(d) = q.iter().max_by(|x, y| x.cmp(y)) {
        r = r + (*d as i32) * 1000;
    }
    let x: i32 = 3;
    let y: i32 = 5;
    let o: Ordering = x.cmp(&y);
    if o == Ordering::Less {
        r = r + 1;
    }
    r + n * 0
}
