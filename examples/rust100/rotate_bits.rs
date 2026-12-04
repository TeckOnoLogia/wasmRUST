#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = -2147483647;
    let one: i32 = 1;
    let m: i32 = -1;
    let h: i32 = 65536;
    let b: i64 = 4294967296;
    let neg: i64 = -9223372036854775807;
    let ones: i64 = -1;
    let mut r: i32 = 0;
    if a.rotate_left(1) == 3 {
        r = r + 1;
    }
    if a.rotate_left(4) == 24 {
        r = r + 2;
    }
    if a.rotate_left(32) == a {
        r = r + 4;
    }
    if a.rotate_left(33) == 3 {
        r = r + 8;
    }
    if a.rotate_right(1) == -1073741824 {
        r = r + 16;
    }
    if a.rotate_right(4) == 402653184 {
        r = r + 32;
    }
    if a.rotate_right(32) == a {
        r = r + 64;
    }
    if h.rotate_left(8) == 16777216 {
        r = r + 128;
    }
    if a.reverse_bits() == a {
        r = r + 256;
    }
    if one.reverse_bits() == -2147483647 - 1 {
        r = r + 512;
    }
    if m.reverse_bits() == -1 {
        r = r + 1024;
    }
    if b.rotate_left(1) == 8589934592 {
        r = r + 2048;
    }
    if b.rotate_right(1) == 2147483648 {
        r = r + 4096;
    }
    if b.rotate_left(64) == b {
        r = r + 8192;
    }
    if neg.reverse_bits() == neg {
        r = r + 16384;
    }
    if ones.reverse_bits() == -1 {
        r = r + 32768;
    }
    r + n * 0
}
