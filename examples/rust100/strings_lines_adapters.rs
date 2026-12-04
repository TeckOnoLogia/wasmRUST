struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a\nbb\nc");
    if s1.lines().any(|l| l.len() == 2) {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = String::from("a\nb");
    if !s2.lines().any(|l| l == "z") {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = String::from("a\nbb");
    if s3.lines().all(|l| l.len() > 0) {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = String::from("a\n\nb");
    if !s4.lines().all(|l| l.len() > 0) {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = String::new();
    if !s5.lines().any(|l| l.len() == 0) {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = String::new();
    if s6.lines().all(|l| l.len() > 0) {
        r += bit;
    }
    bit = bit * 2;
    let s7: String = String::from("a\r\nb\r\n");
    if s7.lines().any(|l| l == "b") {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m\nn"),
    };
    if w.s.lines().any(|l| l == "n") {
        r += bit;
    }
    bit = bit * 2;
    let s9: String = String::from(" p \n q \n");
    if s9.trim().lines().all(|l| l.len() > 0) {
        r += bit;
    }
    bit = bit * 2;
    let s10: String = String::from("apple\nbanana");
    if s10.lines().any(|l| l.starts_with("ban")) {
        r += bit;
    }
    r + n * 0
}
