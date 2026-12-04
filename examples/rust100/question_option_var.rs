fn f(o: Option<i32>) -> Option<i32> {
    let v = o?;
    Some(v + 1)
}
fn g(o: Option<i64>) -> Option<i64> {
    let v = o? + 10;
    Some(v)
}
fn h(o: Option<bool>) -> Option<bool> {
    let b = o?;
    Some(!b)
}
fn k(o: Option<f64>) -> Option<f64> {
    let x = o? * 2.0;
    Some(x)
}
fn m(n: i32) -> Option<i32> {
    let o: Option<i32> = Some(n + 5);
    let v = o?;
    Some(v * 2)
}
fn two(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    let x = a?;
    let y = b?;
    Some(x + y)
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = f(Some(n)) { r += v; }
    if let Some(v) = f(None) { r += 1000; }
    if let Some(v) = g(Some(5)) { r += v as i32; }
    if let Some(b) = h(Some(true)) { if !b { r += 100; } }
    if let Some(b) = h(Some(false)) { if b { r += 10; } }
    if let Some(x) = k(Some(1.5)) { r += x as i32 * 100; }
    if let Some(v) = m(n) { r += v; }
    if let Some(v) = two(Some(1), Some(2)) { r += v * 10; }
    if let Some(v) = two(Some(1), None) { r += v * 100; } else { r += 10000; }
    r
}
