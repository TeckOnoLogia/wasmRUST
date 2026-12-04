#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("ab");
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{:5}", "ab") == "ab   " { r = r + bit; } bit = bit * 2;
    if format!("{:<5}", "ab") == "ab   " { r = r + bit; } bit = bit * 2;
    if format!("{:>5}", "ab") == "   ab" { r = r + bit; } bit = bit * 2;
    if format!("{:05}", "ab") == "ab   " { r = r + bit; } bit = bit * 2;
    if format!("{:5}", "abcdefg") == "abcdefg" { r = r + bit; } bit = bit * 2;
    if format!("{:2}", "ab") == "ab" { r = r + bit; } bit = bit * 2;
    if format!("{:6}", s) == "ab    " { r = r + bit; } bit = bit * 2;
    if format!("{:>6}", s) == "    ab" { r = r + bit; } bit = bit * 2;
    if format!("[{}]", format!("{:4}", "xy")) == "[xy  ]" { r = r + bit; } bit = bit * 2;
    let f: String = format!("a{:3}b", "Z");
    if f == "aZ  b" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
