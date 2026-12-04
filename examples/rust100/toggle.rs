fn parity(n: i32) -> i32 {
    let mut b: bool = false;
    let mut i: i32 = 0;
    while i < n {
        b.toggle();
        i += 1;
    }
    if b { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    parity(n) * 10 + n
}
