#[derive(PartialEq)]
enum E {
    X,
    O(Option<Vec<i32>>),
    S(Option<Vec<String>>),
    T(i32, Option<Vec<i32>>),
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
        v.push(format!("ab{}", n));
    } else {
        v.push(format!("zz"));
    }
    v
}

fn mkbag(n: i32, tag: i32) -> Bag {
    let mut b: Bag = Bag { e: E::X, v: Vec::new(), o: None };
    if tag == 0 {
        b.e = E::O(Some(vi(n, 2)));
        b.o = Some(E::S(Some(vs(n, 0))));
        b.v.push(E::O(Some(vi(n, 2))));
    } else {
        b.e = E::O(None);
        b.o = Some(E::S(None));
        b.v.push(E::O(None));
    }
    b.v.push(E::X);
    b
}

fn mkobag(n: i32, tag: i32) -> OBag {
    let mut ob: OBag = OBag { p: Vec::new() };
    let mut l: Vec<E> = Vec::new();
    if tag == 0 {
        l.push(E::O(Some(vi(n, 2))));
    } else {
        l.push(E::O(None));
    }
    l.push(E::X);
    ob.p.push(Outer { x: n, list: l });
    ob
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if eq(E::O(Some(vi(n, 2))), E::O(Some(vi(n, 2)))) {
        r = r + 1;
    }
    if eq(E::O(Some(vi(n, 2))), E::O(Some(vi(n, 3)))) {
        r = r + 10;
    }
    if eq(E::O(Some(vi(n, 2))), E::O(Some(vi(n, 0)))) {
        r = r + 100;
    }
    if eq(E::O(None), E::O(None)) {
        r = r + 1000;
    }
    if eq(E::O(Some(vi(n, 0))), E::O(None)) {
        r = r + 10000;
    }
    if eq(E::T(n, Some(vi(n, 2))), E::T(n, Some(vi(n, 2)))) {
        r = r + 100000;
    }
    if eq(E::T(n, Some(vi(n, 2))), E::T(n + 1, Some(vi(n, 2)))) {
        r = r + 1000000;
    }
    if eq(E::S(Some(vs(n, 0))), E::S(Some(vs(n, 0)))) {
        r = r + 10000000;
    }
    if eq(E::S(Some(vs(n, 0))), E::S(Some(vs(n, 1)))) {
        r = r + 100000000;
    }
    let b1: Bag = mkbag(n, 0);
    let b2: Bag = mkbag(n, 0);
    if same(b1, b2) {
        r = r + 1;
    }
    let c1: Bag = mkbag(n, 0);
    let c2: Bag = mkbag(n, 1);
    if same(c1, c2) {
        r = r + 10;
    }
    let o1: OBag = mkobag(n, 0);
    let o2: OBag = mkobag(n, 0);
    if same(o1, o2) {
        r = r + 10;
    }
    let o3: OBag = mkobag(n, 0);
    let o4: OBag = mkobag(n, 1);
    if same(o3, o4) {
        r = r + 100;
    }
    r
}
