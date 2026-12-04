struct Point {
    x: i32,
    y: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: i32 = n;
    let mut b: i32 = 10;
    std::mem::swap(&mut a, &mut b);
    let old: i32 = std::mem::replace(&mut a, 99);
    let mut s: String = format!("a{}", n);
    let mut t: String = String::from("zz");
    std::mem::swap(&mut s, &mut t);
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    let mut w: Vec<i32> = Vec::new();
    w.push(2);
    std::mem::swap(&mut v, &mut w);
    let mut p: Point = Point { x: 3, y: 4 };
    let mut q: Point = Point { x: 5, y: 6 };
    std::mem::swap(&mut p, &mut q);
    let mut r: i32 = 0;
    if a == 99 { r = r + 1; }
    if b == n { r = r + 2; }
    if old == 10 { r = r + 4; }
    if s == "zz" { r = r + 8; }
    if t == format!("a{}", n) { r = r + 16; }
    if v[0] == 2 { r = r + 32; }
    if w[0] == 1 { r = r + 64; }
    if p.x == 5 && p.y == 6 { r = r + 128; }
    if q.x == 3 && q.y == 4 { r = r + 256; }
    r * 1000 + n
}
