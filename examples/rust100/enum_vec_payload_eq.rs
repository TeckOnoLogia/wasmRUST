#[derive(PartialEq)]
enum E {
    A,
    V(Vec<i32>),
    S(Vec<String>),
    T(i32, Vec<i32>),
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

fn vi(n: i32, extra: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    if extra > 0 {
        v.push(extra);
    }
    v
}

fn vs(n: i32, tag: i32) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    if tag == 0 {
        v.push(format!("q{}", n));
    } else {
        v.push(format!("z"));
    }
    v
}

fn mkbag(n: i32, tag: i32) -> Bag {
    let mut b: Bag = Bag { e: E::A, v: Vec::new(), o: None };
    if tag == 0 {
        b.e = E::V(vi(n, 2));
        b.o = Some(E::S(vs(n, 0)));
        b.v.push(E::T(n, vi(n, 2)));
    } else {
        b.e = E::V(vi(n, 3));
        b.o = Some(E::S(vs(n, 1)));
        b.v.push(E::T(n, vi(n, 3)));
    }
    b.v.push(E::A);
    b
}

fn mkobag(n: i32, tag: i32) -> OBag {
    let mut ob: OBag = OBag { p: Vec::new() };
    let mut l: Vec<E> = Vec::new();
    l.push(E::V(vi(n, tag)));
    l.push(E::A);
    ob.p.push(Outer { x: n, list: l });
    ob
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if eq(E::V(vi(n, 2)), E::V(vi(n, 2))) {
        r = r + 1;
    }
    if eq(E::V(vi(n, 2)), E::V(vi(n, 3))) {
        r = r + 10;
    }
    if eq(E::V(vi(n, 2)), E::V(vi(n, 0))) {
        r = r + 100;
    }
    if eq(E::S(vs(n, 0)), E::S(vs(n, 0))) {
        r = r + 1000;
    }
    if eq(E::S(vs(n, 0)), E::S(vs(n, 1))) {
        r = r + 10000;
    }
    if eq(E::T(n, vi(n, 2)), E::T(n, vi(n, 2))) {
        r = r + 100000;
    }
    if eq(E::T(n, vi(n, 2)), E::T(n + 1, vi(n, 2))) {
        r = r + 1000000;
    }
    if eq(E::T(n, vi(n, 2)), E::T(n, vi(n, 0))) {
        r = r + 10000000;
    }
    let b1: Bag = mkbag(n, 0);
    let b2: Bag = mkbag(n, 0);
    if same(b1, b2) {
        r = r + 100000000;
    }
    let b3: Bag = mkbag(n, 0);
    let b4: Bag = mkbag(n, 1);
    if same(b3, b4) {
        r = r + 1000000000;
    }
    let o1: OBag = mkobag(n, 2);
    let o2: OBag = mkobag(n, 2);
    if same(o1, o2) {
        r = r + 1000000000;
    }
    let o3: OBag = mkobag(n, 2);
    let o4: OBag = mkobag(n, 3);
    if same(o3, o4) {
        r = r + 1;
    }
    r
}
