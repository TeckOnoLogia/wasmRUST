#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(3);
    v.insert(1, 2);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v.len() == 3 { r = r + bit; } bit = bit * 2;
    if v[0] == 1 && v[1] == 2 && v[2] == 3 { r = r + bit; } bit = bit * 2;
    v.insert(0, 9);
    if v[0] == 9 && v[3] == 3 { r = r + bit; } bit = bit * 2;
    v.insert(v.len(), 7);
    if v.len() == 5 && v[4] == 7 { r = r + bit; } bit = bit * 2;
    let mut e: Vec<i32> = Vec::new();
    e.insert(0, 42);
    if e.len() == 1 && e[0] == 42 { r = r + bit; } bit = bit * 2;
    let mut w: Vec<i32> = Vec::new();
    w.push(10);
    w.insert(0, w[0] + 5);
    if w[0] == 15 && w[1] == 10 { r = r + bit; } bit = bit * 2;
    let mut g: Vec<i32> = Vec::new();
    let mut k: i32 = 0;
    while k < 10 {
        g.push(k);
        k = k + 1;
    }
    g.insert(5, 100);
    if g.len() == 11 && g[5] == 100 && g[6] == 5 && g[10] == 9 { r = r + bit; } bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push("b".to_string());
    s.push("d".to_string());
    s.insert(1, "c".to_string());
    s.insert(0, "a".to_string());
    if s.len() == 4 { r = r + bit; } bit = bit * 2;
    if s[0] == "a" && s[1] == "b" && s[2] == "c" && s[3] == "d" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
