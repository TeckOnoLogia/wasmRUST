#[derive(Clone, Copy)]
struct P {
    x: i32,
}

enum E {
    A,
    V { xs: Vec<P>, o: Option<i32>, tag: i32 },
    W { o: Option<Vec<P>>, tag: i32 },
    T(Option<i32>, i32),
    U(Option<Vec<P>>, i32),
}

fn make_p(n: i32) -> Vec<P> {
    let mut v: Vec<P> = Vec::new();
    v.push(P { x: n });
    v.push(P { x: n + 1 });
    v
}

fn make_e(n: i32) -> E {
    let mut r: E = E::A;
    if n >= 0 {
        r = E::V { xs: make_p(n), o: Some(n + 5), tag: 3 };
    }
    r
}

fn make_w(n: i32) -> E {
    let mut r: E = E::W { o: None, tag: 6 };
    if n > 0 {
        r = E::W { o: Some(make_p(n)), tag: 5 };
    }
    r
}

fn make_t(n: i32) -> E {
    let mut r: E = E::T(None, 8);
    if n >= 0 {
        r = E::T(Some(n + 1), 2);
    }
    r
}

fn make_u(n: i32) -> E {
    let mut r: E = E::U(None, 9);
    if n > 0 {
        r = E::U(Some(make_p(n)), 4);
    }
    r
}

fn sel(e: E) -> i32 {
    match e {
        E::A => -1,
        E::V { xs, o, tag } => {
            let p: P = xs[1];
            let mut r: i32 = xs.len() as i32 + p.x + tag;
            if let Some(v) = o {
                r = r + v;
            }
            r
        }
        E::W { o, tag } => {
            let mut r: i32 = tag;
            match o {
                Some(w) => {
                    let p: P = w[0];
                    r = r + w.len() as i32 + p.x;
                }
                None => {
                    r = r + 40;
                }
            }
            r
        }
        E::T(o, tag) => {
            let mut r: i32 = tag;
            if let Some(v) = o {
                r = r + v;
            }
            r
        }
        E::U(o, tag) => {
            let mut r: i32 = tag;
            if let Some(w) = o {
                let p: P = w[0];
                r = r + w.len() as i32 + p.x;
            }
            r
        }
    }
}

fn wild(e: E) -> i32 {
    match e {
        E::A => 0,
        E::V { xs, .. } => xs.len() as i32,
        E::W { o, .. } => {
            let mut r: i32 = 0;
            if o.is_some() {
                r = 1;
            }
            r
        }
        _ => 3,
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e1: E = make_e(n);
    let e2: E = make_w(n);
    let e3: E = make_t(n);
    let e4: E = make_u(n);
    let e5: E = make_e(n);
    let e6: E = make_w(n);
    sel(e1) + sel(e2) + sel(e3) + sel(e4) + wild(e5) + wild(e6)
}
