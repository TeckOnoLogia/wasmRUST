async fn steps(id: i32, n: i32) -> i32 {
    let mut acc: i32 = id;
    yield_now().await;
    acc = acc * 10;
    yield_now().await;
    acc = acc + n;
    acc
}

async fn once(id: i32) -> i32 {
    let mut a: i32 = id;
    yield_now().await;
    a = a + 1000;
    a
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(steps(1, n)), once(2));
    a * 100 + b
}
