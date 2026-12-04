#[derive(PartialEq)]
struct P {
    x: i32,
    s: String,
    v: Vec<i32>,
    o: Option<i32>,
}

#[derive(PartialEq)]
struct Q {
    ss: Vec<String>,
}

#[derive(PartialEq)]
struct Bag {
    v: Vec<P>,
    w: Vec<Q>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

fn mkp(n: i32, x: i32, sv: i32, ov: i32, inner: i32) -> Bag {
    let mut b: Bag = Bag { v: Vec::new(), w: Vec::new() };
    let mut iv: Vec<i32> = Vec::new();
    iv.push(inner);
    iv.push(2);
    b.v.push(P { x: x, s: format!("s{}", sv), v: iv, o: Some(ov) });
    let mut sv2: Vec<String> = Vec::new();
    sv2.push(format!("q{}", n));
    b.w.push(Q { ss: sv2 });
    b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let a1: Bag = mkp(n, 1, 1, 5, 7);
    let b1: Bag = mkp(n, 1, 1, 5, 7);
    if same(a1, b1) {
        r = r + 1;
    }
    let a2: Bag = mkp(n, 1, 1, 5, 7);
    let b2: Bag = mkp(n, 1, 1, 5, 8);
    if same(a2, b2) {
        r = r + 10;
    }
    let a3: Bag = mkp(n, 1, 1, 5, 7);
    let b3: Bag = mkp(n, 1, 1, 6, 7);
    if same(a3, b3) {
        r = r + 100;
    }
    let a4: Bag = mkp(n, 1, 1, 5, 7);
    let b4: Bag = mkp(n, 1, 2, 5, 7);
    if same(a4, b4) {
        r = r + 1000;
    }
    let mut a5: Bag = mkp(n, 1, 1, 5, 7);
    let mut b5: Bag = mkp(n, 1, 1, 5, 7);
    b5.w.push(Q { ss: Vec::new() });
    if same(a5, b5) {
        r = r + 10000;
    }
    r
}
