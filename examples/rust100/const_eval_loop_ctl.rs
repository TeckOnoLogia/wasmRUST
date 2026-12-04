const fn collatz_loop(mut n: i32) -> i32 {
    let mut steps: i32 = 0;
    loop {
        if n == 1 {
            break;
        }
        if n % 2 == 0 {
            n = n / 2;
        } else {
            n = n * 3 + 1;
        }
        steps = steps + 1;
    }
    steps
}

const fn count_odd_until(n: i32) -> i32 {
    let mut c: i32 = 0;
    let mut i: i32 = 0;
    while i < n {
        i = i + 1;
        if i % 2 == 0 {
            continue;
        }
        if i > 7 {
            break;
        }
        c = c + 1;
    }
    c
}

const fn sum_first(n: i32) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    loop {
        if i >= n {
            break;
        }
        s = s + i;
        i = i + 1;
    }
    s
}

const fn tri(n: i32) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    while i < n {
        let mut j: i32 = 0;
        loop {
            if j > i {
                break;
            }
            s = s + 1;
            j = j + 1;
        }
        i = i + 1;
    }
    s
}

const A: i32 = collatz_loop(6);
const B: i32 = count_odd_until(20);
const C: i32 = sum_first(5);
const D: i32 = tri(4);

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    A * 100000 + B * 10000 + C * 1000 + D * 100 + n
}
