use std::mem;
use std::mem::size_of;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if std::mem::size_of::<i32>() == 4 {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::size_of::<i64>() == 8 {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::size_of::<f32>() == 4 {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::size_of::<f64>() == 8 {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::size_of::<bool>() == 1 {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::align_of::<i32>() == 4 {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::align_of::<i64>() == 8 {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::align_of::<f64>() == 8 {
        r += bit;
    }
    bit = bit * 2;
    if mem::size_of::<i32>() == 4 {
        r += bit;
    }
    bit = bit * 2;
    if core::mem::align_of::<bool>() == 1 {
        r += bit;
    }
    bit = bit * 2;
    if size_of::<i64>() == 8 {
        r += bit;
    }
    r + n * 0
}
