struct EA {
    c: i32,
}

struct EB {
    c: i32,
}

impl From<EA> for EB {
    fn from(e: EA) -> EB {
        EB { c: e.c + 1 }
    }
}

fn f(n: i32) -> Result<i32, EA> {
    if n < 0 {
        return Err(EA { c: -n });
    }
    Ok(n)
}

fn g(n: i32) -> Result<i32, EB> {
    let v: i32 = f(n)?;
    Ok(v * 2)
}

fn text(n: i32) -> Result<String, i32> {
    if n < 0 {
        return Err(1);
    }
    Ok(String::from("ab"))
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let res = g(n);
    if let Ok(v) = res {
        r += v;
    }
    if let Err(e) = res {
        r -= e.c;
    }
    let t: Result<String, i32> = text(n);
    if t.is_ok() {
        r += 1;
    }
    if t.is_err() {
        r += 2;
    }
    let res2: Result<i32, EB> = g(n);
    match res2 {
        Ok(v) if v > 10 => {
            r += 100;
        }
        Ok(v) => {
            r += v;
        }
        Err(e) => {
            r -= e.c;
        }
    }
    r - n * 0
}
