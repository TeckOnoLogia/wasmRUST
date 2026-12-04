#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("ab");
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let a: String = s.repeat(3);
    if a == "ababab" { r = r + bit; } bit = bit * 2;
    if a.len() == 6 { r = r + bit; } bit = bit * 2;
    let z: String = s.repeat(0);
    if z.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut v: Vec<i32> = Vec::new();
    v.push(10); v.push(20); v.push(30); v.push(40);
    let x: i32 = v.swap_remove(1);
    if x == 20 && v.len() == 3 && v[1] == 40 { r = r + bit; } bit = bit * 2;
    let y: i32 = v.swap_remove(2);
    if y == 30 && v.len() == 2 { r = r + bit; } bit = bit * 2;
    let w: String = String::from("  a b\tc\n d  ");
    let c: i32 = w.split_whitespace().count() as i32;
    if c == 4 { r = r + bit; } bit = bit * 2;
    let e: String = String::from("   ");
    if e.split_whitespace().count() as i32 == 0 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
