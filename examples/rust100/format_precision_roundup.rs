#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = format!("{:.10}", 0.5);
    if s1 == "0.5000000000" {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = format!("{:.12}", 1.0 / 3.0);
    if s2 == "0.333333333333" {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = format!("{:.12}", 2.0 / 3.0);
    if s3 == "0.666666666667" {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = format!("{:.15}", 0.1);
    if s4 == "0.100000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = format!("{:.15}", 1.0);
    if s5 == "1.000000000000000" {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = format!("{:>20.10}", 3.5);
    if s6 == "        3.5000000000" {
        r += bit;
    }
    bit = bit * 2;
    let e1: String = format!("{:.12e}", 1.0 / 3.0);
    if e1 == "3.333333333333e-1" {
        r += bit;
    }
    bit = bit * 2;
    let e2: String = format!("{:.10e}", 42.0);
    if e2 == "4.2000000000e1" {
        r += bit;
    }
    r + n * 0
}
