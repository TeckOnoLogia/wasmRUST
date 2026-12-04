#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("hello");
    let p: String = format!("{}{}", "l", "lo");
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if s.starts_with("he") { r = r + bit; } bit = bit * 2;
    if s.ends_with("llo") { r = r + bit; } bit = bit * 2;
    if !s.ends_with("hell") { r = r + bit; } bit = bit * 2;
    if s.ends_with("") { r = r + bit; } bit = bit * 2;
    if !s.ends_with("helloo") { r = r + bit; } bit = bit * 2;
    if s.ends_with(&p) { r = r + bit; } bit = bit * 2;
    if s.contains("ell") { r = r + bit; } bit = bit * 2;
    if !s.contains("xyz") { r = r + bit; } bit = bit * 2;
    if s.contains("") { r = r + bit; } bit = bit * 2;
    if s.contains("hello") { r = r + bit; } bit = bit * 2;
    if !s.contains("hello!") { r = r + bit; } bit = bit * 2;
    if s.contains(&p) { r = r + bit; } bit = bit * 2;
    let t: String = String::from("");
    if t.contains("") { r = r + bit; } bit = bit * 2;
    let u: String = String::from("abcabc");
    if u.contains("cab") { r = r + bit; } bit = bit * 2;
    if u.ends_with("abc") { r = r + bit; } bit = bit * 2;
    r + n * 0
}
