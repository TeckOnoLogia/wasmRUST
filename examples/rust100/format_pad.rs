#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:^5}", "ab") == " ab  " { r = r + bit; } bit = bit * 2;
    if format!("{:^5}", -42) == " -42 " { r = r + bit; } bit = bit * 2;
    if format!("{:*<5}", "ab") == "ab***" { r = r + bit; } bit = bit * 2;
    if format!("{:*>5}", -42) == "**-42" { r = r + bit; } bit = bit * 2;
    if format!("{:0>5}", -42) == "00-42" { r = r + bit; } bit = bit * 2;
    if format!("{:*^7}", "ab") == "**ab***" { r = r + bit; } bit = bit * 2;
    if format!("{:>6x}", 255) == "    ff" { r = r + bit; } bit = bit * 2;
    if format!("{:^6x}", 255) == "  ff  " { r = r + bit; } bit = bit * 2;
    if format!("{:^6}", 42) == "  42  " { r = r + bit; } bit = bit * 2;
    if format!("{:*^7}", 42i64) == "**42***" { r = r + bit; } bit = bit * 2;
    if format!("{:0<4}", 7) == "7000" { r = r + bit; } bit = bit * 2;
    if format!("{:>5}", "") == "     " { r = r + bit; } bit = bit * 2;
    if format!("{:*^6}", "ab") == "**ab**" { r = r + bit; } bit = bit * 2;
    if format!("{:^7}", -42) == "  -42  " { r = r + bit; } bit = bit * 2;
    if format!("{:*>9}", -255) == "*****-255" { r = r + bit; } bit = bit * 2;
    if format!("{:^9x}", 255) == "   ff    " { r = r + bit; } bit = bit * 2;
    if format!("{:*>6b}", 5) == "***101" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
