async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(
        async {
            let mut i: i32 = 0;
            let mut s: i32 = 0;
            while i < 3 {
                s = s + i;
                yield_now().await;
                i = i + 1;
            }
            s
        },
        tick()
    );
    a * 100 + b + n * 0
}
