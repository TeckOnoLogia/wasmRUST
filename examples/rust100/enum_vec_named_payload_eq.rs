#[derive(PartialEq)]
struct Pt {
    x: i32,
    s: String,
    v: Vec<i32>,
}

#[derive(PartialEq)]
enum E {
    A,
    V(Vec<Pt>),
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

fn mkv(n: i32, x2: i32, s2: i32, extra: i32, cnt: i32) -> Vec<Pt> {
    let mut w: Vec<Pt> = Vec::new();
    let mut iv: Vec<i32> = Vec::new();
    iv.push(extra);
    w.push(Pt { x: n, s: format!("q{}", n), v: iv });
    if cnt > 1 {
        w.push(Pt { x: x2, s: format!("z{}", s2), v: Vec::new() });
    }
    w
}

fn mkbag(n: i32, tag: i32) -> Bag {
    let mut b: Bag = Bag { e: E::A, v: Vec::new(), o: None };
    if tag == 0 {
        b.e = E::V(mkv(n, 2, 1, 7, 2));
        b.o = Some(E::V(mkv(n, 2, 1, 7, 1)));
        b.v.push(E::V(mkv(n, 2, 1, 7, 2)));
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
        l.push(E::V(mkv(n, 2, 1, 7, 2)));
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
    if eq(E::V(mkv(n, 2, 1, 7, 2)), E::V(mkv(n, 2, 1, 7, 2))) {
        r = r + 1;
    }
    if eq(E::V(mkv(n, 2, 1, 7, 2)), E::V(mkv(n, 2, 1, 8, 2))) {
        r = r + 10;
    }
    if eq(E::V(mkv(n, 2, 1, 7, 2)), E::V(mkv(n, 2, 2, 7, 2))) {
        r = r + 100;
    }
    if eq(E::V(mkv(n, 2, 1, 7, 2)), E::V(mkv(n, 3, 1, 7, 2))) {
        r = r + 1000;
    }
    if eq(E::V(mkv(n, 2, 1, 7, 2)), E::V(mkv(n, 2, 1, 7, 1))) {
        r = r + 10000;
    }
    if eq(E::V(mkv(n, 2, 1, 7, 2)), E::A) {
        r = r + 100000;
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
        r = r + 100;
    }
    let o3: OBag = mkobag(n, 0);
    let o4: OBag = mkobag(n, 1);
    if same(o3, o4) {
        r = r + 1000;
    }
    r
}
