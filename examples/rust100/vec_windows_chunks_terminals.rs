#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let v: Vec<i32> = vec![1, 2, 3, 4, 5];
    if v.windows(3).count() as i32 == 3 {
        r += bit;
    }
    bit = bit * 2;
    if v.windows(6).count() as i32 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let e: Vec<i32> = Vec::new();
    if e.windows(2).count() as i32 == 0 {
        r += bit;
    }
    bit = bit * 2;
    if v.chunks(2).count() as i32 == 3 {
        r += bit;
    }
    bit = bit * 2;
    if e.chunks(2).count() as i32 == 0 {
        r += bit;
    }
    bit = bit * 2;
    if v.windows(3).any(|w| w[0] == 3) {
        r += bit;
    }
    bit = bit * 2;
    if v.windows(3).all(|w| w.len() == 3) {
        r += bit;
    }
    bit = bit * 2;
    if v.chunks(3).any(|c| c.len() == 2) {
        r += bit;
    }
    bit = bit * 2;
    if v.chunks(2).all(|c| c.len() <= 2) {
        r += bit;
    }
    bit = bit * 2;
    if !e.windows(2).any(|w| w.len() > 0) && e.chunks(2).all(|c| c.len() > 0) {
        r += bit;
    }
    r + n * 0
}
