#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let d1: String = format!("{}", 1e16);
    if d1 == "10000000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let b1: String = format!("{:?}", 1e16);
    if b1 == "1e16" {
        r += bit;
    }
    bit = bit * 2;
    let e1: String = format!("{:e}", 1e16);
    if e1 == "1e16" {
        r += bit;
    }
    bit = bit * 2;
    let d2: String = format!("{}", 1234567890123456789.0);
    if d2 == "1234567890123456800" {
        r += bit;
    }
    bit = bit * 2;
    let b2: String = format!("{:?}", 1234567890123456789.0);
    if b2 == "1.2345678901234568e18" {
        r += bit;
    }
    bit = bit * 2;
    let e2: String = format!("{:e}", 1234567890123456789.0);
    if e2 == "1.2345678901234568e18" {
        r += bit;
    }
    bit = bit * 2;
    let d3: String = format!("{}", 999999999999999872.0);
    if d3 == "999999999999999900" {
        r += bit;
    }
    bit = bit * 2;
    let b3: String = format!("{:?}", 999999999999999872.0);
    if b3 == "9.999999999999999e17" {
        r += bit;
    }
    bit = bit * 2;
    let d4: String = format!("{}", 1.5e16);
    if d4 == "15000000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let b4: String = format!("{:?}", 4.5e17);
    if b4 == "4.5e17" {
        r += bit;
    }
    bit = bit * 2;
    let d5: String = format!("{}", 8.5e18);
    if d5 == "8500000000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let d6: String = format!("{}", 0.0 - 1.25e18);
    if d6 == "-1250000000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let d7: String = format!("{}", 1e16f32);
    if d7 == "10000000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let b5: String = format!("{:?}", 1.2345678e18f32);
    if b5 == "1.2345678e18" {
        r += bit;
    }
    bit = bit * 2;
    let d8: String = format!("{}", 9e18f32);
    if d8 == "9000000000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let b6: String = format!("{:?}", 0.0f32 - 4.5e17f32);
    if b6 == "-4.5e17" {
        r += bit;
    }
    r + n * 0
}
