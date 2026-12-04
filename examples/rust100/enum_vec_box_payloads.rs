#[derive(PartialEq)]
struct P {
    x: i32,
    s: String,
}

#[derive(PartialEq)]
enum E {
    A,
    V(Vec<Box<i32>>),
    S(Vec<Box<String>>),
    P(Vec<Box<P>>),
}

fn eq(a: E, b: E) -> bool {
    a == b
}

fn mkv(n: i32) -> Vec<Box<i32>> {
    let mut v: Vec<Box<i32>> = Vec::new();
    v.push(Box::new(n));
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut v: Vec<Box<i32>> = Vec::new();
    v.push(Box::new(n + 1));
    v.push(Box::new(7));
    r = r + v.len() as i32;
    r = r + *v[0];
    r = r + *v[1] * 10;
    let e: E = E::V(v);
    match e {
        E::A => {}
        E::V(w) => {
            r = r + w.len() as i32 * 100;
        }
        E::S(w2) => {}
        E::P(w3) => {}
    }
    let mut s: Vec<Box<String>> = Vec::new();
    s.push(Box::new(format!("ab{}", n)));
    let e2: E = E::S(s);
    match e2 {
        E::A => {}
        E::V(w) => {}
        E::S(w2) => {
            r = r + w2.len() as i32 * 1000;
            let s0: String = (*w2[0]).clone();
            r = r + s0.len() as i32 * 10000;
        }
        E::P(w3) => {}
    }
    let mut pv: Vec<Box<P>> = Vec::new();
    pv.push(Box::new(P { x: n, s: format!("p") }));
    r = r + pv[0].x + pv.len() as i32 * 100000;
    let e3: E = E::P(pv);
    match e3 {
        E::A => {}
        E::V(w) => {}
        E::S(w2) => {}
        E::P(w3) => {
            r = r + w3.len() as i32 * 1000;
        }
    }
    let va: Vec<Box<i32>> = mkv(n);
    let vb: Vec<Box<i32>> = mkv(n);
    let vc: Vec<Box<i32>> = mkv(n + 1);
    let ea: E = E::V(va);
    let eb: E = E::V(vb);
    let ec: E = E::V(vc);
    if eq(ea, eb) {
        r = r + 10000000;
    }
    let ea2: E = E::V(mkv(n));
    if eq(ea2, ec) {
        r = r + 100000000;
    }
    r
}
