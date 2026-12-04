fn fib(n: i32) -> i32 {
    let mut a: i32 = 0;
    let mut b: i32 = 1;
    let mut i: i32 = 0;
    while i < n {
        let t: i32 = a + b;
        a = b;
        b = t;
        i += 1;
    }
    a
}

fn mix(a: i32, b: i32) -> i32 {
    if a > b {
        a - b
    } else {
        b - a
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = fib(10);
    r += mix(9, 4) * 3;
    r + n * 2
}

// expect-run: 70
