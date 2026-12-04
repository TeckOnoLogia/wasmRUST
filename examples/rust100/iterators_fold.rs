#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v.push(3);
    let sum: i32 = v.into_iter().fold(0, |acc, x| acc + x);
    let mut v2: Vec<i32> = Vec::new();
    v2.push(n);
    v2.push(n + 1);
    v2.push(3);
    let maxv: i32 = v2
        .into_iter()
        .fold(0 - 100, |acc, x| if x > acc { x } else { acc });
    let mut a: Vec<i64> = Vec::new();
    a.push(n as i64);
    a.push(2i64);
    let s: i64 = a.into_iter().fold(0i64, |acc, x| acc + x * x);
    let mut b: Vec<f64> = Vec::new();
    b.push(n as f64);
    b.push(1.5);
    let k: f64 = 2.0;
    let f: f64 = b.into_iter().fold(0.0, |acc, x| acc + x * k);
    sum * 10000 + maxv * 10 + s as i32 * 2 + f as i32
}
