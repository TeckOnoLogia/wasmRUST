#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("a-b-a");
    let t: String = s.replace("a", "xy");
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if t == "xy-b-xy" { r = r + bit; } bit = bit * 2;
    if t.len() == 7 { r = r + bit; } bit = bit * 2;
    if s == "a-b-a" { r = r + bit; } bit = bit * 2;
    let u: String = s.replace("-", "");
    if u == "aba" { r = r + bit; } bit = bit * 2;
    let v: String = s.replace("zz", "Q");
    if v == "a-b-a" { r = r + bit; } bit = bit * 2;
    let w: String = String::from("abc").replace("abc", "abcabc");
    if w == "abcabc" { r = r + bit; } bit = bit * 2;
    let p: String = format!("{}{}", "l", "-b-");
    let q: String = s.replace(&p, "!");
    if q == "a!" { r = r + bit; } bit = bit * 2;
    let y: String = String::from(" x ").trim().replace("x", "y");
    if y == "y" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
