#[derive(PartialEq)]
struct P {
    x: i32,
    s: String,
}

#[derive(PartialEq)]
struct Q {
    o: Option<P>,
    k: i32,
}

#[derive(PartialEq)]
struct Bag {
    v: Vec<Q>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

fn opt(n: i32, tag: i32) -> Option<P> {
    if tag == 0 {
        Some(P { x: n, s: format!("a{}", n) })
    } else if tag == 1 {
        Some(P { x: n + 1, s: format!("a{}", n) })
    } else {
        None
    }
}

fn mkq(n: i32, tag: i32) -> Q {
    let mut q: Q = Q { o: None, k: n };
    if tag == 0 {
        q.o = Some(P { x: n, s: format!("a{}", n) });
    } else if tag == 1 {
        q.o = Some(P { x: n, s: format!("b") });
    }
    q
}

fn mkb(n: i32, tag: i32) -> Bag {
    let mut b: Bag = Bag { v: Vec::new() };
    let q0: Q = mkq(n, 0);
    b.v.push(q0);
    let q1: Q = mkq(n, 2);
    let q2: Q = mkq(n, 1);
    if tag == 0 {
        b.v.push(q1);
    } else {
        b.v.push(q2);
    }
    b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let a1: Option<P> = opt(n, 0);
    let b1: Option<P> = opt(n, 0);
    if a1 == b1 {
        r = r + 1;
    }
    let a2: Option<P> = opt(n, 0);
    let b2: Option<P> = opt(n, 1);
    if a2 == b2 {
        r = r + 10;
    }
    let a3: Option<P> = opt(n, 2);
    let b3: Option<P> = opt(n, 2);
    if a3 == b3 {
        r = r + 100;
    }
    let a4: Option<P> = opt(n, 0);
    let b4: Option<P> = opt(n, 2);
    if a4 == b4 {
        r = r + 1000;
    }
    let a5: Option<P> = opt(n, 0);
    let b5: Option<P> = opt(n, 0);
    if a5 != b5 {
        r = r + 10000;
    }
    let q1: Q = mkq(n, 0);
    let q2: Q = mkq(n, 0);
    if q1 == q2 {
        r = r + 100000;
    }
    let q3: Q = mkq(n, 0);
    let q4: Q = mkq(n, 2);
    if q3 == q4 {
        r = r + 1000000;
    }
    let q5: Q = mkq(n, 0);
    let q6: Q = mkq(n, 1);
    if q5 == q6 {
        r = r + 10000000;
    }
    let g1: Bag = mkb(n, 0);
    let g2: Bag = mkb(n, 0);
    if same(g1, g2) {
        r = r + 100000000;
    }
    let h1: Bag = mkb(n, 0);
    let h2: Bag = mkb(n, 1);
    if same(h1, h2) {
        r = r + 1000000000;
    }
    r
}
