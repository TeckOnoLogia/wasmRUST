use std::fmt::Write;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut s: String = String::new();
    let _ = write!(&mut s, "{}", 42);
    if s == "42" {
        r += 1;
    }
    r += s.len() as i32 * 10;

    let mut t: String = String::from("x");
    let _ = write!(&mut t, "ab{}", n * 0 + 7);
    if t == "xab7" {
        r += 100;
    }
    r += t.len() as i32 * 1000;

    let mut u: String = String::new();
    let _ = writeln!(&mut u, "zz");
    if u == "zz\n" {
        r += 10000;
    }
    r += u.len() as i32 * 100000;

    r + n * 0
}
