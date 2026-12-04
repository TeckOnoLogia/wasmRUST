fn maybe_s(n: i32) -> Option<String> {
    if n > 0 { Some(String::from("abcd")) } else { None }
}

async fn f(n: i32) -> i32 {
    let mut acc: i32 = 0;
    if let Some(s) = maybe_s(n) {
        yield_now().await;
        acc = s.len() as i32;
    } else {
        acc = 99;
    }
    acc
}

async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(f(n)), tick());
    a * 100 + b
}
