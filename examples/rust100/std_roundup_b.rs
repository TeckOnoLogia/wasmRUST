#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s: String = String::from("  a b  ");
    let t: String = s.trim_start().to_string();
    if t == "a b  " { r = r + bit; } bit = bit * 2;
    let u: String = s.trim_end().to_string();
    if u == "  a b" { r = r + bit; } bit = bit * 2;
    let v: String = s.trim().to_string();
    if v == "a b" { r = r + bit; } bit = bit * 2;

    let h: String = String::from("hello");
    let mut f1: i32 = 0 - 1;
    if let Some(i) = h.find("ll") { f1 = i as i32; }
    if f1 == 2 { r = r + bit; } bit = bit * 2;
    let mut f2: i32 = 0 - 1;
    if let Some(i) = h.find("zz") { f2 = i as i32; }
    if f2 == 0 - 1 { r = r + bit; } bit = bit * 2;
    let mut f3: i32 = 0 - 1;
    if let Some(i) = h.find("") { f3 = i as i32; }
    if f3 == 0 { r = r + bit; } bit = bit * 2;
    let mut f4: i32 = 0 - 1;
    if let Some(i) = h.find("o") { f4 = i as i32; }
    if f4 == 4 { r = r + bit; } bit = bit * 2;
    let mut f6: i32 = 0 - 1;
    if let Some(i) = h.find("hello") { f6 = i as i32; }
    if f6 == 0 { r = r + bit; } bit = bit * 2;
    let h2: String = String::from("abcabc");
    let mut f5: i32 = 0 - 1;
    if let Some(i) = h2.find("bc") { f5 = i as i32; }
    if f5 == 1 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
