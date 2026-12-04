const IMAX: i32 = i32::MAX;
const IMIN: i32 = i32::MIN;
const LMAX: i64 = i64::MAX;
const LMIN: i64 = i64::MIN;
const FMAX: f64 = f64::MAX;
const FMIN: f64 = f64::MIN;
const EPS: f64 = f64::EPSILON;
const FPMIN: f64 = f64::MIN_POSITIVE;
const EMAX: f32 = f32::MAX;
const EMIN: f32 = f32::MIN;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if IMAX == 2147483647 {
        r += 1;
    }
    if IMIN == -2147483648 {
        r += 2;
    }
    if LMAX > 0 {
        r += 4;
    }
    if LMIN < 0 {
        r += 8;
    }
    if FMAX > 0.0 {
        r += 16;
    }
    if FMIN < 0.0 {
        r += 32;
    }
    if EPS > 0.0 {
        r += 64;
    }
    if FPMIN > 0.0 {
        r += 128;
    }
    if EMAX > 0.0 {
        r += 256;
    }
    if EMIN < 0.0 {
        r += 512;
    }
    if (IMAX as i64) - (IMIN as i64) == 4294967295 {
        r += 1024;
    }
    if 1.5e3 == 1500.0 {
        r += 2048;
    }
    if 3.5e2f32 == 350.0 {
        r += 4096;
    }
    if FPMIN == 2.2250738585072014e-308 {
        r += 8192;
    }
    r + 114688 + n * 0
}
