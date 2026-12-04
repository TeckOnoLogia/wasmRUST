#[derive(Clone)]
struct P {
    x: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    a.push(3);
    a.push(7);
    let mut b: Vec<i32> = Vec::new();
    b.push(10);
    b.push(20);
    b.push(30);

    let w1: Vec<i32> = a.clone().into_iter().filter(|x| *x > 2).collect();
    let w2: Vec<i32> = a.clone().into_iter().chain(b.clone().into_iter()).filter(|x| *x > n).collect();
    let w3: Vec<i32> = a.clone().into_iter().chain(b.clone().into_iter()).rev().filter(|x| *x % 2 == 0).collect();
    let w4: Vec<i32> = a.clone().into_iter().rev().filter(|x| *x > 2).collect();
    let w5: Vec<i32> = a
        .clone()
        .into_iter()
        .chain(b.clone().into_iter())
        .filter(|x| {
            if *x > 100 {
                return false;
            }
            *x <= 20
        })
        .collect();

    let mut s1: Vec<String> = Vec::new();
    s1.push(format!("aa{}", n));
    s1.push(format!("b"));
    let mut s2: Vec<String> = Vec::new();
    s2.push(format!("ccc"));
    let ws: Vec<String> = s1.clone().into_iter().chain(s2.clone().into_iter()).rev().filter(|q| q.len() > 2).collect();

    let mut p1: Vec<P> = Vec::new();
    p1.push(P { x: n });
    p1.push(P { x: 5 });
    let mut p2: Vec<P> = Vec::new();
    p2.push(P { x: 7 });
    let wp: Vec<P> = p1.clone().into_iter().chain(p2.clone().into_iter()).rev().filter(|p| p.x > 1).collect();

    let mut sum: i32 = 0;
    for x in w1.iter() { sum = sum * 10 + x; }
    let mut sum2: i32 = 0;
    for x in w2.iter() { sum2 = sum2 * 10 + x; }
    let mut sum3: i32 = 0;
    for x in w3.iter() { sum3 = sum3 * 10 + x; }
    let mut sum4: i32 = 0;
    for x in w4.iter() { sum4 = sum4 * 10 + x; }
    let mut sum5: i32 = 0;
    for x in w5.iter() { sum5 = sum5 * 10 + x; }
    let mut sl: i32 = 0;
    for q in ws.iter() { sl = sl * 10 + q.len() as i32; }
    let mut px: i32 = 0;
    for p in wp.iter() { px = px * 10 + p.x; }

    (sum % 10000) * 10000000
        + (sum2 % 10000) * 1000
        + (sum3 % 1000) * 100
        + (sum4 % 100) * 10
        + sum5 % 100000
        + (sl % 100) * 1000
        + px % 1000
}
