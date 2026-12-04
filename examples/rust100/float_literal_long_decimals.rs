#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let a: f64 = 1000000000000000.5;
    if a == 1000000000000000.0 + 0.5 {
        r += bit;
    }
    bit = bit * 2;
    let sa: String = format!("{:.1}", a);
    if sa == "1000000000000000.5" {
        r += bit;
    }
    bit = bit * 2;

    let b: f64 = 1000000000000000.625;
    if b == 1000000000000000.0 + 0.625 {
        r += bit;
    }
    bit = bit * 2;
    let sb: String = format!("{:.3}", b);
    if sb == "1000000000000000.625" {
        r += bit;
    }
    bit = bit * 2;

    let c: f64 = 1234567890123456.75;
    if c == 1234567890123456.0 + 0.75 {
        r += bit;
    }
    bit = bit * 2;
    let sc: String = format!("{:.2}", c);
    if sc == "1234567890123456.75" {
        r += bit;
    }
    bit = bit * 2;

    let d: f64 = 2251799813685248.5;
    if d == 2251799813685248.0 + 0.5 {
        r += bit;
    }
    bit = bit * 2;

    let e: f64 = 900719925474099.5;
    if e == 900719925474099.0 + 0.5 {
        r += bit;
    }
    bit = bit * 2;

    let f: f64 = 4503599627370495.5;
    if f == 4503599627370496.0 - 0.5 {
        r += bit;
    }
    bit = bit * 2;

    let g: f64 = 0.0 - (1000000000000000.0 + 0.5);
    let h: f64 = -1000000000000000.5;
    if h == g {
        r += bit;
    }
    bit = bit * 2;

    let i: f64 = 0.3;
    if i == 3.0 / 10.0 {
        r += bit;
    }
    bit = bit * 2;

    let j: f64 = 0.1;
    if j == 1.0 / 10.0 {
        r += bit;
    }
    bit = bit * 2;

    let k: f64 = 1.5;
    if k == 1.0 + 0.5 {
        r += bit;
    }
    bit = bit * 2;

    let l: f64 = 9007199254740991.5;
    if l == 9007199254740992.0 - 0.5 {
        r += bit;
    }

    r + n * 0
}
