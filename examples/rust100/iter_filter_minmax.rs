#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let v: Vec<i32> = vec![1, 5, 3, 4, 2];

    if let Some(m) = v.iter().filter(|x| **x < 4).max() {
        if *m == 3 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(m) = v.iter().filter(|x| **x < 4).min() {
        if *m == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(m) = v.iter().filter(|x| **x == 9).max() {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if let Some(m) = v.iter().filter(|x| **x > 1).max_by_key(|x| -(**x)) {
        if *m == 2 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(m) = v.iter().filter(|x| **x > 1).min_by_key(|x| -(**x)) {
        if *m == 5 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(m) = v.iter().filter(|x| **x > 1).max_by(|a, b| a.cmp(b)) {
        if *m == 5 {
            r += bit;
        }
    }
    bit = bit * 2;

    let lim: i32 = 3 + n * 0;
    if let Some(m) = v.iter().filter(|x| **x > lim).max() {
        if *m == 5 {
            r += bit;
        }
    }
    bit = bit * 2;

    let e: Vec<i32> = Vec::new();
    if let Some(m) = e.iter().filter(|x| **x > 0).max() {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let w: Vec<i64> = vec![10, 20, 30];
    if let Some(m) = w.iter().filter(|x| **x > 10).min() {
        if *m == 20 {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(m) = v.iter().max() {
        if *m == 5 {
            r += bit;
        }
    }

    r + n * 0
}
