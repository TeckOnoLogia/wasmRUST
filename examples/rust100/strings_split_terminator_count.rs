struct W {
    s: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s1: String = String::from("a,b,");
    if s1.split_terminator(",").count() as i32 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s2: String = String::from("a,b");
    if s2.split_terminator(",").count() as i32 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = String::new();
    if s3.split_terminator(",").count() as i32 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let s4: String = String::from(",");
    if s4.split_terminator(",").count() as i32 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let s5: String = String::from(",,");
    if s5.split_terminator(",").count() as i32 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s6: String = String::from(",a");
    if s6.split_terminator(",").count() as i32 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s7: String = String::from("a,,b");
    if s7.split_terminator(",").count() as i32 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let s8: String = String::from("a--b--");
    if s8.split_terminator("--").count() as i32 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let w: W = W {
        s: String::from("m,n,"),
    };
    if w.s.split_terminator(",").count() as i32 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let s10: String = String::from(" a , b , ");
    if s10.trim().split_terminator(",").count() as i32 == 2 {
        r += bit;
    }
    r + n * 0
}
