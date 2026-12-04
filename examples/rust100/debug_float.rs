
#[derive(Debug)]
struct S {
    a: f64,
    n: i64,
    b: f32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:?}", 1.0) == "1.0" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 0.1) == "0.1" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 1.5) == "1.5" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", -2.25) == "-2.25" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 100.0) == "100.0" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 2.675) == "2.675" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 1.0 / 3.0) == "0.3333333333333333" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 123456789.1234567) == "123456789.1234567" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 0.0001) == "0.0001" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", -0.0) == "-0.0" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 1.1f32) == "1.1" { r = r + bit; } bit = bit * 2;
    if format!("{:?}", 1.0f32 / 3.0f32) == "0.33333334" { r = r + bit; } bit = bit * 2;
    let x: i64 = 0i64 - 9223372036854775807i64 - 1i64;
    if format!("{:?}", x) == "-9223372036854775808" { r = r + bit; } bit = bit * 2;
    let s: S = S { a: 2.5, n: 7i64, b: 0.5f32 };
    if format!("{:?}", s) == "S { a: 2.5, n: 7, b: 0.5 }" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
