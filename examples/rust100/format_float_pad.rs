#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:>8}", -3.5) == "    -3.5" { r = r + bit; } bit = bit * 2;
    if format!("{:*<8}", 3.5) == "3.5*****" { r = r + bit; } bit = bit * 2;
    if format!("{:8}", 3.5) == "     3.5" { r = r + bit; } bit = bit * 2;
    if format!("{:^9}", 3.5) == "   3.5   " { r = r + bit; } bit = bit * 2;
    if format!("{:8.2}", 3.14159) == "    3.14" { r = r + bit; } bit = bit * 2;
    if format!("{:>10.2e}", 1234.5) == "    1.23e3" { r = r + bit; } bit = bit * 2;
    if format!("{:*<10.2E}", -0.001) == "-1.00E-3**" { r = r + bit; } bit = bit * 2;
    if format!("{:^12.1e}", 42.0) == "   4.2e1    " { r = r + bit; } bit = bit * 2;
    if format!("{:0>8.2}", 3.5) == "00003.50" { r = r + bit; } bit = bit * 2;
    if format!("{:*^9}", 1.25) == "**1.25***" { r = r + bit; } bit = bit * 2;
    if format!("{:>8.2}", 1.25f32) == "    1.25" { r = r + bit; } bit = bit * 2;
    if format!("{:*>9.1e}", -3.14159) == "***-3.1e0" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
