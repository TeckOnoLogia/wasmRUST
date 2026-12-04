#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: &str = include_str!("data/inc_text.txt");
    let b: &[u8] = include_bytes!("data/inc_bin.bin");
    let mut r: i32 = 0;
    if s.len() == 10 {
        r = r + 1;
    }
    if s.starts_with("hallo") {
        r = r + 2;
    }
    if b.len() == 5 {
        r = r + 4;
    }
    if b[0] == 0 && b[1] == 1 && b[2] == 2 {
        r = r + 8;
    }
    if b[3] == 65 && b[4] == 255 {
        r = r + 16;
    }
    r + s.len() as i32 * 100 + b.len() as i32 * 1000 + n * 0
}
