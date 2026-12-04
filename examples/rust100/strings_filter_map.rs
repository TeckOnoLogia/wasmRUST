struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a\nbb\nccc");
    let t1: i32 = s1.lines().filter(|l| l.len() > 1).map(|l| l.len() as i32).sum();
    if t1 == 5 {
        r += bit;
    }
    bit = bit * 2;
    let v2: Vec<i32> = s1.lines().filter(|l| l.len() > 1).map(|l| l.len() as i32).collect();
    if v2.len() == 2 && v2[0] == 2 && v2[1] == 3 {
        r += bit;
    }
    bit = bit * 2;
    let v3: Vec<String> = s1.lines().filter(|l| l.len() > 1).map(|l| l.to_string()).collect();
    if v3.len() == 2 && v3[0] == "bb" && v3[1] == "ccc" {
        r += bit;
    }
    bit = bit * 2;
    let t4: i32 = s1.lines().filter(|l| l.len() > 0).map(|l| l.len() as i32).sum();
    if t4 == 6 {
        r += bit;
    }
    bit = bit * 2;
    let t5: i32 = s1.lines().filter(|l| l.len() > 9).map(|l| l.len() as i32).sum();
    if t5 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = String::from("a\r\nbb\r\n");
    let t6: i32 = s6.lines().filter(|l| l.len() > 0).map(|l| l.len() as i32).sum();
    if t6 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let s7: String = String::new();
    let t7: i32 = s7.lines().filter(|l| l.len() > 0).map(|l| l.len() as i32).sum();
    if t7 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m\nnn\n"),
    };
    let t8: i32 = w.s.lines().filter(|l| l.len() > 0).map(|l| l.len() as i32).sum();
    if t8 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let s9: String = String::from("  p \n qq \n");
    let v9: Vec<String> = s9.trim().lines().filter(|l| l.len() > 1).map(|l| l.to_string()).collect();
    if v9.len() == 2 && v9[0] == "p " && v9[1] == " qq" {
        r += bit;
    }
    bit = bit * 2;
    let s10: String = String::from("abc");
    let t10: i32 = s10.split(",").filter(|p| p.len() > 1).map(|p| p.len() as i32).sum();
    if t10 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let s11: String = String::from("a,bb,ccc");
    let t11: i32 = s11.split(",").filter(|p| p.len() > 1).map(|p| p.len() as i32).sum();
    if t11 == 5 {
        r += bit;
    }
    bit = bit * 2;
    let v12: Vec<String> = s11.split(",").filter(|p| p.len() > 1).map(|p| p.to_string()).collect();
    if v12.len() == 2 && v12[0] == "bb" && v12[1] == "ccc" {
        r += bit;
    }
    bit = bit * 2;
    let s13: String = String::from("a,bb,");
    let t13: i32 = s13.split_terminator(",").filter(|p| p.len() > 0).map(|p| p.len() as i32).sum();
    if t13 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let s14: String = String::from("a::bb::c");
    let t14: i32 = s14.split("::").filter(|p| p.len() == 1).map(|p| p.len() as i32 * 10).sum();
    if t14 == 20 {
        r += bit;
    }
    bit = bit * 2;
    let s15: String = String::new();
    let t15: i32 = s15.split_terminator(",").filter(|p| p.len() > 0).map(|p| p.len() as i32).sum();
    if t15 == 0 {
        r += bit;
    }
    r + n * 0
}
