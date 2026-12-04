#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: f64 = 8.0;
    let b: f64 = 27.0;
    let c: f64 = 1000.0;
    let d: f64 = 0.125;
    let e: f64 = 3.375;
    let f: f64 = -27.0;
    let g: f64 = 0.0;
    let h: f32 = 64.0f32;
    let i: f64 = 15.625;
    let j: f64 = 0.015625;
    let k: f64 = -8.0;
    let big: f64 = 1.0e18;
    let m: f64 = -0.0;
    let two: f64 = 2.0;
    let v: f64 = two.cbrt();
    let mut r: i32 = 0;
    if a.cbrt() == 2.0 {
        r = r + 1;
    }
    if b.cbrt() == 3.0 {
        r = r + 2;
    }
    if c.cbrt() == 10.0 {
        r = r + 4;
    }
    if d.cbrt() == 0.5 {
        r = r + 8;
    }
    if e.cbrt() == 1.5 {
        r = r + 16;
    }
    if f.cbrt() == -3.0 {
        r = r + 32;
    }
    if g.cbrt() == 0.0 {
        r = r + 64;
    }
    if h.cbrt() == 4.0f32 {
        r = r + 128;
    }
    if i.cbrt() == 2.5 {
        r = r + 256;
    }
    if j.cbrt() == 0.25 {
        r = r + 512;
    }
    if k.cbrt() == -2.0 {
        r = r + 1024;
    }
    if big.cbrt() == 1.0e6 {
        r = r + 2048;
    }
    if m.cbrt() == 0.0 {
        r = r + 4096;
    }
    if v == 1.2599210498948732 {
        r = r + 8192;
    }
    r + (c.cbrt() as i32) * 1000 + n * 0
}
