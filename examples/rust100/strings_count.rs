#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s: String = String::from("abc");
    if s.chars().count() as i32 == 3 { r = r + bit; } bit = bit * 2;
    let e: String = String::from("");
    if e.chars().count() as i32 == 0 { r = r + bit; } bit = bit * 2;
    let a: String = String::from("a,b,c");
    if a.split(",").count() as i32 == 3 { r = r + bit; } bit = bit * 2;
    if e.split(",").count() as i32 == 1 { r = r + bit; } bit = bit * 2;
    let t: String = String::from("a,");
    if t.split(",").count() as i32 == 2 { r = r + bit; } bit = bit * 2;
    if s.split("").count() as i32 == 4 { r = r + bit; } bit = bit * 2;
    let m: String = String::from("x--y--z");
    if m.split("--").count() as i32 == 3 { r = r + bit; } bit = bit * 2;
    let p: String = format!("{}{}", ",", "q");
    if a.split(&p).count() as i32 == 1 { r = r + bit; } bit = bit * 2;
    let u: String = String::from("aaaa");
    if u.split("aa").count() as i32 == 3 { r = r + bit; } bit = bit * 2;
    if String::from("hello world").chars().count() as i32 == 11 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
