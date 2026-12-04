async fn total(n: i32) -> i32 {
    let mut acc: i32 = 0;
    for i in 0..n {
        acc = acc + i;
        yield_now().await;
    }
    acc
}

async fn tick() -> i32 {
    let mut a: i32 = 5;
    yield_now().await;
    a = a + 1;
    a
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(total(n)), tick());
    a * 10 + b
}
