#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: f64 = 1.5 + n as f64;
    let b: u64 = x.to_bits();
    let y: f64 = f64::from_bits(b);
    let f: f32 = 2.5f32;
    let fb: u32 = f.to_bits();
    let g: f32 = f32::from_bits(fb);
    let mut r: i32 = 0;
    if y == x { r = r + 1; }
    if g == f { r = r + 2; }
    if (1.0f64).to_bits() == 4607182418800017408 { r = r + 4; }
    if f64::from_bits(0x4000000000000000) == 2.0 { r = r + 8; }
    if f32::from_bits(0x40400000) == 3.0f32 { r = r + 16; }
    if (x * 2.0).to_bits() == (x + x).to_bits() { r = r + 32; }
    let big: u64 = f64::to_bits(1.0);
    let fbig: u32 = f32::to_bits(3.0);
    if big == 4607182418800017408 { r = r + 64; }
    if fbig == 1077936128 { r = r + 128; }
    r + n * 0
}
