#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: f64 = 1234.5;
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:.2e}", a) == "1.23e3" { r = r + bit; } bit = bit * 2;
    if format!("{:e}", a) == "1.2345e3" { r = r + bit; } bit = bit * 2;
    if format!("{:.0e}", 2.5) == "2e0" { r = r + bit; } bit = bit * 2;
    if format!("{:.0e}", 3.5) == "4e0" { r = r + bit; } bit = bit * 2;
    if format!("{:.2E}", -0.001) == "-1.00E-3" { r = r + bit; } bit = bit * 2;
    if format!("{:E}", 1.0) == "1E0" { r = r + bit; } bit = bit * 2;
    if format!("{:.2e}", 9.999) == "1.00e1" { r = r + bit; } bit = bit * 2;
    if format!("{:e}", 120.0) == "1.2e2" { r = r + bit; } bit = bit * 2;
    if format!("{:.3e}", 0.0) == "0.000e0" { r = r + bit; } bit = bit * 2;
    if format!("{:e}", 0.0) == "0e0" { r = r + bit; } bit = bit * 2;
    if format!("{:e}", -0.0001) == "-1e-4" { r = r + bit; } bit = bit * 2;
    if format!("{:.2e}", 1.25f32) == "1.25e0" { r = r + bit; } bit = bit * 2;
    if format!("{:e}", 0.001) == "1e-3" { r = r + bit; } bit = bit * 2;
    if format!("{:.2e}", 1.005) == "1.00e0" { r = r + bit; } bit = bit * 2;
    if format!("{:.1e}", -3.14159) == "-3.1e0" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
