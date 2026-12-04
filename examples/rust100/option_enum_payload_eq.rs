#[derive(PartialEq)]
enum E {
    A,
    B(i32),
    C(i32, i32),
}

#[derive(PartialEq)]
struct Bag {
    o: Option<E>,
    p: Option<E>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let a1: Bag = Bag { o: Some(E::B(n)), p: None };
    let b1: Bag = Bag { o: Some(E::B(n)), p: None };
    if same(a1, b1) {
        r = r + 1;
    }
    let a2: Bag = Bag { o: Some(E::B(n)), p: None };
    let b2: Bag = Bag { o: Some(E::B(n + 1)), p: None };
    if same(a2, b2) {
        r = r + 10;
    }
    let a3: Bag = Bag { o: Some(E::B(n)), p: None };
    let b3: Bag = Bag { o: Some(E::C(n, n)), p: None };
    if same(a3, b3) {
        r = r + 100;
    }
    let a4: Bag = Bag { o: Some(E::C(n, 2)), p: None };
    let b4: Bag = Bag { o: Some(E::C(n, 3)), p: None };
    if same(a4, b4) {
        r = r + 1000;
    }
    let a5: Bag = Bag { o: None, p: Some(E::A) };
    let b5: Bag = Bag { o: None, p: Some(E::A) };
    if same(a5, b5) {
        r = r + 10000;
    }
    let a6: Bag = Bag { o: None, p: None };
    let b6: Bag = Bag { o: Some(E::A), p: None };
    if same(a6, b6) {
        r = r + 100000;
    }
    r
}
