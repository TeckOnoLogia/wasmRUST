#[derive(PartialEq)]
enum K {
    A,
    B(i32),
    S(String),
}

#[derive(PartialEq)]
struct Inner {
    z: i32,
}

#[derive(PartialEq)]
struct P {
    x: i32,
    o: Option<K>,
    v: Vec<Inner>,
}

#[derive(PartialEq)]
struct Bag {
    v: Vec<P>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

fn mk(n: i32, oi: i32, z: i32, extra: i32) -> Bag {
    let mut b: Bag = Bag { v: Vec::new() };
    let mut iv: Vec<Inner> = Vec::new();
    iv.push(Inner { z: z });
    if extra > 0 {
        iv.push(Inner { z: extra });
    }
    let o: Option<K> = if oi == 0 {
        None
    } else {
        Some(K::B(oi))
    };
    b.v.push(P { x: n, o: o, v: iv });
    b
}

fn mks(n: i32, sv: i32) -> Bag {
    let mut b: Bag = Bag { v: Vec::new() };
    b.v.push(P { x: n, o: Some(K::S(format!("s{}", sv))), v: Vec::new() });
    b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let a1: Bag = mk(n, 5, 7, 0);
    let b1: Bag = mk(n, 5, 7, 0);
    if same(a1, b1) {
        r = r + 1;
    }
    let a2: Bag = mk(n, 5, 7, 0);
    let b2: Bag = mk(n, 6, 7, 0);
    if same(a2, b2) {
        r = r + 10;
    }
    let a3: Bag = mk(n, 0, 7, 0);
    let b3: Bag = mk(n, 5, 7, 0);
    if same(a3, b3) {
        r = r + 100;
    }
    let a4: Bag = mk(n, 5, 7, 0);
    let b4: Bag = mk(n, 5, 8, 0);
    if same(a4, b4) {
        r = r + 1000;
    }
    let a5: Bag = mk(n, 5, 7, 0);
    let b5: Bag = mk(n, 5, 7, 9);
    if same(a5, b5) {
        r = r + 10000;
    }
    let a6: Bag = mks(n, 1);
    let b6: Bag = mks(n, 1);
    if same(a6, b6) {
        r = r + 100000;
    }
    let a7: Bag = mks(n, 1);
    let b7: Bag = mks(n, 2);
    if same(a7, b7) {
        r = r + 1000000;
    }
    r
}
