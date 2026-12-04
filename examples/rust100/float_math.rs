#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let four: f64 = 16.0;
    if four.sqrt() == 4.0 {
        r = r + 1;
    }
    let pos: f64 = 2.5;
    if pos.floor() == 2.0 {
        r = r + 2;
    }
    if pos.ceil() == 3.0 {
        r = r + 4;
    }
    if pos.trunc() == 2.0 {
        r = r + 8;
    }
    if pos.round() == 3.0 {
        r = r + 16;
    }
    let neg: f64 = -2.5;
    if neg.floor() == -3.0 {
        r = r + 32;
    }
    if neg.ceil() == -2.0 {
        r = r + 64;
    }
    if neg.trunc() == -2.0 {
        r = r + 128;
    }
    if neg.round() == -3.0 {
        r = r + 256;
    }
    let third: f64 = 1.0 / 3.0;
    if third.recip() == 3.0 {
        r = r + 512;
    }
    let sq2: f64 = 2.0;
    if sq2.sqrt() == 1.4142135623730951 {
        r = r + 1024;
    }
    let p: f64 = 1.5;
    if p.powi(3) == 3.375 {
        r = r + 2048;
    }
    if p.powi(-2) == 0.4444444444444444 {
        r = r + 4096;
    }
    let f32v: f32 = 2.25f32;
    let fs: f32 = f32v.sqrt();
    if fs == 1.5f32 {
        r = r + 8192;
    }
    let fneg: f32 = -1.75f32;
    if fneg.round() == -2.0f32 {
        r = r + 16384;
    }
    let xx: f64 = n as f64 / 4.0;
    r + (xx.sqrt().floor() as i32) + (xx.ceil() as i32) + (xx.round() as i32) * 100
}
