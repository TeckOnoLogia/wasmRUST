#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:5}", 42i64) == "   42" { r = r + bit; } bit = bit * 2;
    if format!("{:05}", 42i64) == "00042" { r = r + bit; } bit = bit * 2;
    if format!("{:5}", 0i64 - 42i64) == "  -42" { r = r + bit; } bit = bit * 2;
    if format!("{:05}", 0i64 - 42i64) == "-0042" { r = r + bit; } bit = bit * 2;
    if format!("{:08x}", 255i64) == "000000ff" { r = r + bit; } bit = bit * 2;
    if format!("{:08X}", 255i64) == "000000FF" { r = r + bit; } bit = bit * 2;
    if format!("{:6x}", 0i64 - 1i64) == "ffffffffffffffff" { r = r + bit; } bit = bit * 2;
    if format!("{:20}", 3i64) == "                   3" { r = r + bit; } bit = bit * 2;
    if format!("{:5}", 7i64) == "    7" { r = r + bit; } bit = bit * 2;
    if format!("{:8}", 5) == "       5" { r = r + bit; } bit = bit * 2;
    if format!("{:08b}", 5i64) == "00000101" { r = r + bit; } bit = bit * 2;
    let mn: i64 = 0i64 - 9223372036854775807i64 - 1i64;
    if format!("{:25}", mn) == "  -9223372036854775808" { r = r + bit; } bit = bit * 2;
    if format!("{:5}", mn) == "-9223372036854775808" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
