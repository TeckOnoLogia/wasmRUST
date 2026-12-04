#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:x}", 255i64) == "ff" { r = r + bit; } bit = bit * 2;
    if format!("{:x}", 0i64 - 1i64) == "ffffffffffffffff" { r = r + bit; } bit = bit * 2;
    if format!("{:X}", 0i64 - 1i64) == "FFFFFFFFFFFFFFFF" { r = r + bit; } bit = bit * 2;
    if format!("{:x}", 0i64) == "0" { r = r + bit; } bit = bit * 2;
    if format!("{:b}", 0i64 - 2i64) == "1111111111111111111111111111111111111111111111111111111111111110" { r = r + bit; } bit = bit * 2;
    if format!("{:b}", 5i64) == "101" { r = r + bit; } bit = bit * 2;
    if format!("{:x}", 255) == "ff" { r = r + bit; } bit = bit * 2;
    if format!("{:b}", 0 - 1) == "11111111111111111111111111111111" { r = r + bit; } bit = bit * 2;
    let v: i64 = 0i64 - 9223372036854775807i64 - 1i64;
    if format!("{:x}", v) == "8000000000000000" { r = r + bit; } bit = bit * 2;
    if format!("{}", v) == "-9223372036854775808" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
