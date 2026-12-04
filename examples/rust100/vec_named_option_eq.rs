#[derive(PartialEq)]
struct P {
    x: i32,
    y: i32,
    s: String,
}

#[derive(PartialEq)]
enum K {
    A,
    B,
}

#[derive(PartialEq)]
struct Bag {
    v: Vec<P>,
    k: Option<K>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

fn mk(n: i32, y2: i32, kk: K, tag: i32) -> Bag {
    let mut b: Bag = Bag { v: Vec::new(), k: Some(kk) };
    b.v.push(P { x: n, y: 1, s: format!("a{}", tag) });
    b.v.push(P { x: 2, y: y2, s: format!("b{}", tag) });
    b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a1: Bag = mk(n, 3, K::A, 0);
    let b1: Bag = mk(n, 3, K::A, 0);
    let x1: Bag = mk(n, 3, K::A, 0);
    let c1: Bag = mk(n, 3, K::A, 1);
    let d1: Bag = mk(n, 3, K::B, 2);
    let d2: Bag = mk(n, 3, K::B, 2);
    let e1: Bag = mk(n, 3, K::B, 2);
    let f1: Bag = mk(n, 3, K::A, 2);
    let mut r: i32 = 0;
    if same(a1, b1) {
        r = r + 1;
    }
    if same(x1, c1) {
        r = r + 10;
    }
    if same(d1, d2) {
        r = r + 100;
    }
    if same(e1, f1) {
        r = r + 1000;
    }
    r
}
