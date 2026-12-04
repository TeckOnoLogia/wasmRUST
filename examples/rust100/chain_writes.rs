#[derive(Clone)]
struct T {
    x: i32,
    s: String,
    v: Vec<i32>,
}

struct P {
    t: T,
    k: i32,
}

#[derive(Clone)]
struct Inner {
    x: i32,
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

fn mkt(n: i32) -> T {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    T { x: n, s: format!("a{}", n), v: v }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let t: T = mkt(n);
    let mut v: Vec<P> = Vec::new();
    v.push(P { t: t, k: n });
    v[0].t.x = n + 5;
    v[0].t.s = format!("zz{}", n);
    v[0].t.v.push(n + 9);
    v[0].t.v.push(n + 10);
    let t2: T = v[0].t.clone();
    r = r + t2.x + t2.s.len() as i32 * 10 + t2.v.len() as i32 * 100;
    r = r + t2.v[1] * 1000 + t2.v[2] * 10000;
    let mut i: usize = 0;
    while i < v.len() {
        v[i].t.x = v[i].t.x + 1;
        v[i].t.v.push(i as i32);
        i = i + 1;
    }
    let t3: T = v[0].t.clone();
    r = r + t3.x + t3.v.len() as i32 * 100000 + t3.v[3] * 1000000;
    let mut b: Bag = Bag { m: Vec::new() };
    let mut bv: Vec<i32> = Vec::new();
    bv.push(n + 1);
    let i1: Inner = Inner { x: n + 2, s: format!("i{}", n), v: bv };
    let m1: Mid = Mid { inner: i1, k: n + 3 };
    b.m.push(m1);
    b.m[0].inner.v.push(n + 4);
    b.m[0].inner.v.push(n + 6);
    r = r + b.m[0].inner.v.len() as i32 * 10000000;
    r = r + b.m[0].inner.v[1] * 100000000;
    r = r + b.m[0].inner.x * 10;
    r
}
