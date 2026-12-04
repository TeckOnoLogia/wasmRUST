#[derive(PartialEq)]
struct Pt {
    x: i32,
    s: String,
}

#[derive(PartialEq)]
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

fn sames<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if E::V(Box::new(mkv(n))) == E::V(Box::new(mkv(n))) {
        r = r + 1;
    }
    if E::V(Box::new(mkv(n))) != E::V(Box::new(mkv(n + 1))) {
        r = r + 10;
    }
    if E::V(Box::new(mkv(n))) != E::A {
        r = r + 100;
    }
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    let mut b: Vec<i32> = Vec::new();
    b.push(n);
    b.push(1);
    if E::V(Box::new(a)) != E::V(Box::new(b)) {
        r = r + 1000;
    }
    let mut s1: Vec<String> = Vec::new();
    s1.push(format!("ab{}", n));
    let mut s2: Vec<String> = Vec::new();
    s2.push(format!("ab{}", n));
    if E::S(Box::new(s1)) == E::S(Box::new(s2)) {
        r = r + 10000;
    }
    let mut s3: Vec<String> = Vec::new();
    s3.push(format!("ab{}", n + 1));
    let mut s4: Vec<String> = Vec::new();
    s4.push(format!("ab{}", n));
    if E::S(Box::new(s3)) != E::S(Box::new(s4)) {
        r = r + 100000;
    }
    let mut p1: Vec<Pt> = Vec::new();
    p1.push(Pt { x: n, s: format!("p{}", n) });
    let mut p2: Vec<Pt> = Vec::new();
    p2.push(Pt { x: n, s: format!("p{}", n) });
    if E::P(Box::new(p1)) == E::P(Box::new(p2)) {
        r = r + 1000000;
    }
    let mut p3: Vec<Pt> = Vec::new();
    p3.push(Pt { x: n, s: format!("q{}", n) });
    let mut p4: Vec<Pt> = Vec::new();
    p4.push(Pt { x: n, s: format!("p{}", n) });
    if E::P(Box::new(p3)) != E::P(Box::new(p4)) {
        r = r + 10000000;
    }
    let mut p5: Vec<Pt> = Vec::new();
    p5.push(Pt { x: n + 1, s: format!("p{}", n) });
    let mut p6: Vec<Pt> = Vec::new();
    p6.push(Pt { x: n, s: format!("p{}", n) });
    if E::P(Box::new(p5)) != E::P(Box::new(p6)) {
        r = r + 100000000;
    }
    let e1: E = E::V(Box::new(mkv(n)));
    let e2: E = E::V(Box::new(mkv(n)));
    if sames(e1, e2) {
        r = r + 1000000000;
    }
    r
}
