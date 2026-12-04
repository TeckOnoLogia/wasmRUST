struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a,b,c");
    let mut c1: i32 = 0;
    let mut ok1: i32 = 0;
    for p in s1.split_terminator(",") {
        c1 += 1;
        if c1 == 1 && p == "a" {
            ok1 += 1;
        }
        if c1 == 3 && p == "c" {
            ok1 += 1;
        }
    }
    if c1 == 3 && ok1 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = String::from("a,b,");
    let mut c2: i32 = 0;
    for _p in s2.split_terminator(",") {
        c2 += 1;
    }
    if c2 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = String::new();
    let mut c3: i32 = 0;
    for _p in s3.split_terminator(",") {
        c3 += 1;
    }
    if c3 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = String::from(",,");
    let mut c4: i32 = 0;
    let mut e4: i32 = 0;
    for p in s4.split_terminator(",") {
        c4 += 1;
        if p.len() == 0 {
            e4 += 1;
        }
    }
    if c4 == 2 && e4 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = String::from("a");
    let mut c5: i32 = 0;
    for _p in s5.split_terminator(",") {
        c5 += 1;
    }
    if c5 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = String::from(",a");
    let mut c6: i32 = 0;
    for _p in s6.split_terminator(",") {
        c6 += 1;
    }
    if c6 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s7: String = String::from("a,,b");
    let mut c7: i32 = 0;
    for _p in s7.split_terminator(",") {
        c7 += 1;
    }
    if c7 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let s8: String = String::from("a--b--");
    let mut c8: i32 = 0;
    let mut ok8: i32 = 0;
    for p in s8.split_terminator("--") {
        c8 += 1;
        if c8 == 1 && p == "a" {
            ok8 += 1;
        }
        if c8 == 2 && p == "b" {
            ok8 += 1;
        }
    }
    if c8 == 2 && ok8 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m,n,"),
    };
    let mut c9: i32 = 0;
    for _p in w.s.split_terminator(",") {
        c9 += 1;
    }
    if c9 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s10: String = String::from(" a , b , ");
    let mut c10: i32 = 0;
    let mut ok10: i32 = 0;
    for p in s10.trim().split_terminator(",") {
        c10 += 1;
        if c10 == 1 && p == "a " {
            ok10 += 1;
        }
        if c10 == 2 && p == " b " {
            ok10 += 1;
        }
    }
    if c10 == 2 && ok10 == 2 {
        r += bit;
    }
    r + n * 0
}
