#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut k: i32 = 0;
    while k < 6 {
        v.push(k);
        k = k + 1;
    }
    v.retain(|x| *x % 2 == 0);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v.len() == 3 { r = r + bit; } bit = bit * 2;
    if v[0] == 0 && v[1] == 2 && v[2] == 4 { r = r + bit; } bit = bit * 2;
    v.retain(|x| *x > 100);
    if v.len() == 0 { r = r + bit; } bit = bit * 2;
    v.push(7);
    v.retain(|x| *x != 7);
    if v.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push("aa".to_string());
    s.push("b".to_string());
    s.push("ccc".to_string());
    s.retain(|x| x.len() > 1);
    if s.len() == 2 { r = r + bit; } bit = bit * 2;
    if s[0] == "aa" && s[1] == "ccc" { r = r + bit; } bit = bit * 2;
    let mut w: Vec<i32> = Vec::new();
    w.retain(|x| *x > 0);
    if w.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut g: Vec<i32> = Vec::new();
    g.push(1);
    g.push(2);
    g.push(3);
    g.push(4);
    g.retain(|x| *x % 2 == 0);
    g.push(5);
    g.retain(|x| *x < 5);
    if g.len() == 2 && g[0] == 2 && g[1] == 4 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
