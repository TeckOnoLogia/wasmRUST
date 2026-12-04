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
    if v[1] == 2 { r = r + bit; } bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push("a".to_string());
    s.push("b".to_string());
    s.swap(0, 1);
    if s[0] == "b" && s[1] == "a" { r = r + bit; } bit = bit * 2;
    let mut f: Vec<f64> = Vec::new();
    f.push(1.5);
    f.push(2.5);
    f.swap(0, 1);
    if f[0] == 2.5 && f[1] == 1.5 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
