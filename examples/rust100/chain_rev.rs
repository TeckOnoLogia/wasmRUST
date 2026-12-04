struct P {
    x: i32,
}

fn make(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(3);
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: Vec<i32> = make(n);
    let mut b: Vec<i32> = Vec::new();
    b.push(10);
    b.push(20);
    b.push(30);
    let mut s: i32 = 0;
    for x in a.iter().chain(b.iter()).rev() {
        s = s * 10 + *x;
    }
    let mut m: i32 = 0;
    for x in a.iter().chain(b.iter()).rev().map(|y| *y + 1) {
        m = m * 10 + x;
    }
    let mut f: i32 = 0;
    for x in a.iter().chain(b.iter()).rev().filter(|y| **y > 5) {
        f = f * 10 + *x;
    }
    let mut h: i32 = 0;
    for x in a.iter().chain(b.iter()).rev() {
        if *x == 3 {
            break;
        }
        if *x == 20 {
            continue;
        }
        h = h * 10 + *x;
    }
    let mut names: Vec<String> = Vec::new();
    names.push(format!("ab{}", n));
    names.push(format!("b"));
    let mut more: Vec<String> = Vec::new();
    more.push(format!("cc"));
    let mut sl: i32 = 0;
    for q in names.iter().chain(more.iter()).rev() {
        sl = sl * 10 + q.len() as i32;
    }
    let mut ps: Vec<P> = Vec::new();
    ps.push(P { x: n });
    let mut qs: Vec<P> = Vec::new();
    qs.push(P { x: 7 });
    qs.push(P { x: 9 });
    let mut px: i32 = 0;
    for p in ps.iter().chain(qs.iter()).rev() {
        px = px * 10 + p.x;
    }
    let base: i32 = (s % 1000) * 100000 + (m % 1000) * 1000 + (f % 100) + h;
    base + (sl % 1000) * 1000 + px % 1000
}
