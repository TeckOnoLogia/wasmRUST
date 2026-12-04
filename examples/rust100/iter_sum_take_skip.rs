#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < 6 {
        v.push(i + 1);
        i = i + 1;
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let a: i32 = v.iter().take(3).sum();
    if a == 6 { r = r + bit; } bit = bit * 2;
    let b: i32 = v.iter().skip(3).sum();
    if b == 15 { r = r + bit; } bit = bit * 2;
    let c: i32 = v.iter().skip(1).take(2).sum();
    if c == 5 { r = r + bit; } bit = bit * 2;
    let d: i32 = v.iter().take(4).skip(1).sum();
    if d == 9 { r = r + bit; } bit = bit * 2;
    let e: i32 = v.iter().take(n as usize).sum();
    if e == 15 { r = r + bit; } bit = bit * 2;
    let f: i32 = v.iter().map(|x| *x * 2).take(2).sum();
    if f == 6 { r = r + bit; } bit = bit * 2;
    let g: i32 = v.iter().take(0).sum();
    if g == 0 { r = r + bit; } bit = bit * 2;
    let h: i32 = v.iter().skip(100).sum();
    if h == 0 { r = r + bit; } bit = bit * 2;
    let k: i32 = v.iter().take(100).sum();
    if k == 21 { r = r + bit; } bit = bit * 2;
    let m: i64 = v.iter().map(|x| (*x as i64) * 3i64).take(2).sum();
    if m == 9i64 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
