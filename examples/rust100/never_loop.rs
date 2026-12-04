fn scan(n: i32) -> i32 {
    let mut i: i32 = 0;
    loop {
        if i >= n {
            return i;
        }
        i += 1;
        if i == 5 {
            break;
        }
    }
    100
}

fn while_div(n: i32) -> i32 {
    let mut s: i32 = 0;
    while s < n {
        if s == 3 {
            return 33;
        }
        s += 1;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    scan(n) * 10 + while_div(n)
}
