const K: usize = 2;

fn total(a: [i32; K + 1]) -> i32 {
    a.len() as i32 + a[0] + a[K]
}

fn wrap(n: i32) -> [i32; K * 2] {
    [n, n + 1, n + 2, n + 3]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; K + 1] = [n, 1, 2];
    let b: [i32; K * 2] = wrap(n);
    total(a) * 100 + b[0] + b[3]
}
