use std::fmt::Write;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = String::new();
    write!(&mut s, "a{}c", n);
    writeln!(&mut s, "x{}", 7);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if s == "a5cx7\n" { r = r + bit; } bit = bit * 2;
    let mut t: String = String::from("[");
    write!(&mut t, "{:3}{:>4}", 5, "ab");
    if t == "[  5  ab" { r = r + bit; } bit = bit * 2;
    let mut u: String = String::new();
    writeln!(&mut u, "z");
    if u.len() == 2 && u == "z\n" { r = r + bit; } bit = bit * 2;
    let mut v: String = String::from("q");
    write!(&mut v, "{}", format!("{}!", "w"));
    if v == "qw!" { r = r + bit; } bit = bit * 2;
    assert!(n >= 0, "n muss >= 0 sein");
    assert_eq!(s.len(), 6, "länge");
    r + n * 0
}
