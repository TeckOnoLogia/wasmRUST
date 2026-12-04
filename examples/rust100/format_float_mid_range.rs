#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let v1: f64 = 1000000000000000.0 + 0.5;
    let s1: String = format!("{:.2}", v1);
    if s1 == "1000000000000000.50" {
        r += bit;
    }
    bit = bit * 2;

    let v2: f64 = 1234567890123456.0 + 0.5;
    let s2: String = format!("{:.2}", v2);
    if s2 == "1234567890123456.50" {
        r += bit;
    }
    bit = bit * 2;

    let v3: f64 = 2251799813685248.0 + 0.5;
    let s3: String = format!("{:.0}", v3);
    if s3 == "2251799813685248" {
        r += bit;
    }
    bit = bit * 2;

    let v4: f64 = 2251799813685249.0 + 0.5;
    let s4: String = format!("{:.0}", v4);
    if s4 == "2251799813685250" {
        r += bit;
    }
    bit = bit * 2;

    let v5: f64 = 1000000000000000.0 + 0.625;
    let s5: String = format!("{:.0}", v5);
    if s5 == "1000000000000001" {
        r += bit;
    }
    bit = bit * 2;

    let s6: String = format!("{:.2}", 9007199254740990.0);
    if s6 == "9007199254740990.00" {
        r += bit;
    }
    bit = bit * 2;

    let v7: f64 = 4503599627370496.0 - 0.5;
    let s7: String = format!("{:.3}", v7);
    if s7 == "4503599627370495.500" {
        r += bit;
    }
    bit = bit * 2;

    let v8: f64 = 1234567890123456.0 + 0.75;
    let s8: String = format!("{:.1}", v8);
    if s8 == "1234567890123456.8" {
        r += bit;
    }
    bit = bit * 2;

    let v9: f64 = 0.0 - (1000000000000000.0 + 0.5);
    let s9: String = format!("{:.2}", v9);
    if s9 == "-1000000000000000.50" {
        r += bit;
    }
    bit = bit * 2;

    let s10: String = format!("{:.2}", 9007199254740991.0);
    if s10 == "9007199254740991.00" {
        r += bit;
    }
    bit = bit * 2;

    let v11: f64 = 1000000000000000.0 + 0.875;
    let s11: String = format!("{:.2}", v11);
    if s11 == "1000000000000000.88" {
        r += bit;
    }
    bit = bit * 2;

    let v12: f64 = 1000000000000000.0 + 0.5;
    let s12: String = format!("{:.15}", v12);
    if s12 == "1000000000000000.500000000000000" {
        r += bit;
    }
    bit = bit * 2;

    let v13: f64 = 1234567890123456.0 + 0.25;
    let s13: String = format!("{:.1}", v13);
    if s13 == "1234567890123456.2" {
        r += bit;
    }
    bit = bit * 2;

    let v14: f64 = 1000000000000000.0 + 0.75;
    let s14: String = format!("{:.1}", v14);
    if s14 == "1000000000000000.8" {
        r += bit;
    }
    bit = bit * 2;

    let v15: f64 = 1000000000000000.0 + 0.375;
    let s15: String = format!("{:.2}", v15);
    if s15 == "1000000000000000.38" {
        r += bit;
    }
    bit = bit * 2;

    let v16: f64 = 1000000000000000.0 + 0.125;
    let s16: String = format!("{:.2}", v16);
    if s16 == "1000000000000000.12" {
        r += bit;
    }

    r + n * 0
}
