#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = 3000000000.0 as i32;
    let b: i32 = (0.0 - 3000000000.0) as i32;
    let c: i32 = (0.0 / 0.0) as i32;
    let mut f: f64 = 0.5;
    let mut i: i32 = 0;
    while i < n {
        f = f * 1.5 + 0.25;
        i += 1;
    }
    a + b + c + (f * 1000.0) as i32 + n
}
