#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let max: i32 = 2147483647;
    let min: i32 = -2147483647 - 1;
    let min5: i32 = -2147483647 - 1 + 5;
    let max64: i64 = 9223372036854775807;
    let min64: i64 = -9223372036854775807 - 1;
    let a: i32 = -7;
    let b: i32 = 7;
    let z: i32 = 0;
    let a64: i64 = -9;
    let mut r: i32 = 0;
    if max.saturating_add(1) == max {
        r = r + 1;
    }
    if max.saturating_add(0) == max {
        r = r + 2;
    }
    if b.saturating_add(a) == 0 {
        r = r + 4;
    }
    if max.saturating_add(-1) == 2147483646 {
        r = r + 8;
    }
    if min.saturating_add(-1) == min {
        r = r + 16;
    }
    if min5.saturating_add(-10) == min {
        r = r + 32;
    }
    if b.saturating_sub(a) == 14 {
        r = r + 64;
    }
    if max.saturating_sub(-5) == max {
        r = r + 128;
    }
    if min.saturating_sub(1) == min {
        r = r + 256;
    }
    if min.saturating_sub(-1) == min + 1 {
        r = r + 512;
    }
    if z.saturating_sub(1) == -1 {
        r = r + 1024;
    }
    if a.unsigned_abs() == 7 {
        r = r + 2048;
    }
    if b.unsigned_abs() == 7 {
        r = r + 4096;
    }
    if z.unsigned_abs() == 0 {
        r = r + 8192;
    }
    if a64.unsigned_abs() == 9 {
        r = r + 16384;
    }
    if max64.saturating_add(10) == max64 {
        r = r + 32768;
    }
    if max.saturating_mul(2) == max {
        r = r + 65536;
    }
    if min.saturating_mul(-1) == max {
        r = r + 131072;
    }
    if a.saturating_mul(min) == max {
        r = r + 262144;
    }
    if max.saturating_mul(1) == max {
        r = r + 524288;
    }
    if min.saturating_mul(2) == min {
        r = r + 1048576;
    }
    if b.saturating_mul(4) == 28 {
        r = r + 2097152;
    }
    if a.saturating_mul(4) == -28 {
        r = r + 4194304;
    }
    if z.saturating_mul(min) == 0 {
        r = r + 8388608;
    }
    if max64.saturating_mul(2) == max64 {
        r = r + 16777216;
    }
    if min64.saturating_mul(-1) == max64 {
        r = r + 33554432;
    }
    r + n * 0
}
