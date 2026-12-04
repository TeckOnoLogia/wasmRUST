#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = format!("{:.5e}", 1e16);
    if s1 == "1.00000e16" {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = format!("{:.12e}", 1e17);
    if s2 == "1.000000000000e17" {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = format!("{:.15e}", 9e18);
    if s3 == "9.000000000000000e18" {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = format!("{:.5e}", 1234567890123456789.0);
    if s4 == "1.23457e18" {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = format!("{:.12e}", 1234567890123456789.0);
    if s5 == "1.234567890123e18" {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = format!("{:.15e}", 1234567890123456789.0);
    if s6 == "1.234567890123457e18" {
        r += bit;
    }
    bit = bit * 2;
    let s7: String = format!("{:.5e}", 0.0 - 3.5e18);
    if s7 == "-3.50000e18" {
        r += bit;
    }
    bit = bit * 2;
    let s8: String = format!("{:.12e}", 4.5e17);
    if s8 == "4.500000000000e17" {
        r += bit;
    }
    bit = bit * 2;
    let s9: String = format!("{:.15e}", 2.5e15);
    if s9 == "2.500000000000000e15" {
        r += bit;
    }
    bit = bit * 2;
    let s10: String = format!("{:.15e}", 0.0 - 1.25e18);
    if s10 == "-1.250000000000000e18" {
        r += bit;
    }
    bit = bit * 2;
    let s11: String = format!("{:.15e}", 9.5e15);
    if s11 == "9.500000000000000e15" {
        r += bit;
    }
    bit = bit * 2;
    let s12: String = format!("{:.3e}", 9.9999e17);
    if s12 == "1.000e18" {
        r += bit;
    }
    bit = bit * 2;
    let s13: String = format!("{:.2e}", 1.005e16);
    if s13 == "1.00e16" {
        r += bit;
    }
    bit = bit * 2;
    let s14: String = format!("{:.3e}", 9.9995e17);
    if s14 == "1.000e18" {
        r += bit;
    }
    r + n * 0
}
