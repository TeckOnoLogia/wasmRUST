const fn classify(n: i32) -> i32 {
    match n {
        0 => 10,
        1 | 2 => 20,
        _ => 30,
    }
}

const fn boolv(b: bool) -> i32 {
    match b {
        true => 1,
        false => 2,
    }
}

const fn bool_pick(b: bool) -> i32 {
    match b {
        true => 7,
        _ => 9,
    }
}

const fn bool_or(b: bool) -> i32 {
    match b {
        true | false => 5,
    }
}

const A: i32 = classify(0);
const B: i32 = classify(2);
const C: i32 = classify(9);
const D: i32 = boolv(true);
const E: i32 = boolv(false);
const F: i32 = bool_pick(false);
const G: i32 = bool_or(true);

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    A * 100000 + B * 10000 + C * 1000 + D * 100 + E * 10 + F + G + n
}
