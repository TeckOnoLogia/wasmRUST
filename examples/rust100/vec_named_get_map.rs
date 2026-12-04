#[derive(Clone)]
struct P {
    a: i32,
    b: String,
}

#[derive(Clone)]
struct Q {
    x: i64,
    s: String,
    y: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut v: Vec<P> = Vec::new();
    v.push(P { a: 10, b: String::from("x") });
    v.push(P { a: 20, b: String::from("y") });

    if let Some(a) = v.get(1).map(|p| p.a) {
        if a == 20 {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(a2) = v.get(5).map(|p| p.a) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let idx: i32 = 0;
    if let Some(a3) = v.get(idx as usize).map(|p| p.a) {
        if a3 == 10 {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(t) = v.get(0).map(|p| p.b.clone()) {
        if t == "x" {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(t2) = v.get(1).map(|p| p.b.to_string()) {
        if t2.len() == 1 && t2 == "y" {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(t3) = v.get(4).map(|p| p.b.clone()) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut q: Vec<Q> = Vec::new();
    q.push(Q { x: 7000000000, s: String::from("aa"), y: 3 });
    if let Some(y) = q.get(0).map(|p| p.y) {
        if y == 3 {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(x) = q.get(0).map(|p| p.x) {
        if x == 7000000000 {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(s) = q.get(0).map(|p| p.s.clone()) {
        if s == "aa" {
            r += bit;
        }
    }
    bit = bit * 2;

    if v.len() == 2 && v[0].a == 10 {
        r += bit;
    }

    r + n * 0
}
