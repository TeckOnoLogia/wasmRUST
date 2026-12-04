#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("aBc1");
    let u: String = s.to_uppercase();
    let l: String = u.to_lowercase();
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if u == "ABC1" { r = r + bit; } bit = bit * 2;
    if l == "abc1" { r = r + bit; } bit = bit * 2;
    if u.len() == 4 { r = r + bit; } bit = bit * 2;
    if s == "aBc1" { r = r + bit; } bit = bit * 2;
    let e: String = String::from("").to_uppercase();
    if e.len() == 0 { r = r + bit; } bit = bit * 2;
    if s.to_uppercase() == "ABC1" { r = r + bit; } bit = bit * 2;
    let p: String = format!("{}!", s.to_lowercase());
    if p == "abc1!" { r = r + bit; } bit = bit * 2;
    let t: String = String::from(" Hi ").trim().to_uppercase();
    if t == "HI" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
