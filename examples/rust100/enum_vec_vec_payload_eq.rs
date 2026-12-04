#[derive(PartialEq)]
enum E {
    A,
    S(Vec<Vec<i32>>),
    T(Vec<Vec<String>>),
}

#[derive(PartialEq)]
struct Bag {
    e: E,
    v: Vec<E>,
    o: Option<E>,
}

#[derive(PartialEq)]
struct Outer {
    x: i32,
    list: Vec<E>,
}

#[derive(PartialEq)]
struct OBag {
    p: Vec<Outer>,
}

fn eq(a: E, b: E) -> bool {
    a == b
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

fn mki(n: i32, av: i32, cnt: i32) -> Vec<Vec<i32>> {
    let mut outer: Vec<Vec<i32>> = Vec::new();
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    a.push(av);
    outer.push(a);
    if cnt > 1 {
        let mut b: Vec<i32> = Vec::new();
        b.push(9);
        outer.push(b);
    }
    outer
}

fn mks(n: i32, sv: i32) -> Vec<Vec<String>> {
    let mut outer: Vec<Vec<String>> = Vec::new();
    let mut a: Vec<String> = Vec::new();
    a.push(format!("q{}", n));
    a.push(format!("z{}", sv));
    outer.push(a);
    outer
}

fn mkbag(n: i32, tag: i32) -> Bag {
    let mut b: Bag = Bag { e: E::A, v: Vec::new(), o: None };
    if tag == 0 {
        b.e = E::S(mki(n, 2, 2));
        b.o = Some(E::T(mks(n, 1)));
        b.v.push(E::S(mki(n, 2, 2)));
    } else {
        b.e = E::A;
        b.o = None;
        b.v.push(E::A);
    }
    b.v.push(E::A);
    b
}

fn mkobag(n: i32, tag: i32) -> OBag {
    let mut ob: OBag = OBag { p: Vec::new() };
    let mut l: Vec<E> = Vec::new();
    if tag == 0 {
        l.push(E::S(mki(n, 2, 2)));
    } else {
        l.push(E::A);
    }
    l.push(E::A);
    ob.p.push(Outer { x: n, list: l });
    ob
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if eq(E::S(mki(n, 2, 2)), E::S(mki(n, 2, 2))) {
        r = r + 1;
    }
    if eq(E::S(mki(n, 2, 2)), E::S(mki(n, 3, 2))) {
        r = r + 1000;
    }
    if eq(E::S(mki(n, 2, 2)), E::S(mki(n, 2, 1))) {
        r = r + 10000;
    }
    if eq(E::S(mki(n, 2, 2)), E::A) {
        r = r + 100;
    }
    if eq(E::T(mks(n, 1)), E::T(mks(n, 1))) {
        r = r + 100000;
    }
    if eq(E::T(mks(n, 1)), E::T(mks(n, 2))) {
        r = r + 1000000;
    }
    if eq(E::T(mks(n, 1)), E::S(mki(n, 2, 2))) {
        r = r + 10000000;
    }
    let b1: Bag = mkbag(n, 0);
    let b2: Bag = mkbag(n, 0);
    if same(b1, b2) {
        r = r + 10;
    }
    let c1: Bag = mkbag(n, 0);
    let c2: Bag = mkbag(n, 1);
    if same(c1, c2) {
        r = r + 100;
    }
    let o1: OBag = mkobag(n, 0);
    let o2: OBag = mkobag(n, 0);
    if same(o1, o2) {
        r = r + 100000000;
    }
    let o3: OBag = mkobag(n, 0);
    let o4: OBag = mkobag(n, 1);
    if same(o3, o4) {
        r = r + 1000000000;
    }
    r
}
