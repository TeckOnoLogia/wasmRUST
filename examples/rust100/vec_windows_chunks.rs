struct P {
    x: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let v: Vec<i32> = vec![1, 2, 3, 4, 5];
    let mut c1: i32 = 0;
    let mut s1: i32 = 0;
    for w in v.windows(3) {
        c1 += 1;
        s1 += w[0] + w[2];
    }
    if c1 == 3 && s1 == 18 {
        r += bit;
    }
    bit = bit * 2;
    let mut c2: i32 = 0;
    let mut last2: i32 = 0;
    for c in v.chunks(2) {
        c2 += 1;
        last2 = c.len() as i32;
    }
    if c2 == 3 && last2 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let mut c3: i32 = 0;
    for w in v.windows(6) {
        c3 += w.len() as i32;
    }
    if c3 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let e: Vec<i32> = Vec::new();
    let mut c4: i32 = 0;
    for w in e.windows(2) {
        c4 += w.len() as i32;
    }
    if c4 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let mut l5a: i32 = 0;
    let mut l5b: i32 = 0;
    let mut i5: i32 = 0;
    for c in v.chunks(3) {
        i5 += 1;
        if i5 == 1 {
            l5a = c.len() as i32;
        } else {
            l5b = c.len() as i32;
        }
    }
    if i5 == 2 && l5a == 3 && l5b == 2 {
        r += bit;
    }
    bit = bit * 2;
    let mut vs: Vec<String> = Vec::new();
    vs.push(String::from("a"));
    vs.push(String::from("b"));
    vs.push(String::from("c"));
    let mut ok6: i32 = 0;
    for w in vs.windows(2) {
        if w[0] == "a" && w[1] == "b" {
            ok6 += 1;
        }
    }
    if ok6 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let v64: Vec<i64> = vec![10, 20, 30, 40, 50];
    let mut s7: i64 = 0;
    for c in v64.chunks(2) {
        s7 += c.len() as i64;
    }
    if s7 == 5 {
        r += bit;
    }
    bit = bit * 2;
    let vf: Vec<f64> = vec![1.5, 2.5, 3.5, 4.5];
    let mut s8: f64 = 0.0;
    for w in vf.windows(2) {
        s8 += w[1];
    }
    if s8 == 10.5 {
        r += bit;
    }
    bit = bit * 2;
    let mut ps: Vec<P> = Vec::new();
    ps.push(P { x: 1 });
    ps.push(P { x: 2 });
    ps.push(P { x: 3 });
    let mut s9: i32 = 0;
    for w in ps.windows(2) {
        s9 += w[0].x + w[1].x;
    }
    if s9 == 8 {
        r += bit;
    }
    bit = bit * 2;
    let mut c10: i32 = 0;
    for c in v.chunks(1) {
        c10 += c.len() as i32;
    }
    if c10 == 5 {
        r += bit;
    }
    r + n * 0
}
