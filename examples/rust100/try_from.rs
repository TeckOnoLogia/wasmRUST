fn try_i32(big: i64) -> i32 {
    i32::try_from(big).unwrap_or(-1)
}

fn try_i64(n: i32) -> i64 {
    i64::try_from(n).unwrap_or(-3)
}

fn okv(big: i64) -> i32 {
    let mut r: i32 = 7;
    if let Ok(x) = i32::try_from(big) {
        r = x;
    }
    r
}

fn errb(big: i64) -> i32 {
    if i32::try_from(big).is_err() {
        1
    } else {
        0
    }
}

fn okb(n: i32) -> i32 {
    if i32::try_from(n as i64).is_ok() {
        1
    } else {
        0
    }
}

fn oklet(n: i32) -> i32 {
    let mut r: i32 = -5;
    if let Ok(x) = i32::try_from(n as i64) {
        r = x;
    }
    r
}

fn unwrapped(n: i32) -> i32 {
    let x: i32 = i32::try_from(n as i64).unwrap();
    let y: i64 = i64::try_from(x).expect("i32 passt");
    y as i32
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let big: i64 = (n as i64) * 1000000000i64;
    let a: i32 = try_i32(big);
    let b: i32 = try_i64(n) as i32;
    let c: i32 = okv(big);
    let d: i32 = errb(big);
    let e: i32 = okb(n);
    let f: i32 = try_i32(n as i64);
    let g: i32 = oklet(n);
    let h: i32 = unwrapped(n);
    let mut r: i32 = 0;
    if let Ok(x) = i32::try_from(big) {
        r = r + x;
    } else {
        r = r + 1;
    }
    if let Err(_e) = i32::try_from(big) {
        r = r + 2;
    }
    if i64::try_from(n).is_ok() {
        r = r + 4;
    }
    if i32::try_from(n as i64).is_err() {
        r = r + 8;
    }
    a + b * 10 + c * 100 + d * 1000 + e * 10000 + f * 100000 + g * 1000000 + h * 10000000 + r * 0 + n * 0
}
