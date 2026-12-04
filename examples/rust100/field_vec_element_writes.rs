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

fn mki(n: i32) -> Inner {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    Inner { x: n, s: format!("a{}", n), v: v }
}

fn mkm(n: i32) -> Mid {
    let i: Inner = mki(n);
    Mid { inner: i, k: n }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut b: Bag = Bag { m: Vec::new() };
    let m1: Mid = mkm(n);
    b.m.push(m1);
    let m2: Mid = mkm(n + 1);
    b.m.push(m2);
    b.m[0].inner.x = n + 5;
    b.m[0].inner.x += 2;
    b.m[0].inner.s = format!("zz{}", n);
    b.m[1].inner.x = b.m[1].inner.x + 3;
    b.m[1].inner.s = format!("q");
    b.m[1].inner.v.push(n + 7);
    let mut i: usize = 0;
    while i < b.m.len() {
        b.m[i].inner.x = b.m[i].inner.x + 1;
        b.m[i].inner.v.push(i as i32);
        i = i + 1;
    }
    let mut r: i32 = 0;
    r = r + b.m[0].inner.x + b.m[0].inner.s.len() as i32 * 10;
    r = r + b.m[1].inner.x * 100 + b.m[1].inner.s.len() as i32 * 1000;
    r = r + b.m[0].inner.v.len() as i32 * 10000;
    r = r + b.m[1].inner.v.len() as i32 * 100000;
    r = r + b.m[1].inner.v[1] * 1000000;
    r
}
