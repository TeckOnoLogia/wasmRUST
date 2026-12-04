fn maybe_v(n: i32) -> Option<Vec<i32>> {
    if n > 0 {
        let mut v: Vec<i32> = Vec::new();
        v.push(n);
        v.push(n + 1);
        Some(v)
    } else {
        None
    }
}

fn maybe_sum(n: i32) -> Option<i32> {
    if n > 0 {
        let mut s: i32 = 0;
        let mut i: i32 = 0;
        while i < n {
            s = s + i;
            i = i + 1;
        }
        s = s * 10;
        Some(s)
    } else {
        None
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = maybe_v(n) {
        r = v.len() as i32 * 10 + v[0] + v[1];
    } else {
        r = 99;
    }
    let mut s: i32 = 0;
    if let Some(a) = maybe_sum(n) {
        s = a;
    }
    r + s
}
