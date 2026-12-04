struct Inner {
    x: i32,
    y: i32,
}

struct Mid {
    inner: Inner,
    k: i32,
}

struct Bag {
    m: Vec<Mid>,
    n: Vec<Inner>,
}

fn mk(i: i32, n: i32) -> Inner {
    Inner { x: n + i, y: n + i * 2 }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut b: Bag = Bag { m: Vec::new(), n: Vec::new() };
    let i1: Inner = mk(1, n);
    let m1: Mid = Mid { inner: i1, k: n + 2 };
    b.m.push(m1);
    let i2: Inner = mk(2, n);
    let m2: Mid = Mid { inner: i2, k: n + 5 };
    b.m.push(m2);
    let j1: Inner = mk(3, n);
    b.n.push(j1);
    let mut r: i32 = 0;
    r = r + b.m[0].inner.x;
    r = r + b.m[0].inner.y * 10;
    r = r + b.m[0].k * 100;
    r = r + b.m[1].inner.x * 1000;
    r = r + b.m[1].k * 10000;
    r = r + b.n[0].x * 100000;
    r = r + b.n[0].y * 1000000;
    let mut i: usize = 0;
    while i < b.m.len() {
        r = r + b.m[i].inner.y * 10000000;
        i = i + 1;
    }
    r
}
