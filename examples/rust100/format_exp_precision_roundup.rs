#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = format!("{:.13e}", 1.0 / 3.0);
    if s1 == "3.3333333333333e-1" {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = format!("{:.14e}", 2.0 / 3.0);
    if s2 == "6.66666666666667e-1" {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = format!("{:.15e}", 0.1);
    if s3 == "1.000000000000000e-1" {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = format!("{:.13e}", 1234.5678);
    if s4 == "1.2345678000000e3" {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = format!("{:.15e}", 1.0);
    if s5 == "1.000000000000000e0" {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = format!("{:.14e}", 1.0 / 7.0);
    if s6 == "1.42857142857143e-1" {
        r += bit;
    }
    bit = bit * 2;
    let s7: String = format!("{:.13E}", 0.0 - 42.0);
    if s7 == "-4.2000000000000E1" {
        r += bit;
    }
    bit = bit * 2;
    let s8: String = format!("{:.13e}", 0.000123456f32);
    if s8 == "1.2345600407571e-4" {
        r += bit;
    }
    r + n * 0
}
