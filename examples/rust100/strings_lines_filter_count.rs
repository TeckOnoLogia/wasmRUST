struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a\nbb\nc");
    if s1.lines().filter(|l| l.len() == 2).count() as i32 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = String::from("a\nbb\ncc");
    if s2.lines().filter(|l| l.len() == 2).count() as i32 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = String::new();
    if s3.lines().filter(|l| l.len() > 0).count() as i32 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = String::from("a\r\nb\r\n");
    if s4.lines().filter(|l| *l == "a").count() as i32 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = String::from("a\n\nb");
    if s5.lines().filter(|l| l.len() == 0).count() as i32 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m\nn"),
    };
    if w.s.lines().filter(|l| *l == "n").count() as i32 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let s7: String = String::from(" p \n q \n");
    if s7.trim().lines().filter(|l| l.len() > 1).count() as i32 == 2 {
        r += bit;
    }
    bit = bit * 2;
    if "x\ny".lines().filter(|l| *l == "y").count() as i32 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let s9: String = String::from("apple\nbanana");
    if s9.lines().filter(|l| l.starts_with("ban")).count() as i32 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let s10: String = String::from("a\nbb\nc");
    if s10.lines().filter(|l| l.len() > 0).count() as i32 == 3 {
        r += bit;
    }
    r + n * 0
}
