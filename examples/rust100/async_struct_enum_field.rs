#[derive(PartialEq)]
enum Kind {
    A,
    B,
}

struct S {
    k: Kind,
    v: i32,
}

fn maybe_s(n: i32) -> Option<S> {
    if n > 0 { Some(S { k: Kind::B, v: n }) } else { None }
}

async fn f(n: i32) -> i32 {
    let mut acc: i32 = 0;
    if let Some(s) = maybe_s(n) {
        yield_now().await;
        if s.k == Kind::B {
            acc = s.v;
        } else {
            acc = 50;
        }
        yield_now().await;
        acc = acc + 1;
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
