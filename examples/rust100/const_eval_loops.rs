const fn sum_to(n: i32) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    while i < n {
        s = s + i;
        i = i + 1;
    }
    s
}

const fn collatz(mut n: i32) -> i32 {
    let mut steps: i32 = 0;
    while n != 1 {
        if n % 2 == 0 {
            n = n / 2;
        } else {
            n = n * 3 + 1;
        }
        steps = steps + 1;
    }
    steps
}

const fn count_pos(a: i32, b: i32) -> i32 {
    let mut c: i32 = 0;
    if a > 0 {
        c = c + 1;
    }
    if b > 0 {
        c = c + 1;
    }
    c
}

const fn sum_sq(n: i32) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    while i < n {
        let sq: i32 = i * i;
        s = s + sq;
        i = i + 1;
    }
    s
}

const fn gcd(mut a: i32, mut b: i32) -> i32 {
    while b != 0 {
        let t: i32 = b;
        b = a % b;
        a = t;
    }
    a
}

const S1: i32 = sum_to(5);
const S2: i32 = collatz(6);
const P: i32 = count_pos(3, -1);
const Q: i32 = sum_sq(4);
const G: i32 = gcd(48, 18);

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    S1 * 100000 + S2 * 10000 + P * 1000 + Q * 100 + G * 10 + n
}
