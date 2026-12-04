struct S {
    x: i32,
    y: i32,
}

fn maybe_s(n: i32) -> Option<S> {
    if n > 0 { Some(S { x: n, y: n + 1 }) } else { None }
}

async fn f(n: i32) -> i32 {
    let mut acc: i32 = 0;
    if let Some(v) = maybe_s(n) {
        yield_now().await;
        acc = v.x + v.y;
        yield_now().await;
        acc = acc + 1;
    } else {
        acc = 99;
    }
    acc
}

async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(f(n)), tick());
    a * 100 + b
}
