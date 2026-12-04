#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.push(1);
    v.push(2);
    v.sort_by(|a, b| a.cmp(b));
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v[0] == 1 && v[1] == 2 && v[2] == 3 { r = r + bit; } bit = bit * 2;
    v.sort_by(|a, b| b.cmp(a));
    if v[0] == 3 && v[1] == 2 && v[2] == 1 { r = r + bit; } bit = bit * 2;
    let mut w: Vec<i64> = Vec::new();
    w.push(5i64);
    w.push(0i64 - 2i64);
    w.push(9i64);
    w.sort_by(|a, b| a.cmp(b));
    if w[0] == 0i64 - 2i64 && w[1] == 5i64 && w[2] == 9i64 { r = r + bit; } bit = bit * 2;
    let mut e: Vec<i32> = Vec::new();
    e.sort_by(|a, b| a.cmp(b));
    if e.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut one: Vec<i32> = Vec::new();
    one.push(7);
    one.sort_by(|a, b| b.cmp(a));
    if one[0] == 7 { r = r + bit; } bit = bit * 2;
    let mut g: Vec<i32> = Vec::new();
    g.push(2);
    g.push(2);
    g.push(1);
    g.push(2);
    g.sort_by(|a, b| a.cmp(b));
    if g[0] == 1 && g[1] == 2 && g[2] == 2 && g[3] == 2 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
