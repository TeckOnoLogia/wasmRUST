async fn counter(n: i32) -> i32 {
    let mut i: i32 = 0;
    let mut acc: i32 = 0;
    while i < n {
        acc = acc + i * i;
        yield_now().await;
        i = i + 1;
    }
    acc
}

async fn fixed() -> i32 {
    let mut a: i32 = 7;
    yield_now().await;
    a = a * 3;
    a
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(counter(n)), fixed());
    a * 100 + b
}
