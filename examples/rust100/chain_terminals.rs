#[derive(Clone)]
struct P {
    x: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    a.push(3);
    let mut b: Vec<i32> = Vec::new();
    b.push(10);
    b.push(20);
    b.push(30);

    let cnt: i32 = a.iter().chain(b.iter()).count() as i32;
    let sm: i32 = a.iter().chain(b.iter()).sum();
    let sm2: i32 = a.iter().chain(b.iter()).take(2).sum();
    let sm3: i32 = a.iter().chain(b.iter()).skip(2).sum();
    let any: bool = a.iter().chain(b.iter()).any(|x| *x > 15);
    let all: bool = a.iter().chain(b.iter()).all(|x| *x > 0);

    let w: Vec<i32> = a.clone().into_iter().chain(b.clone().into_iter()).collect();
    let w2: Vec<i32> = w.clone().into_iter().chain(a.clone().into_iter()).collect();

    let mut s1: Vec<String> = Vec::new();
    s1.push(format!("ab{}", n));
    let mut s2: Vec<String> = Vec::new();
    s2.push(format!("c"));
    let ws: Vec<String> = s1.clone().into_iter().chain(s2.clone().into_iter()).collect();
    let mut sl: i32 = 0;
    for q in ws.iter() {
        sl = sl + q.len() as i32;
    }

    let mut p1: Vec<P> = Vec::new();
    p1.push(P { x: n });
    let mut p2: Vec<P> = Vec::new();
    p2.push(P { x: 7 });
    let wp: Vec<P> = p1.clone().into_iter().chain(p2.clone().into_iter()).collect();
    let mut px: i32 = 0;
    for p in wp.iter() {
        px = px + p.x;
    }

    let mut k: i32 = 0;
    if any {
        k = k + 1;
    }
    if all {
        k = k + 2;
    }

    let wl: i32 = w2.len() as i32;
    let mut wsx: i32 = 0;
    for q in w2.iter() {
        wsx = wsx + q;
    }
    cnt * 10000000
        + sm * 100000
        + sm2 * 1000
        + sm3
        + wl * 10
        + wsx
        + sl * 100
        + px
        + k * 0
}
