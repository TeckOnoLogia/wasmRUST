#[no_mangle]
pub extern "C" fn run(n: i32) -> f64 {
    let mut f: f64 = 1.0;
    let mut i: i32 = 0;
    while i < n {
        f = f * 1.25 + 0.5 / (i as f64 + 1.0);
        i += 1;
    }
    f - 0.0
}
