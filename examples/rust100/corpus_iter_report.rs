#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < 5 {
        v.push(i + 1);
        i = i + 1;
    }
    let mut w: Vec<i32> = Vec::new();
    w.push(2);
    w.push(3);
    w.push(4);
    w.push(5);
    w.push(6);
    let total: i32 = v.iter().sum();
    let doubled: i32 = v.iter().map(|x| *x * 2).sum();
    let evens: i32 = v.iter().filter(|x| *x % 2 == 0).count() as i32;
    let folded: i32 = v.iter().fold(0, |acc, x| acc + *x * *x);
    let mut z: i32 = 0;
    for (a, b) in v.iter().zip(w.iter()) {
        z = z + a * b;
    }
    let mut mn: i32 = 0;
    if let Some(m) = v.iter().min() {
        mn = *m;
    }
    let mut mx: i32 = 0;
    if let Some(m) = v.iter().max() {
        mx = *m;
    }
    let mut best: i32 = 0;
    if let Some(m) = v.iter().min_by_key(|x| -**x) {
        best = *m;
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if total == 15 { r = r + bit; } bit = bit * 2;
    if doubled == 30 { r = r + bit; } bit = bit * 2;
    if evens == 2 { r = r + bit; } bit = bit * 2;
    if folded == 55 { r = r + bit; } bit = bit * 2;
    if z == 110 { r = r + bit; } bit = bit * 2;
    if mn == 1 && mx == 5 { r = r + bit; } bit = bit * 2;
    if best == 5 { r = r + bit; } bit = bit * 2;
    let mut taken: i32 = 0;
    for x in v.iter().take(3) {
        taken = taken + x;
    }
    let mut skipped: i32 = 0;
    for x in v.iter().skip(2) {
        skipped = skipped + x;
    }
    if taken == 6 { r = r + bit; } bit = bit * 2;
    if skipped == 12 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
