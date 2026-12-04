#[derive(PartialEq)]
enum E {
    A,
    B,
}

fn maybe_e(n: i32) -> Option<E> {
    if n > 0 { Some(E::B) } else { None }
}

async fn f(n: i32) -> i32 {
    let mut acc: i32 = 0;
    if let Some(k) = maybe_e(n) {
        yield_now().await;
        if k == E::B { acc = 2; } else { acc = 3; }
    } else {
        acc = 7;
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
