struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a\nb\nc");
    if s1.lines().count() as i32 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = String::from("a\nb\n");
    if s2.lines().count() as i32 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = String::new();
    if s3.lines().count() as i32 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = String::from("\n");
    if s4.lines().count() as i32 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = String::from("a\r\nb\r\n");
    if s5.lines().count() as i32 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = String::from("a\n\nb");
    if s6.lines().count() as i32 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let s7: String = String::from("x");
    if s7.lines().count() as i32 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m\nn"),
    };
    if w.s.lines().count() as i32 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s9: String = String::from(" a \n b \n");
    if s9.trim().lines().count() as i32 == 2 {
        r += bit;
    }
    r + n * 0
}
