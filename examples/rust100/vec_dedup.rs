#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(1);
    v.push(2);
    v.push(2);
    v.push(2);
    v.push(3);
    v.push(1);
    v.dedup();
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v.len() == 4 { r = r + bit; } bit = bit * 2;
    if v[0] == 1 && v[1] == 2 && v[2] == 3 && v[3] == 1 { r = r + bit; } bit = bit * 2;
    let mut e: Vec<i32> = Vec::new();
    e.dedup();
    if e.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut o: Vec<i32> = Vec::new();
    o.push(5);
    o.dedup();
    if o.len() == 1 && o[0] == 5 { r = r + bit; } bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push("a".to_string());
    s.push("a".to_string());
    s.push("b".to_string());
    s.push("a".to_string());
    s.dedup();
    if s.len() == 3 && s[0] == "a" && s[1] == "b" && s[2] == "a" { r = r + bit; } bit = bit * 2;
    let mut f: Vec<f64> = Vec::new();
    f.push(1.5);
    f.push(1.5);
    f.push(2.5);
    f.dedup();
    if f.len() == 2 && f[0] == 1.5 && f[1] == 2.5 { r = r + bit; } bit = bit * 2;
    let mut z: Vec<i32> = Vec::new();
    z.push(7);
    z.push(7);
    z.dedup();
    z.push(7);
    z.dedup();
    if z.len() == 2 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
