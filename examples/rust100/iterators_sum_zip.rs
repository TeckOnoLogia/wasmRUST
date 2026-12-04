#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v.push(3);
    let s: i32 = v.iter().sum();
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    a.push(n + 1);
    a.push(3);
    let d: i32 = a.into_iter().map(|x| x * 2).sum();
    let mut b: Vec<i32> = Vec::new();
    b.push(10);
    b.push(100);
    let mut z: i32 = 0;
    for (x, y) in v.iter().zip(b.iter()) {
        z = z + x * y;
    }
    let mut c: Vec<i64> = Vec::new();
    c.push(n as i64);
    c.push(2i64);
    let f: i64 = c.into_iter().fold(0i64, |acc, x| acc + x * x);
    s * 10000 + d * 100 + z + f as i32
}
