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
    let res: Result<i32, i32> = f(n);
    let mut r: i32 = 0;
    if res.is_ok() {
        r += 1;
    }
    let v: i32 = res.unwrap_or(7);
    r += v % 100;
    let m: i32 = match f(n) {
        Ok(v) if v > 10 => 1,
        Ok(v) => v * 2,
        Err(e) => e + 1,
    };
    let w: i64 = match g(n) {
        Ok(x) => x,
        Err(e) => -(e as i64),
    };
    let b: i32 = match g(n) {
        Ok(_) => 10,
        _ => 20,
    };
    let mut r2: i32 = 0;
    if res.is_err() {
        r2 += 5;
    }
    r + m + b + (w % 1000) as i32 + r2 + n * 0
}
