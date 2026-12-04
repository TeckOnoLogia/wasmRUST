#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.swap(0, 2);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v[0] == 3 && v[1] == 2 && v[2] == 1 { r = r + bit; } bit = bit * 2;
    v.swap(1, 1);
    if v[0] == 3 && v[1] == 2 && v[2] == 1 { r = r + bit; } bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push("a".to_string());
    s.push("b".to_string());
    s.swap(0, 1);
    if s[0] == "b" && s[1] == "a" { r = r + bit; } bit = bit * 2;
    let mut t: String = String::from("abcdef");
    t.truncate(3);
    if t == "abc" { r = r + bit; } bit = bit * 2;
    t.truncate(0);
    if t.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut u: String = String::from("xy");
    u.truncate(2);
    if u == "xy" { r = r + bit; } bit = bit * 2;
    let mut w: String = format!("{}{}", "ab", "cd");
    w.truncate(1);
    if w == "a" { r = r + bit; } bit = bit * 2;
    let mut q: String = String::from("a-b-c");
    let c1: char = q.remove(1);
    if c1 == '-' && q == "ab-c" { r = r + bit; } bit = bit * 2;
    let c2: char = q.remove(2);
    if c2 == '-' && q == "abc" { r = r + bit; } bit = bit * 2;
    let c3: char = q.remove(0);
    if c3 == 'a' && q == "bc" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
