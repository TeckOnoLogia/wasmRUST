#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s: String = String::from("hello world");
    let mut a: i32 = 0;
    if let Some(t) = s.strip_prefix("hello ") {
        if t == "world" { a = a + 1; }
        if t.len() == 5 { a = a + 2; }
    }
    if a == 3 { r = r + bit; } bit = bit * 2;
    let mut b: i32 = 0;
    if let Some(t) = s.strip_prefix("world") { b = 1; }
    if b == 0 { r = r + bit; } bit = bit * 2;
    let mut c: i32 = 0;
    if let Some(t) = s.strip_prefix("") {
        if t == "hello world" { c = 1; }
    }
    if c == 1 { r = r + bit; } bit = bit * 2;
    let mut d: i32 = 0;
    if let Some(t) = s.strip_suffix("world") {
        if t == "hello " { d = 1; }
    }
    if d == 1 { r = r + bit; } bit = bit * 2;
    let mut e: i32 = 0;
    if let Some(t) = s.strip_suffix("hello") { e = 1; }
    if e == 0 { r = r + bit; } bit = bit * 2;
    let g: String = String::from("abcdef");
    let mut g1: i32 = 0;
    if let Some(t) = g.get(1..3) {
        if t == "bc" { g1 = 1; }
    }
    if g1 == 1 { r = r + bit; } bit = bit * 2;
    let mut g2: i32 = 0;
    if let Some(t) = g.get(2..) {
        if t == "cdef" { g2 = 1; }
    }
    if g2 == 1 { r = r + bit; } bit = bit * 2;
    let mut g3: i32 = 0;
    if let Some(t) = g.get(0..=2) {
        if t == "abc" { g3 = 1; }
    }
    if g3 == 1 { r = r + bit; } bit = bit * 2;
    let mut g4: i32 = 0;
    if let Some(t) = g.get(4..9) { g4 = 1; }
    if g4 == 0 { r = r + bit; } bit = bit * 2;
    let mut g5: i32 = 0;
    if let Some(t) = g.get(3..1) { g5 = 1; }
    if g5 == 0 { r = r + bit; } bit = bit * 2;
    let lo: i32 = 2;
    let hi: i32 = 4;
    let mut g6: i32 = 0;
    if let Some(t) = g.get((lo as usize)..(hi as usize)) {
        if t == "cd" { g6 = 1; }
    }
    if g6 == 1 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
