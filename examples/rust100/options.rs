fn div(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        return None;
    }
    Some(a / b)
}

fn sum(v: Vec<i32>) -> i32 {
    let mut s: i32 = 0;
    let mut i: usize = 0;
    while i < v.len() {
        if let Some(x) = div(v[i], 2) {
            s += x;
        }
        i += 1;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < n {
        v.push(i * 3);
        i += 1;
    }
    let count: i32 = v.len() as i32;
    sum(v) + count
}
