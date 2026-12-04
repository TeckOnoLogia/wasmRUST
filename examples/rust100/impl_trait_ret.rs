use std::fmt::Display;

fn triple(n: i32) -> impl Display {
    n * 3
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let s: String = format!("{}", triple(5));
    if s == "15" {
        r += 1;
    }
    let s2: String = format!("{}", triple(-2));
    if s2 == "-6" {
        r += 2;
    }
    r + n * 0
}
