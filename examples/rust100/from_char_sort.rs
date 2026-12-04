#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i64 = i64::from(n);
    let b: f64 = f64::from(n);
    let f: f32 = 1.5f32;
    let c: f64 = f64::from(f);
    let d: i32 = i32::from(n);
    let e: i64 = i64::from(a);
    let mut r: i32 = 0;
    r = r + a as i32 + b as i32 + c as i32 + d + e as i32;
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.push(1);
    v.push(2);
    v.sort_unstable();
    r = r + v[0] * 10 + v[1] * 100 + v[2] * 1000;
    let mut w: Vec<i32> = Vec::new();
    w.push(-n);
    w.push(7);
    w.push(2);
    w.sort_unstable_by_key(|x| -x);
    r = r + w[0] * 7 + w[1] * 70 + w[2] * 700;
    let ch: char = 'A';
    if ch.is_alphabetic() {
        r = r + 1;
    }
    if ch.is_uppercase() {
        r = r + 2;
    }
    if !ch.is_numeric() {
        r = r + 4;
    }
    if !ch.is_lowercase() {
        r = r + 64;
    }
    let dg: char = '7';
    if dg.is_numeric() {
        r = r + 8;
    }
    if dg.is_alphanumeric() {
        r = r + 16;
    }
    let sp: char = ' ';
    if sp.is_whitespace() {
        r = r + 32;
    }
    let lo: char = 'z';
    if lo.is_lowercase() {
        r = r + 128;
    }
    r + n * 0
}
