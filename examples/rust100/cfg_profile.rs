#[cfg(debug_assertions)]
fn pick() -> i32 {
    1
}

#[cfg(not(debug_assertions))]
fn pick() -> i32 {
    2
}

#[cfg(debug_assertions)]
fn prof_bits() -> i32 {
    0
}

#[cfg(not(debug_assertions))]
fn prof_bits() -> i32 {
    3
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if pick() == 2 {
        r += 1;
    }
    if prof_bits() == 3 {
        r += 2;
    }
    if !cfg!(debug_assertions) {
        r += 4;
    }
    if cfg!(debug_assertions) {
        r += 8;
    }
    r + n * 0
}
