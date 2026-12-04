#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = String::from("ac");
    s.insert(1, 'b');
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if s == "abc" { r = r + bit; } bit = bit * 2;
    s.insert(0, 'z');
    if s == "zabc" { r = r + bit; } bit = bit * 2;
    s.insert(s.len(), '!');
    if s == "zabc!" { r = r + bit; } bit = bit * 2;
    if s.len() == 5 { r = r + bit; } bit = bit * 2;
    let mut t: String = String::new();
    t.insert(0, 'q');
    if t == "q" { r = r + bit; } bit = bit * 2;
    let mut u: String = String::from("ab");
    let i: usize = 1;
    u.insert(i, 'X');
    if u == "aXb" { r = r + bit; } bit = bit * 2;
    let mut w: String = String::from("ab");
    w.insert(1, '-');
    if w == "a-b" { r = r + bit; } bit = bit * 2;
    let mut v: String = String::from("hello");
    v.insert(2, 'L');
    v.insert(3, 'L');
    if v == "heLLllo" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
