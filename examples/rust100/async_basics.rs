async fn double(x: i32) -> i32 {
    x * 2
}

async fn add(a: i32, b: i32) -> i32 {
    let x: i32 = double(a).await;
    let y: i32 = double(b).await;
    x + y
}

async fn chain(n: i32) -> i32 {
    let a: i32 = add(n, 3).await;
    let b: i32 = double(a).await;
    a + b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: i32 = block_on(chain(n));
    v + 1
}
