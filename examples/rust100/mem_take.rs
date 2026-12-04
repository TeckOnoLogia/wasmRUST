#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = format!("ab{}", n);
    let old: String = std::mem::take(&mut s);
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(2);
    let oldv: Vec<i32> = std::mem::take(&mut v);
    let mut r: i32 = 0;
    if s.is_empty() { r = r + 1; }
    if s.len() == 0 { r = r + 2; }
    if old == format!("ab{}", n) { r = r + 4; }
    if v.len() == 0 { r = r + 8; }
    if oldv.len() == 2 { r = r + 16; }
    if oldv[0] == n { r = r + 32; }
    if oldv[1] == 2 { r = r + 64; }
    r * 1000 + n
}
