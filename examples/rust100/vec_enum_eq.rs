#[derive(PartialEq)]
enum E {
    A,
    B(i32),
    C(i32, i32),
}

#[derive(PartialEq)]
enum K {
    X,
    Y,
}

#[derive(PartialEq)]
struct Bag {
    v: Vec<E>,
    w: Vec<K>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

fn mk(n: i32, bval: i32, cval: i32, first_k: K) -> Bag {
    let mut b: Bag = Bag { v: Vec::new(), w: Vec::new() };
    b.v.push(E::A);
    b.v.push(E::B(bval));
    b.v.push(E::C(n, cval));
    b.w.push(first_k);
    if cval == 2 {
        b.w.push(K::Y);
    } else {
        b.w.push(K::X);
    }
    b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a1: Bag = mk(n, n, 2, K::X);
    let b1: Bag = mk(n, n, 2, K::X);
    let b2: Bag = mk(n, n, 2, K::X);
    let c1: Bag = mk(n, n + 1, 2, K::X);
    let c2: Bag = mk(n, n, 2, K::X);
    let d1: Bag = mk(n, n, 3, K::X);
    let d2: Bag = mk(n, n, 2, K::X);
    let e1: Bag = mk(n, n, 3, K::X);
    let mut r: i32 = 0;
    if same(a1, b1) {
        r = r + 1;
    }
    if same(b2, c1) {
        r = r + 10;
    }
    if same(c2, d1) {
        r = r + 100;
    }
    if same(d2, e1) {
        r = r + 1000;
    }
    r
}
