fn make(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(3);
    v.push(-4);
    v.push(9);
    v
}

fn names() -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(format!("aa"));
    v.push(format!("bbb"));
    v.push(format!("cc"));
    v
}

fn tag(x: i32) -> i32 {
    if x < -2 {
        return 7;
    }
    x
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = make(n);

    let mut s: i32 = 0;
    for x in v.iter().map(|y| *y * 2) {
        s = s + x;
    }

    let mut f: i32 = 0;
    for x in v.iter().filter(|y| **y > n) {
        f = f + *x;
    }

    let mut ch: i32 = 0;
    for x in v.iter().map(|y| *y + 1).filter(|z| *z % 2 == 0) {
        ch = ch + x;
    }

    let mut ch2: i32 = 0;
    for x in v.iter().filter(|y| **y < 0).map(|z| *z * 10) {
        ch2 = ch2 + x;
    }

    let mut rv: i32 = 0;
    for x in v.iter().rev().map(|y| *y) {
        rv = rv + x;
    }

    let mut hit: i32 = 0;
    for x in v.iter().map(|y| {
        if *y < 0 {
            return 100;
        }
        *y
    }) {
        hit = hit + x;
    }

    let mut sel: i32 = 0;
    for x in v.iter().filter(|y| {
        if **y == 3 {
            return true;
        }
        **y < 0
    }) {
        sel = sel + *x;
    }

    let mut ctl: i32 = 0;
    for x in v.iter().map(|y| tag(*y)) {
        if x == n {
            continue;
        }
        if x > 50 {
            break;
        }
        ctl = ctl + x;
    }

    let vs: Vec<String> = names();
    let mut l: i32 = 0;
    for k in vs.iter().map(|s| s.len() as i32) {
        l = l + k;
    }
    let mut m: i32 = 0;
    for k in vs.iter().map(|s| s.len() as i32).filter(|z| *z > 2) {
        m = m + k;
    }

    s * 10000000 + f * 1000000 + ch * 10000 + ch2 * 100 + rv * 10 + hit % 1000 + sel
        + ctl * 0 + l * 0 + m * 0
}
