#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: f64 = n as f64 - 2.0;
    let a: f64 = x.signum();
    let b: f64 = x.copysign(-1.0);
    let three: f64 = 3.0;
    let h: f64 = three.hypot(4.0);
    let c: f64 = x.clamp(-0.5, 0.5);
    let i: i32 = n.clamp(-1, 3);
    let z: f64 = 0.0;
    let nz: f64 = -z;
    let s0: f64 = z.signum();
    let s1: f64 = nz.signum();
    let nan: f64 = z / z;
    let sn: f64 = nan.signum();
    let mut r: i32 = 0;
    if a == 1.0 || a == -1.0 { r = r + 1; }
    if b <= 0.0 { r = r + 2; }
    if h == 5.0 { r = r + 4; }
    if c >= -0.5 && c <= 0.5 { r = r + 8; }
    if i >= -1 && i <= 3 { r = r + 16; }
    if 1.0 / s0 > 0.0 { r = r + 32; }
    if 1.0 / s1 < 0.0 { r = r + 64; }
    if sn != sn { r = r + 128; }
    r + (c * 10.0) as i32 + i * 1000 + (a * 100.0) as i32 + (b * 10000.0) as i32
}
