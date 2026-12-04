enum K {
    A,
    #[cfg(test)]
    B,
    C,
}

fn pick(k: K) -> i32 {
    match k {
        #[cfg(test)]
        K::B => 9,
        K::A => 1,
        K::C => 3,
    }
}

fn num(n: i32) -> i32 {
    match n {
        #[cfg(test)]
        1 => 11,
        0 => 10,
        _ => 12,
    }
}

fn word(s: &str) -> i32 {
    match s {
        #[cfg(test)]
        "b" => 200,
        "a" => 100,
        _ => 300,
    }
}

fn flag(b: bool) -> i32 {
    match b {
        #[cfg(not(test))]
        false => 2,
        #[cfg(test)]
        false => 9,
        true => 1,
    }
}

fn extra(n: i32) -> i32 {
    match n {
        5 => 50,
        #[cfg_attr(not(test), cfg(not(test)))]
        6 => 60,
        #[cfg_attr(test, cfg(test))]
        7 => 70,
        _ => 0,
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let k: K = K::A;
    let k2: K = K::C;
    let s: String = "a".to_string();
    let s2: String = "b".to_string();
    let mut r: i32 = 0;
    if pick(k) == 1 {
        r = r + 1;
    }
    if pick(k2) == 3 {
        r = r + 2;
    }
    if num(0) == 10 {
        r = r + 4;
    }
    if num(1) == 12 {
        r = r + 8;
    }
    if word(&s) == 100 {
        r = r + 16;
    }
    if word(&s2) == 300 {
        r = r + 32;
    }
    if flag(true) == 1 {
        r = r + 64;
    }
    if flag(false) == 2 {
        r = r + 128;
    }
    if extra(5) == 50 {
        r = r + 256;
    }
    if extra(6) == 60 {
        r = r + 512;
    }
    if extra(7) == 0 {
        r = r + 1024;
    }
    r + n * 0
}
