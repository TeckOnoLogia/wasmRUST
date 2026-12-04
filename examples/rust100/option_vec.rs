fn make_v(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v
}

fn make_s(n: i32) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(format!("a{}", n));
    v
}

fn maybe_v(n: i32) -> Option<Vec<i32>> {
    if n > 0 {
        Some(make_v(n))
    } else {
        None
    }
}

fn maybe_s(n: i32) -> Option<Vec<String>> {
    if n > 0 {
        Some(make_s(n))
    } else {
        None
    }
}

fn take_ov(o: Option<Vec<i32>>) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = o {
        r = v.len() as i32;
    }
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = maybe_v(n) {
        r = v.len() as i32 * 10 + v[0] + v[1];
    } else {
        r = 99;
    }
    let mut q: i32 = 0;
    if let Some(s) = maybe_s(n) {
        let f: String = s[0].clone();
        q = s.len() as i32 * 100 + f.len() as i32;
    }
    let none_v: Option<Vec<i32>> = None;
    let mut p: i32 = 0;
    if let Some(w) = none_v {
        p = 1000;
    } else {
        p = 7;
    }
    r + q + p + take_ov(Some(make_v(n)))
}
