#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = format!("{:.12}", 1e16);
    if s1 == "10000000000000000.000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = format!("{:.5}", 9e18);
    if s2 == "9000000000000000000.00000" {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = format!("{:.12}", 1234567890123456789.0);
    if s3 == "1234567890123456768.000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = format!("{:.0}", 4.5e17);
    if s4 == "450000000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = format!("{:.12}", 0.0 - 1.25e18);
    if s5 == "-1250000000000000000.000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = format!("{:.12}", 1e16f32);
    if s6 == "10000000272564224.000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let s7: String = format!("{:.5}", 1.2345678e18f32);
    if s7 == "1234567802111655936.00000" {
        r += bit;
    }
    bit = bit * 2;
    let s8: String = format!("{:.15}", 999999999999999872.0);
    if s8 == "999999999999999872.000000000000000" {
        r += bit;
    }
    r + n * 0
}
