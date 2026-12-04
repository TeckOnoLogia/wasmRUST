struct P {
    x: i32,
    s: String,
}

struct Q {
    o: Option<P>,
    k: i32,
}

fn getx(p: P) -> i32 {
    p.x + p.s.len() as i32
}

fn peek(q: Q) -> i32 {
    match q.o {
        Some(p) => p.x * 2,
        None => -1,
    }
}

fn first(q: Q) -> i32 {
    if let Some(p) = q.o {
        p.x + p.s.len() as i32
    } else {
        2
    }
}

fn optof(q: Q) -> Option<P> {
    q.o
}

fn mkq(n: i32, tag: i32) -> Q {
    let mut q: Q = Q { o: None, k: n };
    if tag == 0 {
        q.o = Some(P { x: n + 3, s: format!("ab") });
    }
    q
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let qa: Q = mkq(n, 1);
    r = r + first(qa) * 10;
    let qb: Q = mkq(n, 0);
    r = r + first(qb) * 100;
    let qc: Q = mkq(n, 0);
    r = r + peek(qc) * 1000;
    let qd: Q = mkq(n, 1);
    r = r + peek(qd) * 10000;
    let qe: Q = mkq(n, 1);
    let o2: Option<P> = optof(qe);
    if o2.is_none() {
        r = r + 30;
    }
    let qf: Q = mkq(n, 1);
    let o3: Option<P> = optof(qf);
    if o3.is_some() {
        r = r + 700;
    }
    let mut q: Q = Q { o: None, k: n };
    match q.o {
        Some(p) => {
            r = r + p.x * 100000;
        }
        None => {
            r = r + 5;
        }
    }
    q.o = Some(P { x: n, s: format!("z") });
    match q.o {
        Some(p) => {
            r = r + p.x * 1000000;
        }
        None => {
            r = r + 9;
        }
    }
    q.o = None;
    q.k = q.k + 1;
    r = r + q.k;
    r
}
