struct Inner {
    x: i32,
    y: i32,
}

struct Mid {
    inner: Inner,
    k: i32,
}

struct Outer {
    mid: Mid,
    tag: i32,
}

fn mko(n: i32, d: i32) -> Outer {
    let i: Inner = Inner { x: n + d, y: n - d };
    let m: Mid = Mid { inner: i, k: n * d };
    Outer { mid: m, tag: d }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<Outer> = Vec::new();
    let a: Outer = mko(n, 1);
    v.push(a);
    let b: Outer = mko(n, 2);
    v.push(b);
    let mut r: i32 = 0;
    r = r + v[0].mid.inner.x;
    r = r + v[0].mid.inner.y * 10;
    r = r + v[0].mid.k * 100;
    r = r + v[0].tag * 1000;
    r = r + v[1].mid.inner.x * 10000;
    r = r + v[1].mid.k * 100000;
    let mut i: usize = 0;
    while i < v.len() {
        r = r + v[i].mid.inner.y * 1000000;
        if v[i].mid.inner.x > 5 {
            r = r + 7;
        }
        i = i + 1;
    }
    let mut w: Vec<Mid> = Vec::new();
    let m1: Mid = Mid { inner: Inner { x: n + 3, y: n + 4 }, k: n + 5 };
    w.push(m1);
    r = r + w[0].inner.x * 10 + w[0].inner.y * 100 + w[0].k * 1000;
    r
}
