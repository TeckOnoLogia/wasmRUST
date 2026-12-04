use std::fmt::Write;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = String::new();
    s.push_str("  Hello, World  ");
    let t: String = s.trim().to_string();
    let u: String = t.to_lowercase();
    let v: String = u.replace("world", "rust");
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v == "hello, rust" { r = r + bit; } bit = bit * 2;
    if v.contains("rust") { r = r + bit; } bit = bit * 2;
    if v.starts_with("hello") { r = r + bit; } bit = bit * 2;
    if v.ends_with("rust") { r = r + bit; } bit = bit * 2;
    if v.len() == 11 { r = r + bit; } bit = bit * 2;
    if v.chars().count() == 11 { r = r + bit; } bit = bit * 2;
    let parts: i32 = v.split(", ").count() as i32;
    if parts == 2 { r = r + bit; } bit = bit * 2;
    let mut w: String = String::new();
    write!(&mut w, "{}-{}", "a", n);
    if w == "a-5" { r = r + bit; } bit = bit * 2;
    let mut x: String = s.trim().replace("l", "L").to_uppercase();
    if x == "HELLO, WORLD" { r = r + bit; } bit = bit * 2;
    x.insert(0, '[');
    if !x.starts_with("[") { r = r + 1000; }
    r + n * 0
}
