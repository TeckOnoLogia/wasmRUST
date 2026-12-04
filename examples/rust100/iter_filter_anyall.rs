#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = vec![1, 5, 3, 4, 2];
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    if v.iter().filter(|x| **x > 1).any(|x| *x == 4) {
        r += bit;
    }
    bit = bit * 2;
    if !v.iter().filter(|x| **x > 4).any(|x| *x == 3) {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().filter(|x| **x > 4).all(|x| *x > 2) {
        r += bit;
    }
    bit = bit * 2;
    if !v.iter().filter(|x| **x > 1).all(|x| *x > 1) {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().filter(|x| **x > 9).all(|x| *x > 100) {
        r += bit;
    }
    bit = bit * 2;

    let lim: i32 = 3 + n * 0;
    if v.iter().filter(|x| **x > lim).any(|x| *x == 5) {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().filter(|x| **x > lim).any(|x| *x == 2) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let e: Vec<i32> = Vec::new();
    if e.iter().filter(|x| **x > 0).all(|x| *x > 0) {
        r += bit;
    }
    bit = bit * 2;
    if !e.iter().filter(|x| **x > 0).any(|x| *x > 0) {
        r += bit;
    }
    bit = bit * 2;

    let mut w: Vec<i64> = Vec::new();
    w.push(10);
    w.push(50);
    w.push(30);
    if w.iter().filter(|x| **x > 15).any(|x| *x == 30) {
        r += bit;
    }
    bit = bit * 2;

    let mut f: Vec<f64> = Vec::new();
    f.push(1.5);
    f.push(9.5);
    if f.iter().filter(|x| **x > 2.0).all(|x| *x > 9.0) {
        r += bit;
    }
    bit = bit * 2;

    let mut s: Vec<String> = Vec::new();
    s.push(String::from("aa"));
    s.push(String::from("bbb"));
    if s.iter().filter(|q| q.len() > 1).any(|q| q.as_str() == "bbb") {
        r += bit;
    }
    bit = bit * 2;
    if s.iter().filter(|q| q.len() > 2).all(|q| q.as_str() != "aa") {
        r += bit;
    }
    bit = bit * 2;

    let mut u: Vec<i32> = Vec::new();
    u.push(7);
    u.push(8);
    if v.iter().chain(u.iter()).filter(|x| **x > 6).any(|x| *x == 8) {
        r += bit;
    }
    bit = bit * 2;

    if v.iter().filter(|x| **x > 1).count() == 4 {
        r += bit;
    }

    r + n * 0
}
