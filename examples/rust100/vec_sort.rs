#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.push(1);
    v.push(2);
    v.sort();
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v[0] == 1 { r = r + bit; } bit = bit * 2;
    if v[1] == 2 { r = r + bit; } bit = bit * 2;
    if v[2] == 3 { r = r + bit; } bit = bit * 2;
    let mut w: Vec<i32> = Vec::new();
    w.push(5);
    w.sort();
    if w[0] == 5 { r = r + bit; } bit = bit * 2;
    let mut e: Vec<i32> = Vec::new();
    e.sort();
    if e.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push("b".to_string());
    s.push("a".to_string());
    s.push("c".to_string());
    s.sort();
    if s[0] == "a" { r = r + bit; } bit = bit * 2;
    if s[1] == "b" { r = r + bit; } bit = bit * 2;
    if s[2] == "c" { r = r + bit; } bit = bit * 2;
    let mut m: Vec<i64> = Vec::new();
    m.push(0i64 - 5i64);
    m.push(7i64);
    m.push(0i64);
    m.sort();
    if m[0] == 0i64 - 5i64 { r = r + bit; } bit = bit * 2;
    if m[2] == 7i64 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
