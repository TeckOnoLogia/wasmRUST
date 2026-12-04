fn next_val(n: i32, k: i32) -> Option<i32> {
    if k < n { Some(k + 1) } else { None }
}

async fn drain(n: i32) -> i32 {
    let mut k: i32 = 0;
    let mut s: i32 = 0;
    while let Some(x) = next_val(n, k) {
        yield_now().await;
        s = s + x;
        k = k + 1;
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
    let (a, b) = join!(spawn(drain(n)), tick());
    a * 100 + b
}
