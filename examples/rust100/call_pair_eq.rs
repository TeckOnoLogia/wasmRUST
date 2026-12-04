#[derive(PartialEq)]
struct P {
    x: i32,
    s: String,
}

#[derive(PartialEq)]
enum E {
    A,
    B(i32),
    S(String),
}

#[derive(PartialEq)]
struct W {
    k: i32,
}

impl W {
    fn addk(&self, add: i32) -> E {
        E::B(self.k + add)
    }
}

fn mk(n: i32, tag: i32) -> E {
    let mut e: E = E::A;
    if tag == 1 {
        e = E::B(n);
    } else if tag == 2 {
        e = E::S(format!("a{}", n));
    }
    e
}

fn mkp(x: i32, s: i32) -> P {
    P { x: x, s: format!("s{}", s) }
}

fn side(n: i32) -> E {
    E::B(n)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if mk(n, 1) == mk(n, 1) {
        r = r + 1;
    }
    if mk(n, 1) == mk(n + 1, 1) {
        r = r + 10;
    }
    if mk(n, 0) == mk(n, 1) {
        r = r + 100;
    }
    if mk(n, 2) != mk(n, 2) {
        r = r + 1000;
    }
    if side(n) == mk(n, 1) {
        r = r + 10000;
    }
    let v: E = mk(n, 1);
    if v == mk(n, 1) {
        r = r + 100000;
    }
    let p1: P = mkp(n, 1);
    if p1 == mkp(n, 1) {
        r = r + 1000000;
    }
    if p1 == mkp(n + 1, 1) {
        r = r + 10000000;
    }
    if mkp(n, 1) == mkp(n, 2) {
        r = r + 100000000;
    }
    let w1: W = W { k: 2 };
    let e1: E = w1.addk(0);
    let e2: E = w1.addk(0);
    if e1 == e2 {
        r = r + 10000000;
    }
    let e3: E = w1.addk(1);
    if e1 == e3 {
        r = r + 100000000;
    }
    r
}
