#[derive(PartialEq)]
enum E {
    A,
    O(Option<String>),
    T(i32, Option<String>),
    U(Option<String>, i32),
}

#[derive(PartialEq)]
struct Bag {
    e: E,
    v: Vec<E>,
    o: Option<E>,
}

fn eq(a: E, b: E) -> bool {
    a == b
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

fn mkb(n: i32, tag: i32) -> Bag {
    let mut b: Bag = Bag { e: E::A, v: Vec::new(), o: None };
    if tag == 0 {
        b.e = E::O(Some(format!("q{}", n)));
        b.o = Some(E::T(n, None));
        b.v.push(E::U(Some(format!("x")), n));
    } else {
        b.e = E::O(None);
        b.o = Some(E::T(n, Some(format!("z"))));
        b.v.push(E::U(None, n));
    }
    b.v.push(E::A);
    b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if eq(E::O(Some(format!("q{}", n))), E::O(Some(format!("q{}", n)))) {
        r = r + 1;
    }
    if eq(E::O(Some(format!("q{}", n))), E::O(Some(format!("z")))) {
        r = r + 10;
    }
    if eq(E::O(None), E::O(None)) {
        r = r + 100;
    }
    if eq(E::O(Some(format!("q"))), E::O(None)) {
        r = r + 1000;
    }
    if eq(E::T(n, Some(format!("a"))), E::T(n, Some(format!("a")))) {
        r = r + 10000;
    }
    if eq(E::T(n, Some(format!("a"))), E::T(n + 1, Some(format!("a")))) {
        r = r + 100000;
    }
    if eq(E::T(n, Some(format!("a"))), E::T(n, Some(format!("b")))) {
        r = r + 1000000;
    }
    if eq(E::U(Some(format!("a")), n), E::U(Some(format!("a")), n)) {
        r = r + 10000000;
    }
    if eq(E::U(Some(format!("a")), n), E::U(Some(format!("a")), n + 1)) {
        r = r + 100000000;
    }
    if eq(E::U(None, n), E::U(None, n)) {
        r = r + 1000000000;
    }
    let b1: Bag = mkb(n, 0);
    let b2: Bag = mkb(n, 0);
    if same(b1, b2) {
        r = r + 1;
    }
    let b3: Bag = mkb(n, 0);
    let b4: Bag = mkb(n, 1);
    if same(b3, b4) {
        r = r + 10;
    }
    r
}
