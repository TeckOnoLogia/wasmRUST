fn sum_skip(n: i32) -> i32 {
    let mut s: i32 = 0;
    for i in 0..n {
        if i == 3 {
            continue;
        }
        if i > 7 {
            break;
        }
        s += i;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    sum_skip(n + 5) * 100 + n
}
