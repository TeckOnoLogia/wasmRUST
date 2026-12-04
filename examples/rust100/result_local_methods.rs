fn f(n: i32) -> Result<i32, i32> {
    if n < 0 {
        return Err(1);
    }
    Ok(n)
}

fn g(n: i32) -> Result<i64, i32> {
    if n < 0 {
        return Err(2);
    }
    Ok((n as i64) * 3)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let res = f(n);
    let mut r: i32 = 0;
    if res.is_ok() {
        r += 1;
    }
    if res.is_err() {
        r += 2;
    }
    let v: i32 = res.unwrap_or(7);
    r += v % 100;
    let mut okv: i32 = 0;
    if res.is_ok() {
        okv = res.unwrap();
    }
    let res2 = g(n);
    let mut r2: i32 = 0;
    if res2.is_ok() {
        r2 += 5;
    }
    let w: i64 = res2.unwrap_or(-9);
    r2 += (w % 1000) as i32;
    r + r2 + okv % 3 + n * 0
}
