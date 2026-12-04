#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = vec![1, 5, 3, 4, 2];
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    if let Some(i) = v.iter().filter(|x| **x > 1).position(|x| *x == 4) {
        if i == 2 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(_i) = v.iter().filter(|x| **x > 4).position(|x| *x == 2) {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if let Some(i) = v.iter().filter(|x| **x > 1).position(|x| *x == 3) {
        if i == 1 {
            r += bit;
        }
    }
    bit = bit * 2;

    let lim: i32 = 2 + n * 0;
    if let Some(i) = v.iter().filter(|x| **x > lim).position(|x| *x == 3) {
        if i == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    if v.iter().filter(|x| **x > 1).position(|x| *x == 4).unwrap_or(0) == 2 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().filter(|x| **x > 9).position(|x| *x == 4).is_none() {
        r += bit;
    }
    bit = bit * 2;

    let o: Option<usize> = v.iter().filter(|x| **x > 1).position(|x| *x == 5);
    if let Some(i) = o {
        if i == 0 {
            r += bit;
        }
    }
    bit = bit * 2;
    let o2 = v.iter().filter(|x| **x > 2).position(|x| *x == 4);
    if let Some(i) = o2 {
        if i == 1 {
            r += bit;
        }
    }
    bit = bit * 2;

    let e: Vec<i32> = Vec::new();
    if e.iter().filter(|x| **x > 0).position(|x| *x > 0).is_none() {
        r += bit;
    }
    bit = bit * 2;

    let mut w: Vec<i64> = Vec::new();
    w.push(10);
    w.push(50);
    w.push(30);
    w.push(40);
    if let Some(i) = w.iter().filter(|x| **x > 15).position(|x| *x == 40) {
        if i == 2 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut f: Vec<f64> = Vec::new();
    f.push(1.5);
    f.push(9.5);
    f.push(4.5);
    if let Some(i) = f.iter().filter(|x| **x > 2.0).position(|x| *x > 9.0) {
        if i == 0 {
            r += bit;
        }
    }
    bit = bit * 2;

    let s: Vec<String> = vec![String::from("aa"), String::from("bb"), String::from("aa")];
    if let Some(i) = s.iter().filter(|q| **q == "aa").position(|q| q.as_str() == "aa") {
        if i == 0 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(i) = s.iter().filter(|q| q.len() > 1).position(|q| q.as_str() == "bb") {
        if i == 1 {
            r += bit;
        }
    }

    r + n * 0
}
