struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a\nbb\nc");
    let v1: Vec<&str> = s1.lines().filter(|l| l.len() == 2).collect();
    if v1.len() == 1 && v1[0] == "bb" {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = String::new();
    let v2: Vec<&str> = s2.lines().filter(|l| l.len() > 0).collect();
    if v2.len() == 0 {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = String::from("a\r\nb\r\n");
    let v3: Vec<&str> = s3.lines().filter(|l| *l == "a").collect();
    if v3.len() == 1 && v3[0] == "a" {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = String::from("a\n\nb");
    let v4: Vec<&str> = s4.lines().filter(|l| l.len() == 0).collect();
    if v4.len() == 1 && v4[0] == "" {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m\nn"),
    };
    let v5: Vec<&str> = w.s.lines().filter(|l| *l == "n").collect();
    if v5.len() == 1 && v5[0] == "n" {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = String::from(" p \n q \n");
    let v6: Vec<&str> = s6.trim().lines().filter(|l| l.len() > 1).collect();
    if v6.len() == 2 {
        r += bit;
    }
    bit = bit * 2;
    let v7: Vec<&str> = "x\ny".lines().filter(|l| *l == "y").collect();
    if v7.len() == 1 && v7[0] == "y" {
        r += bit;
    }
    bit = bit * 2;
    let s8: String = String::from("apple\nbanana");
    let v8: Vec<&str> = s8.lines().filter(|l| l.starts_with("ban")).collect();
    if v8.len() == 1 && v8[0] == "banana" {
        r += bit;
    }
    bit = bit * 2;
    let s9: String = String::from("a\nbb\nc");
    let v9: Vec<&str> = s9.lines().filter(|l| l.len() > 0).collect();
    if v9.len() == 3 {
        r += bit;
    }
    bit = bit * 2;
    let s10: String = String::from("a\nbb\nc");
    let v10: Vec<&str> = s10.lines().filter(|l| l.len() > 5).collect();
    if v10.len() == 0 {
        r += bit;
    }
    r + n * 0
}
