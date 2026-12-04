const fn double(x: i32) -> i32 {
    x * 2
}

const fn add(a: i32, b: i32) -> i32 {
    a + b
}

const fn mix(a: i32) -> i32 {
    add(a, double(3))
}

const fn low_bits(x: i32) -> i32 {
    x & 7
}

const fn half(x: f64) -> f64 {
    x / 2.0
}

const fn scale64(x: i64) -> i64 {
    x * 3
}

const fn flag(x: i32) -> bool {
    x > 10
}

const fn both(a: bool, b: bool) -> bool {
    a && b
}

const A: i32 = double(3);
const B: i32 = add(A, 4);
const C: i32 = mix(2);
const D: i32 = 5 * double(2);
const L: i32 = low_bits(21);
const H: f64 = half(3.0);
const S: i64 = scale64(4);
const F1: bool = flag(11);
const F2: bool = both(F1, flag(3));

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = A + B + C + D + L;
    if H == 1.5 {
        r = r + 100;
    }
    if S == 12i64 {
        r = r + 200;
    }
    if F1 {
        r = r + 400;
    }
    if !F2 {
        r = r + 800;
    }
    r + n
}
