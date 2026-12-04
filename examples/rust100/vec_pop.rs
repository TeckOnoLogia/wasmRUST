#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    let mut r: i32 = 0;
    if let Some(x) = v.pop() { r = r + x; }
    if let Some(x) = v.pop() { r = r + x * 10; }
    r = r + v.len() as i32 * 100;
    if let Some(x) = v.pop() { r = r + x * 1000; }
    if let Some(x) = v.pop() { r = r + 99999; }
    r + n * 0
}
