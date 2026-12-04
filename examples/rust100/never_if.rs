fn pick(c: i32) -> i32 {
    let x: i32 = if c > 0 { 10 } else { return -1; };
    x + c
}

fn guard(c: i32) -> i32 {
    if c == 0 {
        return 99;
    }
    5
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    pick(n) * 10 + guard(n)
}
