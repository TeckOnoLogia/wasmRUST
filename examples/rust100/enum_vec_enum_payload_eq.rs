#[derive(PartialEq)]
enum K {
    A,
    B(i32),
}

#[derive(PartialEq)]
enum E {
    X,
    S(Vec<Option<i32>>),
    T(Vec<Option<String>>),
    V(Vec<K>),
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

fn sv(n: i32, tag: i32) -> Vec<Option<i32>> {
    let mut v: Vec<Option<i32>> = Vec::new();
    v.push(Some(n));
    if tag == 0 {
        v.push(Some(2));
    } else if tag == 1 {
        v.push(Some(3));
    } else {
        v.push(None);
    }
    v
}

fn tv(n: i32, tag: i32) -> Vec<Option<String>> {
    let mut v: Vec<Option<String>> = Vec::new();
    v.push(Some(format!("q{}", n)));
    if tag == 0 {
        v.push(Some(format!("z")));
    } else {
        v.push(Some(format!("w")));
    }
    v
}

fn kv(n: i32, tag: i32) -> Vec<K> {
    let mut v: Vec<K> = Vec::new();
    v.push(K::B(n));
    if tag == 0 {
        v.push(K::A);
    } else if tag == 1 {
        v.push(K::B(n + 1));
    } else {
        v.push(K::B(2));
    }
    v
}

fn mkbag(n: i32, tag: i32) -> Bag {
    let mut b: Bag = Bag { e: E::X, v: Vec::new(), o: None };
    if tag == 0 {
        b.e = E::S(sv(n, 0));
        b.o = Some(E::V(kv(n, 0)));
        b.v.push(E::T(tv(n, 0)));
    } else {
        b.e = E::X;
        b.o = None;
        b.v.push(E::X);
    }
    b.v.push(E::X);
    b
}

fn mkobag(n: i32, tag: i32) -> OBag {
    let mut ob: OBag = OBag { p: Vec::new() };
    let mut l: Vec<E> = Vec::new();
    if tag == 0 {
        l.push(E::V(kv(n, 0)));
    } else {
        l.push(E::X);
    }
    l.push(E::X);
    ob.p.push(Outer { x: n, list: l });
    ob
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if eq(E::S(sv(n, 0)), E::S(sv(n, 0))) {
        r = r + 1;
    }
    if eq(E::S(sv(n, 0)), E::S(sv(n, 1))) {
        r = r + 100000;
    }
    if eq(E::S(sv(n, 0)), E::S(sv(n, 2))) {
        r = r + 1000000;
    }
    if eq(E::T(tv(n, 0)), E::T(tv(n, 0))) {
        r = r + 10;
    }
    if eq(E::T(tv(n, 0)), E::T(tv(n, 1))) {
        r = r + 10000000;
    }
    if eq(E::V(kv(n, 0)), E::V(kv(n, 0))) {
        r = r + 100;
    }
    if eq(E::V(kv(n, 0)), E::V(kv(n, 1))) {
        r = r + 100000000;
    }
    if eq(E::V(kv(n, 0)), E::V(kv(n, 2))) {
        r = r + 1000000000;
    }
    let b1: Bag = mkbag(n, 0);
    let b2: Bag = mkbag(n, 0);
    if same(b1, b2) {
        r = r + 1000;
    }
    let c1: Bag = mkbag(n, 0);
    let c2: Bag = mkbag(n, 1);
    if same(c1, c2) {
        r = r + 10000000;
    }
    let o1: OBag = mkobag(n, 0);
    let o2: OBag = mkobag(n, 0);
    if same(o1, o2) {
        r = r + 10000;
    }
    let o3: OBag = mkobag(n, 0);
    let o4: OBag = mkobag(n, 1);
    if same(o3, o4) {
        r = r + 100000000;
    }
    r
}
