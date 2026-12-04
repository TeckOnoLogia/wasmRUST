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
    O(Option<P>),
    V(Vec<i32>),
}

fn mkp(x: i32, sv: i32) -> P {
    P { x: x, s: format!("a{}", sv) }
}

fn mkv(x: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(x);
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if E::B(n) == E::B(n) {
        r = r + 1;
    }
    if E::B(n) == E::B(n + 1) {
        r = r + 10;
    }
    if E::A == E::B(n) {
        r = r + 100;
    }
    if E::B(n) != E::B(n + 1) {
        r = r + 1000;
    }
    if E::S(format!("a{}", n)) == E::S(format!("a{}", n)) {
        r = r + 10000;
    }
    if E::S(format!("a{}", n)) == E::S(format!("b{}", n)) {
        r = r + 100000;
    }
    let p1: P = mkp(n, 1);
    let p2: P = mkp(n, 1);
    let p3: P = mkp(n, 2);
    let o1: Option<P> = Some(p1);
    let o2: Option<P> = Some(p2);
    let o3: Option<P> = Some(p3);
    let b1: bool = E::O(o1) == E::O(o2);
    if b1 {
        r = r + 1000000;
    }
    let p4: P = mkp(n, 1);
    let p5: P = mkp(n, 2);
    let o4: Option<P> = Some(p4);
    let o5: Option<P> = Some(p5);
    if E::O(o4) == E::O(o5) {
        r = r + 10000000;
    }
    if E::O(None) == E::O(None) {
        r = r + 100000000;
    }
    let v1: Vec<i32> = mkv(n);
    let v2: Vec<i32> = mkv(n);
    let v3: Vec<i32> = mkv(n + 1);
    if E::V(v1) == E::V(v2) {
        r = r + 1000000000;
    }
    let v4: Vec<i32> = mkv(n);
    let v5: Vec<i32> = mkv(n + 1);
    if E::V(v4) == E::V(v5) {
        r = r + 7;
    }
    r
}
