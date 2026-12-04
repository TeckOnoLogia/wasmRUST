#[derive(PartialEq)]
enum E {
    A,
    O(Option<i32>),
    B(i32),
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
    if samee(E::O(Some(n)), E::O(Some(n))) {
        r = r + 1;
    }
    if samee(E::O(Some(n)), E::O(Some(n + 1))) {
        r = r + 10;
    }
    if samee(E::O(None), E::O(None)) {
        r = r + 100;
    }
    if samee(E::O(Some(n)), E::O(None)) {
        r = r + 1000;
    }
    if samee(E::O(Some(n)), E::B(n)) {
        r = r + 10000;
    }
    let mut g1: Bag = Bag { e: E::O(Some(n)), v: Vec::new(), o: Some(E::B(1)) };
    g1.v.push(E::A);
    g1.v.push(E::O(Some(3)));
    let mut g2: Bag = Bag { e: E::O(Some(n)), v: Vec::new(), o: Some(E::B(1)) };
    g2.v.push(E::A);
    g2.v.push(E::O(Some(3)));
    if same(g1, g2) {
        r = r + 100000;
    }
    let mut g3: Bag = Bag { e: E::O(Some(n)), v: Vec::new(), o: Some(E::B(2)) };
    g3.v.push(E::A);
    g3.v.push(E::O(Some(3)));
    let mut g4: Bag = Bag { e: E::O(Some(n)), v: Vec::new(), o: Some(E::B(1)) };
    g4.v.push(E::A);
    g4.v.push(E::O(Some(3)));
    if same(g3, g4) {
        r = r + 1000000;
    }
    r
}
