#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let a: f64 = 1.5;
    if format!("{:.2}", a) == "1.50" {
        r = r + 1;
    }
    let b: f64 = 2.675;
    if format!("{:.2}", b) == "2.67" {
        r = r + 2;
    }
    let c: f64 = 0.005;
    if format!("{:.2}", c) == "0.01" {
        r = r + 4;
    }
    let d: f64 = 9.999;
    if format!("{:.2}", d) == "10.00" {
        r = r + 8;
    }
    let e: f64 = 3.5;
    if format!("{:.0}", e) == "4" {
        r = r + 16;
    }
    let f: f64 = 2.5;
    if format!("{:.0}", f) == "2" {
        r = r + 32;
    }
    let g: f32 = 1.25;
    if format!("{:.2}", g) == "1.25" {
        r = r + 64;
    }
    let h: f64 = -3.14159;
    if format!("{:.2}", h) == "-3.14" {
        r = r + 128;
    }
    let i: f64 = 1234.5678;
    if format!("{:.2}", i) == "1234.57" {
        r = r + 256;
    }
    r + n * 0
}
