struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a\nb\nc");
    let v1: Vec<&str> = s1.lines().collect();
    if v1.len() == 3 && v1[0] == "a" && v1[2] == "c" {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = String::from("a\nb\n");
    let v2: Vec<&str> = s2.lines().collect();
    if v2.len() == 2 && v2[1] == "b" {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = String::new();
    let v3: Vec<&str> = s3.lines().collect();
    if v3.len() == 0 {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = String::from("a\r\nb\r\n");
    let v4: Vec<&str> = s4.lines().collect();
    if v4.len() == 2 && v4[0] == "a" && v4[1] == "b" {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = String::from("a\n\nb");
    let v5: Vec<&str> = s5.lines().collect();
    if v5.len() == 3 && v5[1] == "" && v5[2] == "b" {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = String::from("one");
    let v6: Vec<&str> = s6.lines().collect();
    if v6.len() == 1 && v6[0] == "one" {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m\nn"),
    };
    let v7: Vec<&str> = w.s.lines().collect();
    if v7.len() == 2 && v7[0] == "m" && v7[1] == "n" {
        r += bit;
    }
    bit = bit * 2;
    let s8: String = String::from(" p \n q \n");
    let v8: Vec<&str> = s8.trim().lines().collect();
    if v8.len() == 2 && v8[0] == "p " && v8[1] == " q" {
        r += bit;
    }
    bit = bit * 2;
    let v9: Vec<&str> = "x\ny".lines().collect();
    if v9.len() == 2 && v9[0] == "x" && v9[1] == "y" {
        r += bit;
    }
    r + n * 0
}
