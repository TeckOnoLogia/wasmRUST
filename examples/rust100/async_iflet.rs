fn maybe(n: i32) -> Option<i32> {
    if n > 0 { Some(n * 2) } else { None }
}

async fn opt(n: i32) -> i32 {
    let mut s: i32 = 0;
    if let Some(x) = maybe(n) {
        s = x;
        yield_now().await;
        s = s + 1;
    } else {
        s = 7;
        yield_now().await;
        s = s + 2;
    }
    s
}

async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(opt(n)), tick());
    a * 100 + b
}
