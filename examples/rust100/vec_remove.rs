#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(10);
    v.push(20);
    v.push(30);
    v.push(40);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let a: i32 = v.remove(1);
    if a == 20 { r = r + bit; } bit = bit * 2;
    if v.len() == 3 { r = r + bit; } bit = bit * 2;
    if v[0] == 10 && v[1] == 30 && v[2] == 40 { r = r + bit; } bit = bit * 2;
    let b: i32 = v.remove(0);
    if b == 10 && v[0] == 30 { r = r + bit; } bit = bit * 2;
    let c: i32 = v.remove(v.len() - 1);
    if c == 40 && v.len() == 1 { r = r + bit; } bit = bit * 2;
    v.push(5);
    v.push(6);
    let s: i32 = v.remove(1) + v.remove(1);
    if s == 11 && v.len() == 1 && v[0] == 5 { r = r + bit; } bit = bit * 2;
    let mut w: Vec<i64> = Vec::new();
    w.push(7i64);
    w.push(8i64);
    let x: i64 = w.remove(0);
    if x == 7i64 && w.len() == 1 { r = r + bit; } bit = bit * 2;
    let mut f: Vec<f64> = Vec::new();
    f.push(1.5);
    f.push(2.5);
    let y: f64 = f.remove(1);
    if y == 2.5 && f.len() == 1 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
