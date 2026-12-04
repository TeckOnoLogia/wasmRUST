async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = n * 3;
    let k: i32 = n + 1;
    let (a, b) = join!(
        async {
            let mut s: i32 = base + k;
            yield_now().await;
            s = s + 10;
            s
        },
        tick()
    );
    a * 100 + b + n * 0
}
