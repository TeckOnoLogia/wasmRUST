#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    a.push(3);
    let mut b: Vec<i32> = Vec::new();
    b.push(10);
    b.push(20);
    b.push(30);
    let mut si: i32 = 0;
    let mut sx: i32 = 0;
    for (i, x) in a.iter().chain(b.iter()).rev().enumerate() {
        si = si * 10 + i as i32;
        sx = sx * 10 + *x;
    }
    let mut s: i32 = 0;
    for (i, x) in a.iter().chain(b.iter()).rev().enumerate() {
        if *x == 20 {
            continue;
        }
        if i == 3 {
            break;
        }
        s = s * 100 + (i as i32) * 10 + *x;
    }
    (si % 1000) * 1000000 + (sx % 100000) * 10 + s % 100
}
