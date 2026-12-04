struct Bag {
    xs: Vec<i32>,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let v: Vec<i32> = vec![10, 20, 30];
    if let Some(x) = v.iter().find(|x| **x == 20) {
        if *x == 20 {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(y) = v.iter().find(|y| **y == 99) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let same: Vec<i32> = vec![5, 5, 6];
    if let Some(z) = same.iter().find(|z| **z == 5) {
        if *z == 5 {
            r += bit;
        }
    }
    bit = bit * 2;

    let s: Vec<String> = vec![String::from("aa"), String::from("bbb")];
    if let Some(t) = s.iter().find(|t| t.len() > 2) {
        if t.len() == 3 {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(u) = s.iter().find(|u| u.len() > 9) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let big: Vec<i64> = vec![9000000000, 9000000001];
    if let Some(q) = big.iter().find(|q| **q == 9000000001) {
        if *q == 9000000001 {
            r += bit;
        }
    }
    bit = bit * 2;

    let f: Vec<f64> = vec![1.5, 2.5];
    if let Some(w) = f.iter().find(|w| **w == 2.5) {
        if *w == 2.5 {
            r += bit;
        }
    }
    bit = bit * 2;

    let bag: Bag = Bag { xs: vec![7, 8] };
    if let Some(b) = bag.xs.iter().find(|b| **b == 8) {
        if *b == 8 {
            r += bit;
        }
    }

    r + n * 0
}
