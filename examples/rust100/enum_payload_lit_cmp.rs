#[derive(PartialEq)]
enum E {
    A,
    S(String),
    B(i32, i32),
}

#[derive(PartialEq)]
struct W {
    e: E,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e: E = E::S(format!("ab"));
    let mut r: i32 = 0;
    if e == E::S(format!("ab")) {
        r = r + 1;
    }
    if e == E::S(format!("zz")) {
        r = r + 10;
    }
    if e != E::S(format!("ab")) {
        r = r + 100;
    }
    if e == E::A {
        r = r + 1000;
    }
    let w: W = W { e: E::B(n, 2) };
    if w.e == E::B(n, 2) {
        r = r + 10000;
    }
    if E::B(n, 2) == w.e {
        r = r + 100000;
    }
    if w.e != E::B(n, 3) {
        r = r + 1000000;
    }
    r
}
