fn drain(n: i32) -> i32 {
    let mut rest: Option<i32> = Some(n);
    let mut s: i32 = 0;
    while let Some(v) = rest {
        s += v;
        if v <= 1 {
            rest = None;
        } else {
            rest = Some(v - 1);
        }
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    drain(n) + n
}
