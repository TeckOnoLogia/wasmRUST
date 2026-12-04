#[derive(PartialEq)]
enum E {
    A,
    S(String),
    B(i32),
    T(i32, String),
}

#[derive(PartialEq)]
struct Bag {
    e: E,
    v: Vec<E>,
    o: Option<E>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

fn samee(a: E, b: E) -> bool {
    a == b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if samee(E::S(format!("q{}", n)), E::S(format!("q{}", n))) {
        r = r + 1;
    }
    if samee(E::S(format!("q{}", n)), E::S(format!("z"))) {
        r = r + 10;
    }
    if samee(E::T(n, format!("a")), E::T(n, format!("a"))) {
        r = r + 100;
    }
    if samee(E::T(n, format!("a")), E::T(n, format!("b"))) {
        r = r + 1000;
    }
    if samee(E::B(n), E::B(n + 1)) {
        r = r + 10000;
    }
    let mut g1: Bag = Bag { e: E::S(format!("x")), v: Vec::new(), o: Some(E::S(format!("y"))) };
    g1.v.push(E::A);
    g1.v.push(E::S(format!("v{}", n)));
    let mut g2: Bag = Bag { e: E::S(format!("x")), v: Vec::new(), o: Some(E::S(format!("y"))) };
    g2.v.push(E::A);
    g2.v.push(E::S(format!("v{}", n)));
    if same(g1, g2) {
        r = r + 100000;
    }
    let mut g3: Bag = Bag { e: E::S(format!("x")), v: Vec::new(), o: Some(E::S(format!("y"))) };
    g3.v.push(E::A);
    g3.v.push(E::S(format!("w")));
    let mut g4: Bag = Bag { e: E::S(format!("x")), v: Vec::new(), o: Some(E::S(format!("y"))) };
    g4.v.push(E::A);
    g4.v.push(E::S(format!("v{}", n)));
    if same(g3, g4) {
        r = r + 1000000;
    }
    r
}
