struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a\nb\nc");
    let mut c1: i32 = 0;
    let mut l1: i32 = 0;
    for l in s1.lines() {
        c1 += 1;
        l1 += l.len() as i32;
    }
    if c1 == 3 && l1 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = String::from("a\nb\n");
    let mut c2: i32 = 0;
    for _l in s2.lines() {
        c2 += 1;
    }
    if c2 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = String::new();
    let mut c3: i32 = 0;
    for _l in s3.lines() {
        c3 += 1;
    }
    if c3 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = String::from("\n");
    let mut c4: i32 = 0;
    let mut e4: i32 = 0;
    for l in s4.lines() {
        c4 += 1;
        if l.len() == 0 {
            e4 += 1;
        }
    }
    if c4 == 1 && e4 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = String::from("a\r\nb\r\n");
    let mut c5: i32 = 0;
    let mut ok5: i32 = 0;
    for l in s5.lines() {
        c5 += 1;
        if c5 == 1 && l == "a" {
            ok5 += 1;
        }
        if c5 == 2 && l == "b" {
            ok5 += 1;
        }
    }
    if c5 == 2 && ok5 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = String::from("a\n\nb");
    let mut c6: i32 = 0;
    let mut e6: i32 = 0;
    for l in s6.lines() {
        c6 += 1;
        if c6 == 2 && l.len() == 0 {
            e6 = 1;
        }
    }
    if c6 == 3 && e6 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let s7: String = String::from(" x \n y ");
    let mut c7: i32 = 0;
    let mut ok7: i32 = 0;
    for l in s7.lines() {
        c7 += 1;
        if c7 == 1 && l == " x " {
            ok7 += 1;
        }
        if c7 == 2 && l == " y " {
            ok7 += 1;
        }
    }
    if c7 == 2 && ok7 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s8: String = String::from("x\r");
    let mut c8: i32 = 0;
    let mut ok8: i32 = 0;
    for l in s8.lines() {
        c8 += 1;
        if l == "x" {
            ok8 = 1;
        }
    }
    if c8 == 1 && ok8 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m\nn"),
    };
    let mut c9: i32 = 0;
    let mut first9: String = String::new();
    for l in w.s.lines() {
        c9 += 1;
        if c9 == 1 {
            first9 = l.to_string();
        }
    }
    if c9 == 2 && first9 == "m" {
        r += bit;
    }
    r + n * 0
}
