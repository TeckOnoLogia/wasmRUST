async fn sel(n: i32) -> i32 {
    let mut a: i32 = 0;
    if n > 0 {
        a = 1;
        yield_now().await;
        a = a + 10;
    } else {
        a = 2;
        yield_now().await;
        a = a + 20;
    }
    a
}

async fn tick() -> i32 {
    let mut b: i32 = 5;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (x, y) = join!(spawn(sel(n)), tick());
    x * 100 + y
}
