struct MyErr {
    msg: String,
}

impl From<i32> for MyErr {
    fn from(code: i32) -> MyErr {
        MyErr { msg: format!("fehler {}", code) }
    }
}

fn inner(x: i32) -> Result<i32, i32> {
    if x < 0 {
        return Err(0 - x);
    }
    Ok(x * 2)
}

fn outer(x: i32) -> Result<i32, MyErr> {
    let v: i32 = inner(x)?;
    Ok(v + 1)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Ok(v) = outer(n) {
        r = v;
    }
    if let Err(e) = outer(n) {
        r = 0 - e.msg.len() as i32;
    }
    r
}
