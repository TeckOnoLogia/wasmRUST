struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a\nbb\nc");
    if s1.lines().filter(|l| l.len() == 2).any(|l| l == "bb") {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = String::from("a\nbb\nc");
    if !s2.lines().filter(|l| l.len() == 1).any(|l| l == "z") {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = String::from("a\nb\nc");
    if !s3.lines().filter(|l| l.len() == 1).all(|l| l == "a") {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = String::from("a\nb\nc");
    if s4.lines().filter(|l| l.len() == 1).all(|l| l != "x") {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = String::new();
    if !s5.lines().filter(|l| l.len() > 0).any(|l| l == "a") {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = String::new();
    if s6.lines().filter(|l| l.len() > 0).all(|l| l == "a") {
        r += bit;
    }
    bit = bit * 2;
    let s7: String = String::from("a\r\nb\r\n");
    if s7.lines().filter(|l| l.len() > 0).any(|l| l == "b") {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m\nn"),
    };
    if w.s.lines().filter(|l| l.len() == 1).any(|l| l == "n") {
        r += bit;
    }
    bit = bit * 2;
    let s9: String = String::from(" p \n q \n");
    if s9.trim().lines().filter(|l| l.len() > 1).all(|l| l.len() > 1) {
        r += bit;
    }
    bit = bit * 2;
    let s10: String = String::from("a\nb");
    if s10.lines().filter(|l| l.len() > 5).all(|l| l == "x") {
        r += bit;
    }
    r + n * 0
}
