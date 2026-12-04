#[cfg(all())]
fn k1() -> i32 {
    1
}

#[cfg(not(all(unix)))]
fn k2() -> i32 {
    2
}

#[cfg(all(target_arch = "wasm32", any(unix, target_os = "unknown")))]
fn k3() -> i32 {
    4
}

#[cfg(any(target_arch = "x86", target_arch = "wasm32"))]
fn k4() -> i32 {
    8
}

#[cfg(not(any(unix, windows, target_arch = "x86")))]
fn k5() -> i32 {
    16
}

#[cfg(all(target_pointer_width = "32", target_endian = "little"))]
fn k6() -> i32 {
    32
}

#[cfg(not(test))]
fn nt() -> i32 {
    1000
}

#[cfg(all(not(test), not(debug_assertions)))]
fn na() -> i32 {
    2000
}

#[cfg(not(any(unix, windows)))]
fn nuw() -> i32 {
    4000
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if k1() == 1 {
        r += bit;
    }
    bit = bit * 2;
    if k2() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if k3() == 4 {
        r += bit;
    }
    bit = bit * 2;
    if k4() == 8 {
        r += bit;
    }
    bit = bit * 2;
    if k5() == 16 {
        r += bit;
    }
    bit = bit * 2;
    if k6() == 32 {
        r += bit;
    }
    bit = bit * 2;
    if k1() + k2() + k3() + k4() + k5() + k6() == 63 {
        r += bit;
    }
    bit = bit * 2;
    if nt() == 1000 {
        r += bit;
    }
    bit = bit * 2;
    if na() == 2000 {
        r += bit;
    }
    bit = bit * 2;
    if nuw() == 4000 {
        r += bit;
    }
    r + n * 0
}
