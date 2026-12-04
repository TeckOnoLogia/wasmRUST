#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: f64 = 1.5 + n as f64;
    let mut r: i32 = 0;
    if x.mul_add(2.0, 1.0) == x * 2.0 + 1.0 {
        r = r + 1;
    }
    if 2.0f64.mul_add(3.0, 1.0) == 7.0 {
        r = r + 2;
    }
    if (0.5f64).mul_add(-8.0, 0.25) == -3.75 {
        r = r + 4;
    }
    let f: f32 = 1.25f32;
    if f.mul_add(4.0f32, 0.5f32) == 5.5f32 {
        r = r + 8;
    }
    if (x * 3.0).mul_add(x, 2.0) == (x * 3.0) * x + 2.0 {
        r = r + 16;
    }
    let fast: f64 = f64::mul_add(x, 2.0, 1.0);
    if fast == x.mul_add(2.0, 1.0) {
        r = r + 32;
    }
    r + n * 0
}
