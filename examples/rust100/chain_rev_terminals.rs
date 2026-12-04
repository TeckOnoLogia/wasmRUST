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

    let cnt: i32 = a.iter().chain(b.iter()).rev().count() as i32;
    let sm: i32 = a.iter().chain(b.iter()).rev().sum();
    let w: Vec<i32> = a
        .clone()
        .into_iter()
        .chain(b.clone().into_iter())
        .rev()
        .collect();
    let mut ws: i32 = 0;
    for x in w.iter() {
        ws = ws * 10 + x;
    }

    let mut s1: Vec<String> = Vec::new();
    s1.push(format!("aa{}", n));
    let mut s2: Vec<String> = Vec::new();
    s2.push(format!("bb"));
    let w2: Vec<String> = s1
        .clone()
        .into_iter()
        .chain(s2.clone().into_iter())
        .rev()
        .collect();
    let mut sl: i32 = 0;
    for q in w2.iter() {
        sl = sl * 10 + q.len() as i32;
    }

    let mut p1: Vec<P> = Vec::new();
    p1.push(P { x: n });
    let mut p2: Vec<P> = Vec::new();
    p2.push(P { x: 7 });
    let w3: Vec<P> = p1
        .clone()
        .into_iter()
        .chain(p2.clone().into_iter())
        .rev()
        .collect();
    let mut px: i32 = 0;
    for p in w3.iter() {
        px = px * 10 + p.x;
    }

    let mut fa: Vec<f64> = Vec::new();
    fa.push(n as f64 / 3.0);
    fa.push(0.1);
    let mut fb: Vec<f64> = Vec::new();
    fb.push(0.2);
    fb.push(0.4);
    let sf: f64 = fa.iter().chain(fb.iter()).rev().sum();

    (cnt % 100) * 1000000
        + (sm % 1000) * 1000
        + ws % 100000
        + sl % 100
        + px % 10
        + (sf * 1000.0) as i32 % 10
}
