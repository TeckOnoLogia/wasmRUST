#[derive(PartialEq)]
struct P {
    x: i32,
    s: String,
}

#[derive(PartialEq)]
enum E {
    A,
    O(Option<P>),
    T(i32, Option<P>),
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

fn eq(a: E, b: E) -> bool {
    a == b
}

fn mkp(x: i32, sv: i32) -> P {
    P { x: x, s: format!("{}", sv) }
}

fn mko(x: i32, sv: i32, tag: i32) -> Option<P> {
    if tag == 0 {
        None
    } else {
        let p: P = mkp(x, sv);
        Some(p)
    }
}

fn mke(x: i32, sv: i32, tag: i32, kind: i32) -> E {
    let mut e: E = E::A;
    if kind == 1 {
        let o: Option<P> = mko(x, sv, tag);
        e = E::O(o);
    } else if kind == 2 {
        let o2: Option<P> = mko(x, sv, tag);
        e = E::T(x, o2);
    }
    e
}

fn mkb(x: i32, sv: i32, tag: i32, kind: i32) -> Bag {
    let mut b: Bag = Bag { e: E::A, v: Vec::new(), o: None };
    let e0: E = mke(x, sv, tag, kind);
    b.e = e0;
    let v0: E = mke(x, sv, tag, kind);
    b.v.push(v0);
    b.v.push(E::A);
    if tag == 0 {
        b.o = None;
    } else {
        let t0: E = mke(x, sv, tag, kind);
        b.o = Some(t0);
    }
    b
}

fn peek(e: E) -> i32 {
    let mut r: i32 = 0;
    match e {
        E::A => {
            r = -1;
        }
        E::O(o) => {
            if let Some(p) = o {
                r = p.x + p.s.len() as i32;
            }
        }
        E::T(k, o) => {
            r = k * 100;
            if let Some(p) = o {
                r = r + p.x;
            }
        }
    }
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if eq(E::O(Some(mkp(n, 1))), E::O(Some(mkp(n, 1)))) {
        r = r + 1;
    }
    if eq(E::O(Some(mkp(n, 1))), E::O(Some(mkp(n, 2)))) {
        r = r + 10;
    }
    if eq(E::O(Some(mkp(n, 1))), E::O(Some(mkp(n + 1, 1)))) {
        r = r + 100;
    }
    if eq(E::O(None), E::O(None)) {
        r = r + 1000;
    }
    if eq(E::O(Some(mkp(n, 1))), E::O(None)) {
        r = r + 10000;
    }
    let t1: E = mke(n, 1, 1, 2);
    let t2: E = mke(n, 1, 1, 2);
    if eq(t1, t2) {
        r = r + 100000;
    }
    let t3: E = mke(n, 1, 1, 2);
    let t4: E = mke(n + 1, 1, 1, 2);
    if eq(t3, t4) {
        r = r + 1000000;
    }
    let g1: Bag = mkb(n, 1, 1, 1);
    let g2: Bag = mkb(n, 1, 1, 1);
    if same(g1, g2) {
        r = r + 10000000;
    }
    let g3: Bag = mkb(n, 1, 1, 1);
    let g4: Bag = mkb(n, 2, 1, 1);
    if same(g3, g4) {
        r = r + 100000000;
    }
    let p0: E = mke(n, 1, 1, 3);
    r = r + peek(E::A) + peek(p0) * 1000;
    r
}
