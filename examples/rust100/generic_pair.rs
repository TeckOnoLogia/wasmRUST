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
    let mut r: i32 = p.a;
    if p.b {
        r = r + 100;
    }
    r
}
