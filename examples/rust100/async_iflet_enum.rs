enum K {
    Zero,
    One(i32),
}

fn maybe_k(n: i32) -> Option<K> {
    if n > 0 { Some(K::One(n)) } else { None }
}

async fn f(n: i32) -> i32 {
    let mut acc: i32 = 0;
    let mut seen: i32 = 0;
    if let Some(k) = maybe_k(n) {
        yield_now().await;
        match k {
            K::Zero => { acc = 11; }
            K::One(v) => { acc = v; }
        }
        seen = 1;
        yield_now().await;
    } else {
        acc = 90;
    }
    acc + seen * 1000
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
