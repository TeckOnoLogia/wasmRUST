#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("  hi \n\t");
    let t: &str = s.trim();
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if t == "hi" { r = r + bit; } bit = bit * 2;
    if t.len() == 2 { r = r + bit; } bit = bit * 2;
    if s.trim() == "hi" { r = r + bit; } bit = bit * 2;
    let e: String = String::from("   ");
    if e.trim() == "" { r = r + bit; } bit = bit * 2;
    let x: String = String::from("abc");
    if x.trim() == "abc" { r = r + bit; } bit = bit * 2;
    let p: String = format!("{}\n", "zz");
    if p.trim() == "zz" { r = r + bit; } bit = bit * 2;
    let mut q: String = String::from("\t ab ");
    q.push_str("cd ");
    if q.trim() == "ab cd" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
