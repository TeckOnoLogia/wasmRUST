#[derive(PartialEq)]
struct T {
    x: i32,
    s: String,
}

#[derive(PartialEq)]
struct S {
    t: T,
    k: i32,
}

#[derive(PartialEq)]
enum E {
    A,
    O(Option<S>),
    V(S),
}

#[derive(PartialEq)]
struct Bag {
    e: E,
    list: Vec<S>,
    opt: Option<E>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

fn eqe(a: E, b: E) -> bool {
    a == b
}

fn mkt(x: i32, extra: i32) -> T {
    T { x: x + extra, s: format!("a{}", extra) }
}

fn mks(x: i32, extra: i32) -> S {
    let t: T = mkt(x, extra);
    S { t: t, k: 2 }
}

fn mko(x: i32, extra: i32, tag: i32) -> Option<S> {
    if tag == 0 {
        None
    } else {
        let s: S = mks(x, extra);
        Some(s)
    }
}

fn mkb(x: i32, extra: i32, tag: i32, kind: i32) -> Bag {
    let mut b: Bag = Bag { e: E::A, list: Vec::new(), opt: None };
    if kind == 1 {
        let o: Option<S> = mko(x, extra, tag);
        b.e = E::O(o);
    } else if kind == 2 {
        let s: S = mks(x, extra);
        b.e = E::V(s);
    }
    let s1: S = mks(x, extra);
    b.list.push(s1);
    let s2: S = mks(x, 1);
    b.list.push(s2);
    if tag == 0 {
        b.opt = None;
    } else {
        b.opt = Some(E::A);
    }
    b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let a1: S = mks(n, 1);
    let b1: S = mks(n, 1);
    if a1 == b1 {
        r = r + 1;
    }
    let a2: S = mks(n, 1);
    let b2: S = mks(n, 2);
    if a2 == b2 {
        r = r + 10;
    }
    let a3: S = mks(n, 1);
    let b3: S = mks(n + 1, 1);
    if a3 == b3 {
        r = r + 100;
    }
    let o1: Option<S> = mko(n, 1, 1);
    let o2: Option<S> = mko(n, 1, 1);
    let e1: E = E::O(o1);
    let e2: E = E::O(o2);
    if eqe(e1, e2) {
        r = r + 1000;
    }
    let o3: Option<S> = mko(n, 2, 1);
    let e3: E = E::O(o3);
    let e4: E = E::O(mko(n, 1, 1));
    if eqe(e4, e3) {
        r = r + 10000;
    }
    let s5: S = mks(n, 1);
    let s6: S = mks(n, 1);
    let v1: E = E::V(s5);
    let v2: E = E::V(s6);
    if eqe(v1, v2) {
        r = r + 100000;
    }
    let g1: Bag = mkb(n, 1, 1, 1);
    let g2: Bag = mkb(n, 1, 1, 1);
    if same(g1, g2) {
        r = r + 1000000;
    }
    let g3: Bag = mkb(n, 1, 1, 1);
    let g4: Bag = mkb(n, 2, 1, 1);
    if same(g3, g4) {
        r = r + 10000000;
    }
    let s7: S = mks(n, 1);
    let t7: T = s7.t;
    r = r + t7.x + t7.s.len() as i32;
    r
}
