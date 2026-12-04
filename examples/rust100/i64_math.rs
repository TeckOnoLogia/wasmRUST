#[no_mangle]
pub extern "C" fn run(n: i32) -> i64 {
    let mut s: i64 = 0;
    let mut i: i32 = 0;
    while i < n {
        s = s * 3 + (i as i64);
        i += 1;
    }
    s - (n as i64)
}
