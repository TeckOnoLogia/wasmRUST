struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a,b,,c");
    let v1: Vec<&str> = s1.split(",").collect();
    if v1.len() == 4 && v1[0] == "a" && v1[1] == "b" && v1[2] == "" && v1[3] == "c" {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = String::from("a,b,");
    let v2: Vec<&str> = s2.split(",").collect();
    if v2.len() == 3 && v2[2] == "" {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = String::new();
    let v3: Vec<&str> = s3.split(",").collect();
    if v3.len() == 1 && v3[0] == "" {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = String::from(",");
    let v4: Vec<&str> = s4.split(",").collect();
    if v4.len() == 2 && v4[0] == "" && v4[1] == "" {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = String::from("a--b--c");
    let v5: Vec<&str> = s5.split("--").collect();
    if v5.len() == 3 && v5[1] == "b" {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = String::from("a,b,");
    let v6: Vec<&str> = s6.split_terminator(",").collect();
    if v6.len() == 2 && v6[0] == "a" && v6[1] == "b" {
        r += bit;
    }
    bit = bit * 2;
    let s7: String = String::new();
    let v7: Vec<&str> = s7.split_terminator(",").collect();
    if v7.len() == 0 {
        r += bit;
    }
    bit = bit * 2;
    let s8: String = String::from(",,");
    let v8: Vec<&str> = s8.split_terminator(",").collect();
    if v8.len() == 2 && v8[0] == "" && v8[1] == "" {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m,n,"),
    };
    let v9: Vec<&str> = w.s.split(",").collect();
    if v9.len() == 3 && v9[0] == "m" && v9[2] == "" {
        r += bit;
    }
    bit = bit * 2;
    let s10: String = String::from(" a , b , ");
    let v10: Vec<&str> = s10.trim().split_terminator(",").collect();
    if v10.len() == 2 && v10[0] == "a " && v10[1] == " b " {
        r += bit;
    }
    r + n * 0
}
