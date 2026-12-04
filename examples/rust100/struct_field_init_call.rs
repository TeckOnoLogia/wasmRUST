struct P {
    x: i32,
    s: String,
}

struct Q {
    o: Option<P>,
    k: i32,
}

struct T {
    x: i32,
    s: String,
}

enum K {
    X,
    Y(i32),
}

enum E {
    A,
    V(Q),
    W(Vec<i32>),
}

struct W {
    k: K,
    t: T,
    s: String,
    o: Option<i32>,
    v: Vec<i32>,
}

fn mkk(n: i32) -> K {
    let mut k: K = K::X;
    if n > 0 {
        k = K::Y(n);
    }
    k
}

fn mkt(n: i32) -> T {
    T { x: n, s: format!("a{}", n) }
}

fn mks(n: i32) -> String {
    format!("b{}", n)
}

fn mko(n: i32) -> Option<i32> {
    let mut o: Option<i32> = None;
    if n > 0 {
        o = Some(n);
    }
    o
}

fn mkv(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v
}

fn mkp(n: i32) -> P {
    P { x: n, s: format!("p{}", n) }
}

fn optof(n: i32, tag: i32) -> Option<P> {
    let mut o: Option<P> = None;
    if tag == 0 {
        let p: P = mkp(n);
        o = Some(p);
    }
    o
}

fn mkq(n: i32, tag: i32) -> Q {
    Q { o: optof(n, tag), k: n }
}

impl P {
    fn bump(&self, d: i32) -> P {
        P { x: self.x + d, s: self.s.clone() }
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let w: W = W { k: mkk(n), t: mkt(n), s: mks(n), o: mko(n), v: mkv(n) };
    match w.k {
        K::X => {}
        K::Y(y) => {
            r = r + y;
        }
    }
    let tt: T = w.t;
    r = r + tt.x + tt.s.len() as i32 * 10;
    r = r + w.s.len() as i32 * 100;
    if let Some(o) = w.o {
        r = r + o * 1000;
    }
    r = r + w.v.len() as i32 * 10000;
    let q1: Q = mkq(n, 0);
    match q1.o {
        Some(p) => {
            r = r + p.x + p.s.len() as i32 * 10;
        }
        None => {
            r = r + 7;
        }
    }
    let q2: Q = Q { o: optof(n, 1), k: n };
    if let Some(p2) = q2.o {
        r = r + p2.x * 100;
    } else {
        r = r + 300;
    }
    let e1: E = E::V(Q { o: optof(n, 0), k: n });
    match e1 {
        E::A => {}
        E::V(q) => {
            match q.o {
                Some(p3) => {
                    r = r + p3.x * 1000;
                }
                None => {}
            }
        }
        E::W(v) => {}
    }
    let e2: E = E::W(mkv(n));
    match e2 {
        E::A => {}
        E::V(q) => {}
        E::W(v) => {
            r = r + v.len() as i32 * 10000;
        }
    }
    let p4: P = mkp(n);
    let p5: P = p4.bump(2);
    r = r + p5.x + p5.s.len() as i32 * 100000;
    let s1: T = T { x: n, s: format!("c") };
    let w2: W = W { k: K::Y(n + 1), t: s1, s: format!("d"), o: Some(n), v: mkv(n + 1) };
    r = r + w2.v.len() as i32 * 1000000;
    r
}
