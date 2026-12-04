struct Inner {
    x: i32,
    s: String,
    v: Vec<i32>,
    o: Option<i32>,
}

struct Mid {
    inner: Inner,
    k: i32,
}

struct Outer {
    mid: Mid,
    tag: String,
}

fn mki(n: i32) -> Inner {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    Inner { x: n, s: format!("s{}", n), v: v, o: Some(n + 2) }
}

fn mkm(n: i32) -> Mid {
    let i: Inner = mki(n);
    Mid { inner: i, k: n * 10 }
}

fn mko(n: i32) -> Outer {
    let m: Mid = mkm(n);
    Outer { mid: m, tag: format!("t{}", n) }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let o: Outer = mko(n);
    let mut r: i32 = 0;
    r = r + o.mid.k;
    r = r + o.mid.inner.x * 10;
    r = r + o.mid.inner.s.len() as i32 * 100;
    r = r + o.mid.inner.v.len() as i32 * 1000;
    r = r + o.mid.inner.v[0] * 10000;
    if let Some(q) = o.mid.inner.o {
        r = r + q * 100000;
    }
    r = r + o.tag.len() as i32 * 1000000;
    let x2: i32 = o.mid.inner.x;
    r = r + x2;
    if o.mid.inner.x == n {
        r = r + 3;
    }
    let s2: String = o.mid.inner.s;
    r = r + s2.len() as i32 * 10000000;
    let mut o2: Outer = mko(n + 1);
    o2.mid.inner.x = n + 7;
    o2.mid.k = o2.mid.k + 2;
    o2.mid.inner.v.push(n + 5);
    o2.mid.inner.s = format!("zz{}", n);
    o2.mid.inner.v[0] = n + 9;
    o2.mid.inner.v[1] = o2.mid.inner.v[0] + 1;
    let i2: Inner = o2.mid.inner;
    r = r + i2.x + o2.mid.k * 10 + i2.v.len() as i32 * 100 + i2.s.len() as i32 * 1000;
    r = r + i2.v[0] + i2.v[1];
    r
}
