enum E {
    A(i32),
    B(i32),
    C,
}

fn get(e: E) -> i32 {
    match e {
        E::A(v) => v,
        E::B(v) => v * 2,
        _ => return -1,
    }
}

fn opt(o: Option<i32>) -> i32 {
    match o {
        Some(v) => v,
        None => return 7,
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut e: E = E::C;
    if n > 0 {
        e = E::A(n);
    }
    if n > 5 {
        e = E::B(n);
    }
    let mut o: Option<i32> = None;
    if n > 2 {
        o = Some(n);
    }
    get(e) + opt(o)
}
