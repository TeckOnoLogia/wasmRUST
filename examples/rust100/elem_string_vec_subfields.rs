struct T {
    s: String,
    v: Vec<i32>,
}

struct P {
    t: T,
    k: i32,
}

struct Inner {
    s: String,
    v: Vec<i32>,
}

struct Mid {
    inner: Inner,
    k: i32,
}

struct Bag {
    m: Vec<Mid>,
}

fn mk(n: i32, i: i32) -> Inner {
    let mut v: Vec<i32> = Vec::new();
    v.push(n + i);
    v.push(n * 2 + i);
    Inner { s: format!("a{}{}", n, i), v: v }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut vs: Vec<i32> = Vec::new();
    vs.push(n);
    let t: T = T { s: format!("ab{}", n), v: vs };
    let mut v: Vec<P> = Vec::new();
    v.push(P { t: t, k: n });
    r = r + v[0].t.s.len() as i32;
    r = r + v[0].t.v.len() as i32 * 10;
    r = r + v[0].t.v[0] * 100;
    if v[0].t.s.is_empty() {
        r = r + 7;
    }
    let s0: String = v[0].t.s.clone();
    r = r + s0.len() as i32 * 1000;
    let mut b: Bag = Bag { m: Vec::new() };
    let i1: Inner = mk(n, 1);
    let m1: Mid = Mid { inner: i1, k: n + 2 };
    b.m.push(m1);
    let i2: Inner = mk(n, 2);
    let m2: Mid = Mid { inner: i2, k: n + 5 };
    b.m.push(m2);
    r = r + b.m[0].inner.s.len() as i32 * 10000;
    r = r + b.m[0].inner.v.len() as i32 * 100000;
    r = r + b.m[0].inner.v[0] * 1000000;
    r = r + b.m[0].inner.v[1] * 10000000;
    let s1: String = b.m[1].inner.s.clone();
    r = r + s1.len() as i32 * 100000000;
    if b.m[1].inner.s.is_empty() {
        r = r + 11;
    }
    let mut i: usize = 0;
    while i < b.m.len() {
        r = r + b.m[i].inner.v[0];
        i = i + 1;
    }
    r
}
