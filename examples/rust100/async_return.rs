async fn f(n: i32) -> i32 {
    let mut acc: i32 = 0;
    if n < 0 { return 111; }
    yield_now().await;
    acc = n * 2;
    if n > 10 {
        acc = acc + 1;
        return acc;
    }
    yield_now().await;
    acc + 5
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
