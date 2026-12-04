async fn inc(x: i32) -> i32 {
    x + 1
}

async fn twice(x: i32) -> i32 {
    x * 2
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = block_on(async { n * 2 });
    let b: i32 = block_on(async move { inc(n).await + 1 });
    let c: i32 = block_on(async { inc(n).await + 3 });
    let d: i32 = block_on(async { twice(n).await + inc(n).await });
    let e: i32 = block_on(async {
        let x: i32 = inc(n).await;
        let y: i32 = x * 2;
        y + x
    });
    let f: i32 = block_on(async move {
        let mut s: i32 = 0;
        let mut i: i32 = 0;
        while i < n {
            s = s + i;
            i = i + 1;
        }
        s
    });
    block_on(async {});
    block_on(async move {});
    a + b + c + d + e + f
}
