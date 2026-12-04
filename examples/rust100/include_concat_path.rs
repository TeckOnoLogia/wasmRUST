include!(concat!("data/inc", "_code.rs"));

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: &str = include_str!(concat!("data/inc_", "text.txt"));
    let b: &[u8] = include_bytes!(concat!("data/inc_", "bin.bin"));
    let a: i32 = inc_add(n, 4);
    a * 1000 + s.len() as i32 * 10 + b.len() as i32 + INC_K * 100000
}
