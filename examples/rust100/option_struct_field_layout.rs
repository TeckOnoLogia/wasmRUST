struct P {
    x: i32,
    s: String,
}

struct Q {
    o: Option<P>,
    k: i32,
}

struct Later {
    y: i64,
    z: i32,
}

struct Fwd {
    p: Option<Later>,
}

fn flag(q: Q) -> i32 {
    if q.o.is_some() {
        1
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let q: Q = Q { o: None, k: n };
    let q2: Q = Q { o: Some(P { x: n + 5, s: format!("ab") }), k: 2 };
    let f: Fwd = Fwd { p: Some(Later { y: 5, z: n }) };
    let mut r: i32 = 0;
    if q.o.is_none() {
        r = r + 1;
    }
    if q2.o.is_some() {
        r = r + 10;
    }
    if f.p.is_some() {
        r = r + 100;
    }
    r = r + q.k * 1000 + q2.k;
    r = r + flag(q2) * 10000;
    r
}
