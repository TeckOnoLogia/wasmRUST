#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let two: f64 = 2.0;
    let half: f64 = 0.5;
    let x: f64 = 1.5;
    let y: f64 = 2.5;
    let m: f64 = -2.0;
    let a: f64 = two.powf(10.0);
    let b: f64 = two.powf(-3.0);
    let c: f64 = half.powf(4.0);
    let d: f64 = x.powf(3.0);
    let e: f64 = y.powf(2.0);
    let f: f64 = m.powf(3.0);
    let g: f64 = two.powf(0.0);
    let h: f32 = 2.0f32;
    let hh: f32 = h.powf(5.0);
    let mut r: i32 = 0;
    if a == 1024.0 {
        r = r + 1;
    }
    if b == 0.125 {
        r = r + 2;
    }
    if c == 0.0625 {
        r = r + 4;
    }
    if d == 3.375 {
        r = r + 8;
    }
    if e == 6.25 {
        r = r + 16;
    }
    if f == -8.0 {
        r = r + 32;
    }
    if g == 1.0 {
        r = r + 64;
    }
    if hh == 32.0f32 {
        r = r + 128;
    }
    r + n * 0
}
