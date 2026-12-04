#[derive(PartialEq)]
struct P {
    x: i32,
    v: Vec<i32>,
    o: Option<String>,
}

#[derive(PartialEq)]
enum E {
    A,
    O(Option<P>),
    T(P),
}

#[derive(PartialEq)]
struct Bag {
    e: E,
    list: Vec<E>,
    opt: Option<E>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

fn eq(a: E, b: E) -> bool {
    a == b
}

fn mkp(x: i32, a: i32, sv: i32) -> P {
    let mut v: Vec<i32> = Vec::new();
    v.push(a);
    P { x: x, v: v, o: Some(format!("q{}", sv)) }
}

fn mkop(x: i32, a: i32, sv: i32, tag: i32) -> Option<P> {
    if tag == 0 {
        None
    } else {
        let p: P = mkp(x, a, sv);
        Some(p)
    }
}

fn mke(x: i32, a: i32, sv: i32, tag: i32, kind: i32) -> E {
    let mut e: E = E::A;
    if kind == 1 {
        let o: Option<P> = mkop(x, a, sv, tag);
        e = E::O(o);
    } else if kind == 2 {
        let p: P = mkp(x, a, sv);
        e = E::T(p);
    }
    e
}

fn mkb(x: i32, a: i32, sv: i32, tag: i32, kind: i32) -> Bag {
    let mut b: Bag = Bag { e: E::A, list: Vec::new(), opt: None };
    let e0: E = mke(x, a, sv, tag, kind);
    b.e = e0;
    let e1: E = mke(x, a, sv, tag, kind);
    b.list.push(e1);
    b.list.push(E::A);
    if tag == 0 {
        b.opt = None;
    } else {
        let e2: E = mke(x, a, sv, tag, kind);
        b.opt = Some(e2);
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
                r = p.x + p.v.len() as i32 * 10;
            }
        }
        E::T(p) => {
            r = p.x * 100 + p.v.len() as i32 * 1000;
            if let Some(s) = p.o {
                r = r + s.len() as i32;
            }
        }
    }
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let a1: E = mke(n, 7, 1, 1, 1);
    let b1: E = mke(n, 7, 1, 1, 1);
    if eq(a1, b1) {
        r = r + 1;
    }
    let a2: E = mke(n, 7, 1, 1, 1);
    let b2: E = mke(n, 8, 1, 1, 1);
    if eq(a2, b2) {
        r = r + 10;
    }
    let a3: E = mke(n, 7, 1, 1, 1);
    let b3: E = mke(n, 7, 2, 1, 1);
    if eq(a3, b3) {
        r = r + 100;
    }
    let a4: E = mke(n, 7, 1, 1, 1);
    let b4: E = mke(n, 7, 1, 0, 1);
    if eq(a4, b4) {
        r = r + 1000;
    }
    let a5: E = mke(n, 7, 1, 0, 1);
    let b5: E = mke(n, 7, 1, 0, 1);
    if eq(a5, b5) {
        r = r + 10000;
    }
    let a6: E = mke(n, 3, 1, 1, 2);
    let b6: E = mke(n, 3, 1, 1, 2);
    if eq(a6, b6) {
        r = r + 100000;
    }
    let a7: E = mke(n, 3, 1, 1, 2);
    let b7: E = mke(n, 4, 1, 1, 2);
    if eq(a7, b7) {
        r = r + 1000000;
    }
    let g1: Bag = mkb(n, 7, 1, 1, 1);
    let g2: Bag = mkb(n, 7, 1, 1, 1);
    if same(g1, g2) {
        r = r + 10000000;
    }
    let g3: Bag = mkb(n, 7, 1, 1, 1);
    let g4: Bag = mkb(n, 8, 1, 1, 1);
    if same(g3, g4) {
        r = r + 100000000;
    }
    let pk1: E = mke(n, 7, 1, 1, 1);
    let pk2: E = mke(n, 3, 1, 1, 2);
    r = r + peek(pk1) * 2000 + peek(pk2) * 5000;
    r
}
