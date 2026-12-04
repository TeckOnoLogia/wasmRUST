#[derive(Clone, PartialEq)]
enum Inner {
    U,
    W,
    M(i32),
    S(String),
}

#[derive(Clone, PartialEq)]
enum E {
    V(Inner),
    N,
    L(Inner, i32),
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let a: E = E::V(Inner::U);
    let b: E = E::V(Inner::W);
    let c: E = E::V(Inner::M(5));
    let d: E = E::V(Inner::S(String::from("x")));

    if a == E::V(Inner::U) {
        r += bit;
    }
    bit = bit * 2;
    if b == E::V(Inner::U) {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if c == E::V(Inner::M(5)) {
        r += bit;
    }
    bit = bit * 2;
    if c == E::V(Inner::M(6)) {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if d == E::V(Inner::S(String::from("x"))) {
        r += bit;
    }
    bit = bit * 2;
    if a != E::V(Inner::W) {
        r += bit;
    }
    bit = bit * 2;
    if c != E::V(Inner::M(5)) {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    if matches!(a, E::V(Inner::U)) {
        r += bit;
    }
    bit = bit * 2;
    if matches!(b, E::V(Inner::U)) {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if matches!(c, E::V(Inner::M(5))) {
        r += bit;
    }
    bit = bit * 2;
    if matches!(c, E::V(Inner::M(6))) {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if matches!(a, E::V(Inner::U)) || matches!(c, E::V(Inner::M(5))) {
        r += bit;
    }
    bit = bit * 2;

    let l1: E = E::L(Inner::U, 3);
    if l1 == E::L(Inner::U, 3) {
        r += bit;
    }
    bit = bit * 2;
    if l1 == E::L(Inner::W, 3) {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if l1 == E::L(Inner::U, 4) {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let empty: E = E::N;
    if empty == E::N {
        r += bit;
    }

    r + n * 0
}
