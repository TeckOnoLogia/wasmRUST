#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = String::from("ab");
    s.push_str("cd");
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if s == "abcd" { r = r + bit; } bit = bit * 2;
    if s.len() == 4 { r = r + bit; } bit = bit * 2;
    s.push_str("");
    if s == "abcd" { r = r + bit; } bit = bit * 2;
    let mut t: String = String::new();
    t.push_str("x");
    t.push_str(&s);
    if t == "xabcd" { r = r + bit; } bit = bit * 2;
    if t.len() == 5 { r = r + bit; } bit = bit * 2;
    let mut u: String = String::from("k");
    u.push('!');
    u.push_str(&format!("{}{}", n, "z"));
    if u == "k!5z" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
