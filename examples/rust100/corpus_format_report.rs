#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: Point = Point { x: 1, y: 2 };
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:?}", p) == "Point { x: 1, y: 2 }" { r = r + bit; } bit = bit * 2;
    if format!("{:05}", 42) == "00042" { r = r + bit; } bit = bit * 2;
    if format!("{:08x}", 255) == "000000ff" { r = r + bit; } bit = bit * 2;
    if format!("{:.2}", 1.23456) == "1.23" { r = r + bit; } bit = bit * 2;
    if format!("{:>5}", "ab") == "   ab" { r = r + bit; } bit = bit * 2;
    if format!("{:<5}", "ab") == "ab   " { r = r + bit; } bit = bit * 2;
    if format!("{}-{}-{}", p.x, p.y, 7) == "1-2-7" { r = r + bit; } bit = bit * 2;
    if format!("{}", 3.5) == "3.5" { r = r + bit; } bit = bit * 2;
    if format!("{:5}", 9i64) == "    9" { r = r + bit; } bit = bit * 2;
    if format!("{:b}", 10) == "1010" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
