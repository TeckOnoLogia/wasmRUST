#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let zero: f64 = 0.0;
    let nan: f64 = zero / zero;
    let cn: f64 = nan.clamp(-1.0, 1.0);
    let p: f64 = 1.5;
    let nz: f64 = -0.0;
    let c: f64 = p.copysign(nz);
    let q: f64 = -2.5;
    let c2: f64 = q.copysign(zero);
    let s0: f64 = zero.signum();
    let s1: f64 = nz.signum();
    let sn: f64 = nan.signum();
    let mut r: i32 = 0;
    if cn != cn {
        r = r + 1;
    }
    if 1.0 / c < 0.0 {
        r = r + 2;
    }
    if c2 == 2.5 {
        r = r + 4;
    }
    if s0 == 1.0 {
        r = r + 8;
    }
    if s1 == -1.0 {
        r = r + 16;
    }
    if sn != sn {
        r = r + 32;
    }
    r + n * 0
}
