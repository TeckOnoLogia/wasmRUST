#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < n {
        v.push(i * i);
        i += 1;
    }
    let mut s: i32 = 0;
    for x in v.iter() {
        s += x;
    }
    s
}
