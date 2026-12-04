struct P {
    x: i32,
    s: String,
}

enum E {
    A,
    P(P),
    T(i32, String),
}

enum W {
    V {
        x: i32,
        s: String,
    },
    A,
}

fn mkw(n: i32) -> W {
    W::V { x: n, s: format!("q{}", n) }
}

fn mkp(n: i32) -> P {
    P { x: n, s: format!("k{}", n) }
}

fn peek(n: i32) -> Option<i32> {
    let mut o: Option<i32> = None;
    if n > 0 {
        o = Some(n);
    }
    o
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let e: E = E::P(mkp(n));
    match e {
        E::A => {}
        E::P(ref p) => {
            r = r + p.x + p.s.len() as i32 * 10;
        }
        E::T(ref k, ref s) => {
            r = r + *k + s.len() as i32;
        }
    }
    let e2: E = E::T(n, format!("t{}", n));
    match e2 {
        E::A => {}
        E::P(ref p) => {}
        E::T(ref k, ref s) => {
            r = r + *k * 100 + s.len() as i32 * 1000;
        }
    }
    let mut o: Option<String> = Some(format!("w{}", n));
    while let Some(ref s2) = o {
        r = r + s2.len() as i32 * 10000;
        o = None;
    }
    let Some(ref v) = peek(n) else {
        r = r + 5;
        return r;
    };
    r = r + *v * 100000;
    let y: i32 = if let Some(ref q) = peek(n + 1) {
        *q * 7
    } else {
        3
    };
    r = r + y;
    let ec: E = E::A;
    match ec {
        ref whole => {
            r = r + 11;
            let _ = whole;
        }
    }
    let w: W = mkw(n);
    match w {
        W::A => {}
        W::V { ref x, ref s } => {
            r = r + *x * 10 + s.len() as i32 * 10000000;
        }
    }
    let w2: W = W::V { x: n + 1, s: format!("r") };
    if let W::V { ref s, .. } = w2 {
        r = r + s.len() as i32 * 100000000;
    }
    let e4: E = E::T(n, format!("z"));
    match e4 {
        E::T(k, ref s) => {
            r = r + k + s.len() as i32 * 1000000;
        }
        _ => {
            r = r + 9;
        }
    }
    r
}
