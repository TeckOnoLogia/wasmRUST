const fn bucket(n: i32) -> i32 {
    match n {
        ..=0 => 0,
        1..=9 => 1,
        10..99 => 2,
        _ => 3,
    }
}

const fn clampg(n: i32) -> i32 {
    match n {
        x if x > 10 => 100,
        x if x > 0 => 10,
        _ => 0,
    }
}

const fn guard_lit(n: i32) -> i32 {
    match n {
        0 if n == 0 => 7,
        0 => 8,
        _ => 9,
    }
}

const fn range_or(n: i32) -> i32 {
    match n {
        1 | 3 | 5..=7 => 1,
        _ => 0,
    }
}

const A: i32 = bucket(-5);
const B: i32 = bucket(5);
const C: i32 = bucket(50);
const D: i32 = bucket(100);
const E: i32 = clampg(20);
const F: i32 = clampg(5);
const G: i32 = clampg(-1);
const H: i32 = guard_lit(0);
const I2: i32 = guard_lit(1);
const J: i32 = range_or(6);
const K: i32 = range_or(4);

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    A * 1000000000
        + B * 100000000
        + C * 10000000
        + D * 1000000
        + E * 100000
        + F * 10000
        + G * 1000
        + H * 100
        + I2 * 10
        + J
        + K
        + n
}
