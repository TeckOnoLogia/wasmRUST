fn sum4(a: [i32; 4]) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    while i < 4 {
        s = s + a[i as usize];
        i = i + 1;
    }
    s
}

fn scale(a: &[i32; 3], k: i32) -> i32 {
    a[0] * k + a[1] * k + a[2] * k
}

fn pair(n: i32) -> [i64; 2] {
    [n as i64, n as i64 + 1]
}

fn weights() -> [f64; 2] {
    [1.5, 2.5]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 4] = [n, n + 1, n + 2, n + 3];
    let mut r: i32 = sum4(a);
    let b: [i32; 3] = [n, n + 1, n + 2];
    r = r + scale(&b, 2);
    let p: [i64; 2] = pair(n);
    r = r + (p[0] + p[1]) as i32;
    let w: [f64; 2] = weights();
    let s: f64 = w[0] + w[1];
    r + s as i32
}
