use std::future::Future;

async fn make(n: i32) -> i32 {
    n + 1
}

async fn twice(n: i32) -> i32 {
    let a: i32 = make(n).await;
    a * 2
}

fn boxed(n: i32) -> Box<dyn Future<Output = i32>> {
    Box::new(make(n))
}

fn passthrough(n: i32) -> Box<dyn Future<Output = i32>> {
    Box::new(twice(n))
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = block_on(make(n));
    let b: i32 = block_on(twice(n));
    let p = boxed(n);
    let q = passthrough(n);
    a * 100 + b
}
