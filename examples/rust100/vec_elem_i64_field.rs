struct D {
    a: i32,
    b: i64,
    c: i32,
}

struct F {
    x: i32,
    y: f64,
    z: i32,
}

fn mk(a: i32, b: i64, c: i32) -> D {
    D { a: a, b: b, c: c }
}

fn mf(x: i32, y: f64, z: i32) -> F {
    F { x: x, y: y, z: z }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<D> = Vec::new();
    let d0: D = mk(n, 100 + n as i64, 7);
    let d1: D = mk(n + 1, 200 + n as i64, 8);
    v.push(d0);
    v.push(d1);
    v[1].c = v[1].c + 40;
    let mut w: Vec<F> = Vec::new();
    let f0: F = mf(n, 1.5, 3);
    let f1: F = mf(n + 2, 2.5, 4);
    w.push(f0);
    w.push(f1);
    let fs: f64 = w[1].y;
    v[1].a * 1000 + (v[1].b as i32) * 10 + v[1].c + v[0].c + (fs * 100.0) as i32
}
