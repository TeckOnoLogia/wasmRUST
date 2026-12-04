struct Pair<A, B> {
    a: A,
    b: B,
}

fn zip<A, B>(x: A, y: B) -> Pair<A, B> {
    Pair { a: x, b: y }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = zip(n * 2, n < 5);
    let q = zip(1.5, 7i64);
    let mut r: i32 = p.a + q.a as i32 + q.b as i32;
    if p.b {
        r = r + 100;
    }
    r
}
