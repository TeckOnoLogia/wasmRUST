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

#[derive(Clone, PartialEq)]
enum Mid {
    X,
    Y(Inner),
}

#[derive(Clone, PartialEq)]
enum L1 {
    A,
    B(Mid),
}

#[derive(Clone, PartialEq)]
struct Holder {
    e: E,
    tag: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let a: E = E::V(Inner::U);
    let b: E = E::V(Inner::U);
    let c: E = E::V(Inner::W);
    let d: E = E::V(Inner::M(5));
    let e: E = E::V(Inner::M(6));
    let f: E = E::V(Inner::S(String::from("x")));
    let g: E = E::V(Inner::S(String::from("x")));
    let h: E = E::V(Inner::S(String::from("y")));
    let none: E = E::N;

    if a == b {
        r += bit;
    }
    bit = bit * 2;
    if a != c {
        r += bit;
    }
    bit = bit * 2;
    if d == e {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if f == g {
        r += bit;
    }
    bit = bit * 2;
    if f == h {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if none == a {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if d != e {
        r += bit;
    }
    bit = bit * 2;

    let l1: L1 = L1::B(Mid::Y(Inner::M(5)));
    let l2: L1 = L1::B(Mid::Y(Inner::M(5)));
    let l3: L1 = L1::B(Mid::Y(Inner::M(6)));
    let l4: L1 = L1::B(Mid::X);
    let l5: L1 = L1::B(Mid::Y(Inner::S(String::from("q"))));
    let l6: L1 = L1::B(Mid::Y(Inner::S(String::from("r"))));

    if l1 == l2 {
        r += bit;
    }
    bit = bit * 2;
    if l1 == l3 {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if l1 == l4 {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if l5 == l6 {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let s1: Holder = Holder { e: E::V(Inner::M(7)), tag: 1 };
    let s2: Holder = Holder { e: E::V(Inner::M(7)), tag: 2 };
    let s3: Holder = Holder { e: E::V(Inner::M(8)), tag: 1 };
    if s1.e == s2.e {
        r += bit;
    }
    bit = bit * 2;
    if s1.e == s3.e {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if s1 == s2 {
        r += 10000;
    } else {
        r += bit;
    }

    r + n * 0
}
