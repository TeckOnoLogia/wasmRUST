struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a\nbb\nc");
    if let Some(i) = s1.lines().position(|l| l == "bb") {
        if i as i32 == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    let mut hit2: i32 = 0;
    if let Some(i2) = s1.lines().position(|l| l == "z") {
        hit2 = i2 as i32;
    } else {
        hit2 = -1;
    }
    if hit2 == -1 {
        r += bit;
    }
    bit = bit * 2;
    let o3 = s1.lines().position(|l| l.len() == 2);
    let mut v3: i32 = -1;
    if let Some(i3) = o3 {
        v3 = i3 as i32;
    }
    if v3 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let o4: Option<usize> = s1.lines().position(|l| l == "c");
    let mut v4: i32 = -1;
    if let Some(i4) = o4 {
        v4 = i4 as i32;
    }
    if v4 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let u5: i32 = s1.lines().position(|l| l == "z").unwrap_or(99) as i32;
    if u5 == 99 {
        r += bit;
    }
    bit = bit * 2;
    let u6: i32 = s1.lines().position(|l| l == "a").unwrap_or(99) as i32;
    if u6 == 0 {
        r += bit;
    }
    bit = bit * 2;
    if s1.lines().position(|l| l == "bb").is_some() {
        r += bit;
    }
    bit = bit * 2;
    if s1.lines().position(|l| l == "z").is_none() {
        r += bit;
    }
    bit = bit * 2;
    let u8: i32 = s1.lines().position(|l| l == "c").unwrap() as i32;
    if u8 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s9: String = String::from("a\r\nb\r\n");
    if let Some(i9) = s9.lines().position(|l| l == "b") {
        if i9 as i32 == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    let s10: String = String::new();
    if s10.lines().position(|l| l.len() == 0).is_none() {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m\nnn\n"),
    };
    if let Some(i11) = w.s.lines().position(|l| l.len() == 2) {
        if i11 as i32 == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    let s12: String = String::from("  p \n q \n");
    if let Some(i12) = s12.trim().lines().position(|l| l.len() > 2) {
        if i12 as i32 == 0 {
            r += bit;
        }
    }
    r + n * 0
}
