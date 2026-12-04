struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a,bb,ccc");
    let t1: i32 = s1.split(",").map(|p| p.len() as i32).sum();
    if t1 == 6 {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = String::from("a,");
    let t2: i32 = s2.split(",").map(|p| p.len() as i32).sum();
    if t2 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = String::new();
    let t3: i32 = s3.split(",").map(|p| p.len() as i32).sum();
    if t3 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = String::from("a,bb,");
    let t4: i32 = s4.split_terminator(",").map(|p| p.len() as i32).sum();
    if t4 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = String::new();
    let t5: i32 = s5.split_terminator(",").map(|p| p.len() as i32).sum();
    if t5 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = String::from("a::bb::c");
    let t6: i32 = s6.split("::").map(|p| p.len() as i32).sum();
    if t6 == 4 {
        r += bit;
    }
    bit = bit * 2;
    let v7: Vec<i32> = s1.split(",").map(|p| p.len() as i32).collect();
    if v7.len() == 3 && v7[0] == 1 && v7[1] == 2 && v7[2] == 3 {
        r += bit;
    }
    bit = bit * 2;
    let v8: Vec<String> = s1.split(",").map(|p| p.to_string()).collect();
    if v8.len() == 3 && v8[0] == "a" && v8[1] == "bb" && v8[2] == "ccc" {
        r += bit;
    }
    bit = bit * 2;
    let v9: Vec<i32> = s4.split_terminator(",").map(|p| p.len() as i32).collect();
    if v9.len() == 2 && v9[0] == 1 && v9[1] == 2 {
        r += bit;
    }
    bit = bit * 2;
    let v10: Vec<i32> = s5.split_terminator(",").map(|p| p.len() as i32).collect();
    if v10.len() == 0 {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m,nn,"),
    };
    let t11: i32 = w.s.split(",").map(|p| p.len() as i32).sum();
    if t11 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let s12: String = String::from(" a , bb ");
    let t12: i32 = s12.trim().split(",").map(|p| p.len() as i32).sum();
    if t12 == 5 {
        r += bit;
    }
    bit = bit * 2;
    let t13: i64 = s1.split(",").map(|p| p.len() as i64).sum();
    if t13 == 6 {
        r += bit;
    }
    r + n * 0
}
