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
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let a: E = E::V(Inner::U);
    let b: E = E::V(Inner::W);
    let c: E = E::V(Inner::M(5));
    let d: E = E::V(Inner::M(6));
    let e: E = E::V(Inner::S(String::from("x")));
    let f: E = E::N;

    if matches!(c, E::V(Inner::M(_))) {
        r += bit;
    }
    bit = bit * 2;
    if matches!(d, E::V(Inner::M(_))) {
        r += bit;
    }
    bit = bit * 2;
    if matches!(a, E::V(Inner::M(_))) {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if matches!(b, E::V(Inner::M(_))) {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if matches!(e, E::V(Inner::M(_))) {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if matches!(f, E::V(Inner::M(_))) {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    if matches!(a, E::V(Inner::U)) {
        r += bit;
    }
    bit = bit * 2;
    if matches!(c, E::V(_)) {
        r += bit;
    }
    bit = bit * 2;
    if matches!(f, E::N) {
        r += bit;
    }
    bit = bit * 2;

    if matches!(c, E::V(Inner::M(_))) && matches!(a, E::V(Inner::U)) {
        r += bit;
    }
    bit = bit * 2;
    if !matches!(b, E::V(Inner::M(_))) {
        r += bit;
    }

    r + n * 0
}
