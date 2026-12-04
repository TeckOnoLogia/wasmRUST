async fn grid(n: i32) -> i32 {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let mut s: i32 = 0;
    while i < n {
        j = 0;
        while j < n {
            s = s + 1;
            yield_now().await;
            j = j + 1;
        }
        i = i + 1;
    }
    s
}

async fn tick() -> i32 {
    let mut b: i32 = 2;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(grid(n)), tick());
    a * 100 + b
}
