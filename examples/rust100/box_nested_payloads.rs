#[derive(PartialEq)]
struct Pt {
    x: i32,
    s: String,
}

#[derive(PartialEq)]
enum E {
    A,
    I(Box<Box<i32>>),
    S(Box<Box<String>>),
    P(Box<Box<Pt>>),
    V(Box<Box<Vec<i32>>>),
    T(Box<Box<Box<i32>>>),
}

fn mkv(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let e: E = E::I(Box::new(Box::new(n + 1)));
    match e {
        E::I(v) => {
            r = r + **v * 10;
        }
        _ => {}
    }
    let s: String = format!("ab{}", n);
    let e2: E = E::S(Box::new(Box::new(s)));
    match e2 {
        E::S(t) => {
            r = r + t.len() as i32 * 100;
        }
        _ => {}
    }
    let p: Pt = Pt { x: n + 2, s: format!("p{}", n) };
    let e3: E = E::P(Box::new(Box::new(p)));
    match e3 {
        E::P(q) => {
            r = r + q.x + q.s.len() as i32 * 1000;
        }
        _ => {}
    }
    let e4: E = E::V(Box::new(Box::new(mkv(n))));
    match e4 {
        E::V(w) => {
            r = r + w.len() as i32 * 10000 + w[0] * 100000 + w[1] * 1000000;
        }
        _ => {}
    }
    let e5: E = E::T(Box::new(Box::new(Box::new(n + 7))));
    match e5 {
        E::T(z) => {
            r = r + ***z * 10000000;
        }
        _ => {}
    }
    if E::I(Box::new(Box::new(n))) == E::I(Box::new(Box::new(n))) {
        r = r + 100000000;
    }
    if E::I(Box::new(Box::new(n))) != E::I(Box::new(Box::new(n + 1))) {
        r = r + 1000000000;
    }
    let sx: String = format!("x{}", n);
    if E::S(Box::new(Box::new(sx.clone()))) == E::S(Box::new(Box::new(sx))) {
        r = r + 11;
    }
    let v1: Vec<i32> = mkv(n);
    let v2: Vec<i32> = mkv(n);
    let v3: Vec<i32> = mkv(n + 1);
    if E::V(Box::new(Box::new(v1))) == E::V(Box::new(Box::new(v2))) {
        r = r + 22;
    }
    if E::V(Box::new(Box::new(v3))) != E::V(Box::new(Box::new(mkv(n)))) {
        r = r + 33;
    }
    r
}
