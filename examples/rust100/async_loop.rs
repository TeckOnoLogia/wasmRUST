async fn countdown(n: i32) -> i32 {
    let mut i: i32 = n;
    let mut steps: i32 = 0;
    loop {
        if i <= 0 { break; }
        steps = steps + 1;
        yield_now().await;
        i = i - 1;
    }
    steps
}

async fn tick() -> i32 {
    let mut b: i32 = 2;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(countdown(n)), tick());
    a * 100 + b
}
