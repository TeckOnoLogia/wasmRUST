#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = n.abs();
    let b: i32 = n.min(3);
    let c: i32 = n.max(3);
    let d: i32 = n.pow(2);
    let e0: i64 = n as i64;
    let e: i64 = e0.abs();
    let f: i32 = n.signum();
    let g: i32 = n.div_euclid(3);
    let h: i32 = n.rem_euclid(3);
    let big: i64 = e * 3i64 + d as i64;
    let x: f64 = n as f64 - 2.5;
    let fa: f64 = x.abs();
    let fb: f64 = x.min(1.0);
    let fc: f64 = x.max(1.0);
    let mut r: i32 = 0;
    if x.is_nan() {
        r = r + 1;
    }
    if x.is_finite() {
        r = r + 2;
    }
    if x.is_infinite() {
        r = r + 4;
    }
    let zero: f64 = 0.0;
    let one: f64 = 1.0;
    let inf: f64 = one / zero;
    if inf.is_infinite() {
        r = r + 8;
    }
    if inf.is_finite() {
        r = r + 16;
    }
    if one.is_nan() {
        r = r + 32;
    }
    let fl: i32 = (fa + fb + fc) as i32;
    a * 100000 + b * 10000 + c * 1000 + d * 100 + f * 10 + g + h
        + (big as i32) * 7 + fl * 3 + r
}
