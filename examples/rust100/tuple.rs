fn divmod(a: i32, b: i32) -> (i32, i32) {
    if b == 0 {
        return (0, 0);
    }
    (a / b, a % b)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (q, r) = divmod(n + 10, 3);
    q * 10 + r
}
