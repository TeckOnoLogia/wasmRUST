#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let max: i32 = 2147483647;
    let min: i32 = -2147483647 - 1;
    let three: i32 = 3;
    let mthree: i32 = -3;
    let max64: i64 = 9223372036854775807;
    let min64: i64 = -9223372036854775807 - 1;
    let mut r: i32 = 0;
    if let Some(v) = three.checked_add(4) {
        if v == 7 {
            r = r + 1;
        }
    }
    if three.checked_add(-4).is_some() {
        r = r + 2;
    }
    if let Some(v) = max.checked_add(1) {
        r = r + 4;
    } else {
        r = r + 8;
    }
    if max.checked_add(1).is_none() {
        r = r + 16;
    }
    if let Some(v) = min.checked_sub(1) {
        r = r + 32;
    } else {
        r = r + 64;
    }
    if min.checked_sub(1).is_none() {
        r = r + 128;
    }
    if max.checked_add(0).unwrap_or(-1) == max {
        r = r + 256;
    }
    if max.checked_add(1).unwrap_or(-1) == -1 {
        r = r + 512;
    }
    if let Some(v) = min64.checked_add(-1) {
        r = r + 1024;
    } else {
        r = r + 2048;
    }
    if min64.checked_sub(1).is_none() {
        r = r + 4096;
    }
    if let Some(v) = mthree.checked_sub(-4) {
        if v == 1 {
            r = r + 8192;
        }
    }
    if max64.checked_add(1).is_none() {
        r = r + 16384;
    }
    if let Some(v) = three.checked_mul(4) {
        if v == 12 {
            r = r + 32768;
        }
    }
    if max.checked_mul(2).is_none() {
        r = r + 65536;
    }
    if min.checked_mul(-1).is_none() {
        r = r + 131072;
    }
    if mthree.checked_mul(min).is_none() {
        r = r + 262144;
    }
    if max.checked_mul(1).unwrap_or(-1) == max {
        r = r + 524288;
    }
    if three.checked_mul(0).unwrap_or(-1) == 0 {
        r = r + 1048576;
    }
    if max64.checked_mul(2).is_none() {
        r = r + 2097152;
    }
    if min64.checked_mul(-1).is_none() {
        r = r + 4194304;
    }
    if let Some(v) = three.checked_neg() {
        if v == -3 {
            r = r + 8388608;
        }
    }
    if min.checked_neg().is_none() {
        r = r + 16777216;
    }
    if mthree.checked_abs().unwrap_or(0) == 3 {
        r = r + 33554432;
    }
    if min.checked_abs().is_none() {
        r = r + 67108864;
    }
    if max.checked_div(2).unwrap_or(-1) == 1073741823 {
        r = r + 134217728;
    }
    if three.checked_div(0).is_none() {
        r = r + 268435456;
    }
    if min.checked_div(-1).is_none() {
        r = r + 536870912;
    }
    if three.checked_rem(2).unwrap_or(-1) == 1 {
        r = r + 1;
    }
    if min.checked_rem(-1).is_none() {
        r = r + 2;
    }
    if three.checked_rem(0).is_none() {
        r = r + 4;
    }
    r + n * 0
}
