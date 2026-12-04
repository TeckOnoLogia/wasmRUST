struct Pt {
    x: i32,
    s: String,
}

enum E {
    A,
    V(Box<Vec<i32>>),
    S(Box<Vec<String>>),
    P(Box<Vec<Pt>>),
}

fn mkv(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v
}

fn mkpt(n: i32) -> Vec<Pt> {
    let mut v: Vec<Pt> = Vec::new();
    v.push(Pt { x: n, s: format!("a{}", n) });
    v.push(Pt { x: n + 2, s: format!("b{}", n) });
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let e: E = E::V(Box::new(mkv(n)));
    match e {
        E::A => {}
        E::V(w) => {
            r = r + w.len() as i32 + w[0] * 10 + w[1] * 100;
        }
        E::S(_s) => {}
        E::P(_p) => {}
    }
    let mut vs: Vec<String> = Vec::new();
    vs.push(format!("xy{}", n));
    vs.push(format!("z"));
    let e2: E = E::S(Box::new(vs));
    if let E::S(q) = e2 {
        r = r + q.len() as i32 * 1000;
        let s0: String = q[0].clone();
        r = r + s0.len() as i32 * 10000;
        let s2: String = q[1].clone();
        r = r + s2.len() as i32 * 100000;
    }
    let pv: Vec<Pt> = mkpt(n);
    let e3: E = E::P(Box::new(pv));
    match e3 {
        E::A => {}
        E::V(_w) => {}
        E::S(_s) => {}
        E::P(p) => {
            r = r + p.len() as i32 * 1000000;
            r = r + p[0].x * 10;
            let s1: String = p[1].s.clone();
            r = r + s1.len() as i32 * 10000000;
        }
    }
    let mut wv: Vec<i32> = Vec::new();
    wv.push(1);
    wv.push(7);
    let e4: E = E::V(Box::new(wv));
    match e4 {
        E::V(w2) => {
            r = r + w2.len() as i32 * 100 + w2[1];
        }
        _ => {}
    }
    r
}
