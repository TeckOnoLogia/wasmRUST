
struct S {
    a: f64,
    b: f32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{}", 0.0) == "0" { r = r + bit; } bit = bit * 2;
    if format!("{}", -0.0) == "-0" { r = r + bit; } bit = bit * 2;
    if format!("{}", 1.0) == "1" { r = r + bit; } bit = bit * 2;
    if format!("{}", 2.5) == "2.5" { r = r + bit; } bit = bit * 2;
    if format!("{}", 0.1) == "0.1" { r = r + bit; } bit = bit * 2;
    if format!("{}", -2.25) == "-2.25" { r = r + bit; } bit = bit * 2;
    if format!("{}", 1000000000000000.0) == "1000000000000000" { r = r + bit; } bit = bit * 2;
    if format!("{}", 0.0001) == "0.0001" { r = r + bit; } bit = bit * 2;
    if format!("{}", 1.0 / 3.0) == "0.3333333333333333" { r = r + bit; } bit = bit * 2;
    if format!("{}", 123456789.1234567) == "123456789.1234567" { r = r + bit; } bit = bit * 2;
    if format!("{}", 1.1f32) == "1.1" { r = r + bit; } bit = bit * 2;
    if format!("{}", 1.0f32 / 3.0f32) == "0.33333334" { r = r + bit; } bit = bit * 2;
    if format!("{}", 0.5f32) == "0.5" { r = r + bit; } bit = bit * 2;
    let s: S = S { a: 2.5, b: 0.5f32 };
    if format!("{}", s.a) == "2.5" { r = r + bit; } bit = bit * 2;
    if format!("x={} y={}", 1.5, 2) == "x=1.5 y=2" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
