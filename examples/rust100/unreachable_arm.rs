enum K {
    A,
    B,
    C,
}

fn tag(k: K) -> i32 {
    match k {
        K::A => 1,
        K::B => 2,
        _ => unreachable!(),
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut k: K = K::C;
    if n > 0 {
        k = K::A;
    }
    if n > 5 {
        k = K::B;
    }
    tag(k) + n
}
