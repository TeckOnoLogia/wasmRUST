#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.push(1);
    v.push(2);
    v.sort_by_key(|x| -*x);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v[0] == 3 && v[1] == 2 && v[2] == 1 { r = r + bit; } bit = bit * 2;
    let mut w: Vec<i32> = Vec::new();
    w.push(10);
    w.push(-5);
    w.push(7);
    w.sort_by_key(|x| *x * *x);
    if w[0] == -5 && w[1] == 7 && w[2] == 10 { r = r + bit; } bit = bit * 2;
    let mut u: Vec<i64> = Vec::new();
    u.push(9i64);
    u.push(3i64);
    u.push(6i64);
    u.sort_by_key(|x| -*x);
    if u[0] == 9i64 && u[1] == 6i64 && u[2] == 3i64 { r = r + bit; } bit = bit * 2;
    let mut f: Vec<f64> = Vec::new();
    f.push(2.5);
    f.push(1.5);
    f.push(3.5);
    f.sort_by_key(|x| (*x * 10.0) as i32);
    if f[0] == 1.5 && f[1] == 2.5 && f[2] == 3.5 { r = r + bit; } bit = bit * 2;
    let mut e: Vec<i32> = Vec::new();
    e.sort_by_key(|x| *x);
    if e.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut one: Vec<i32> = Vec::new();
    one.push(5);
    one.sort_by_key(|x| *x);
    if one[0] == 5 { r = r + bit; } bit = bit * 2;
    let mut g: Vec<i32> = Vec::new();
    g.push(4);
    g.push(3);
    g.push(2);
    g.push(1);
    g.sort_by_key(|x| *x);
    if g[0] == 1 && g[3] == 4 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
