#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: i32 = n * 3 + 5;
    let z: i32 = 0;
    let a: u32 = 0xF0F0;
    let c: i32 = -1;
    let d: i32 = 0x100;
    let big: i64 = 4294967296;
    let m: i64 = -1;
    let t: i64 = 4096;
    let mut r: i32 = 0;
    if x.wrapping_add(7) == x + 7 {
        r = r + 1;
    }
    if x.wrapping_sub(2) == x - 2 {
        r = r + 2;
    }
    if x.wrapping_mul(3) == x * 3 {
        r = r + 4;
    }
    if z.wrapping_neg() == 0 {
        r = r + 8;
    }
    if a.count_ones() == 8 {
        r = r + 16;
    }
    if z.count_ones() == 0 {
        r = r + 32;
    }
    if c.count_ones() == 32 {
        r = r + 64;
    }
    if a.leading_zeros() == 16 {
        r = r + 128;
    }
    if z.leading_zeros() == 32 {
        r = r + 256;
    }
    if c.leading_zeros() == 0 {
        r = r + 512;
    }
    if d.trailing_zeros() == 8 {
        r = r + 1024;
    }
    if z.trailing_zeros() == 32 {
        r = r + 2048;
    }
    if big.count_ones() == 1 {
        r = r + 4096;
    }
    if m.count_ones() == 64 {
        r = r + 8192;
    }
    if m.leading_zeros() == 0 {
        r = r + 16384;
    }
    if t.trailing_zeros() == 12 {
        r = r + 32768;
    }
    r + n * 0
}
