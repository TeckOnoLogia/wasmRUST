fn pick(x: Option<i32>) -> Result<i32, i32> {
    let v: i32 = x.filter(|v| *v > 3).ok_or_else(|| 7)?;
    Ok(v)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let x: Option<i32> = Some(5);
    let y: Option<i32> = x.filter(|v| *v > 3);
    if let Some(a) = y {
        if a == 5 {
            r += bit;
        }
    }
    bit = bit * 2;

    let z: Option<i32> = x.filter(|v| *v > 9);
    if let Some(_a) = z {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    if x.filter(|v| *v > 3).is_some() {
        r += bit;
    }
    bit = bit * 2;
    if x.filter(|v| *v > 9).is_none() {
        r += bit;
    }
    bit = bit * 2;
    if x.filter(|v| *v > 3).unwrap_or(0) == 5 {
        r += bit;
    }
    bit = bit * 2;

    let lim: i32 = 3 + n * 0;
    if x.filter(|v| *v > lim).is_some() {
        r += bit;
    }
    bit = bit * 2;

    let xi: Option<i64> = Some(7);
    let yi: Option<i64> = xi.filter(|v| *v > 3);
    if let Some(a) = yi {
        if a == 7 {
            r += bit;
        }
    }
    bit = bit * 2;

    let e: Option<i32> = None;
    if e.filter(|v| *v > 0).is_none() {
        r += bit;
    }
    bit = bit * 2;

    if let Ok(v) = pick(x) {
        if v == 5 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Err(e2) = pick(Some(1)) {
        if e2 == 7 {
            r += bit;
        }
    }

    r + n * 0
}
