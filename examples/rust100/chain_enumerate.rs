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
    let mut si: i32 = 0;
    let mut sx: i32 = 0;
    for (i, x) in a.iter().chain(b.iter()).enumerate() {
        si = si * 10 + i as i32;
        sx = sx * 10 + *x;
    }

    let mut names: Vec<String> = Vec::new();
    names.push(format!("aa{}", n));
    names.push(format!("b"));
    let mut more: Vec<String> = Vec::new();
    more.push(format!("cc"));
    let mut sl: i32 = 0;
    for (i, q) in names.iter().chain(more.iter()).enumerate() {
        sl = sl * 10 + (i as i32) + q.len() as i32;
    }

    let mut ps: Vec<P> = Vec::new();
    ps.push(P { x: n });
    let mut qs: Vec<P> = Vec::new();
    qs.push(P { x: 7 });
    qs.push(P { x: 9 });
    let mut px: i32 = 0;
    for (i, p) in ps.iter().chain(qs.iter()).enumerate() {
        px = px * 10 + (i as i32) + p.x;
    }

    (si % 1000) * 100000 + (sx % 100000) * 10 + (sl % 1000) * 1000 + px % 1000
}
