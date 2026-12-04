fn cut_len(s: &str) -> i32 {
    let mut out: i32 = -1;
    if let Some((a, b)) = s.rsplit_once(".") {
        out = a.len() as i32 * 10 + b.len() as i32;
    }
    out
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let s1: String = String::from("a,b,c");
    if let Some((a, b)) = s1.rsplit_once(",") {
        if a == "a,b" && b == "c" {
            r += bit;
        }
        bit = bit * 2;
        if b.len() == 1 {
            r += bit;
        }
    }
    bit = bit * 2;

    let sep: String = String::from("::");
    let s2: String = String::from("x::y::z");
    if let Some((a2, b2)) = s2.rsplit_once(&sep) {
        if a2 == "x::y" && b2 == "z" {
            r += bit;
        }
    }
    bit = bit * 2;

    let s3: String = String::from(",a");
    if let Some((a3, b3)) = s3.rsplit_once(",") {
        if a3 == "" && b3 == "a" {
            r += bit;
        }
    }
    bit = bit * 2;

    let s4: String = String::from("a,");
    if let Some((a4, b4)) = s4.rsplit_once(",") {
        if a4 == "a" && b4 == "" {
            r += bit;
        }
    }
    bit = bit * 2;

    let s5: String = String::from("aaaa");
    if let Some((a5, b5)) = s5.rsplit_once("aa") {
        if a5 == "aa" && b5 == "" {
            r += bit;
        }
    }
    bit = bit * 2;

    let s6: String = String::from("abc");
    if let Some((a6, b6)) = s6.rsplit_once(",") {
        if a6 == "" && b6 == "" {
            r += 1000;
        }
    } else {
        r += bit;
    }
    bit = bit * 2;

    let s7: String = String::from("");
    if let Some((a7, b7)) = s7.rsplit_once(",") {
        if a7 == "" && b7 == "" {
            r += 1000;
        }
    } else {
        r += bit;
    }
    bit = bit * 2;

    let s8: String = String::from("abc");
    if let Some((a8, b8)) = s8.rsplit_once("") {
        if a8 == "abc" && b8 == "" && a8.len() == 3 && b8.len() == 0 {
            r += bit;
        }
    }
    bit = bit * 2;

    let s9: String = String::from("aXbXc");
    if let Some((a9, b9)) = s9.rsplit_once("X") {
        if a9 == "aXb" && b9 == "c" {
            r += bit;
        }
    }
    bit = bit * 2;

    let s10: String = String::from("key = value");
    if let Some((a10, b10)) = s10.rsplit_once(" = ") {
        if a10 == "key" && b10 == "value" {
            r += bit;
        }
    }
    bit = bit * 2;

    let f: String = String::from("dir/readme.md");
    if cut_len(&f) == 102 {
        r += bit;
    }
    bit = bit * 2;

    let s11: String = String::from("1,2,3");
    if let Some((a11, b11)) = s11.rsplit_once(",") {
        if let Some((c11, d11)) = a11.rsplit_once(",") {
            if c11 == "1" && d11 == "2" && b11 == "3" {
                r += bit;
            }
        }
    }
    bit = bit * 2;

    let s12: String = String::from("one|two");
    if let Some((a12, b12)) = s12.rsplit_once("|") {
        if a12 == "one" && b12 == "two" {
            r += bit;
        }
    }
    bit = bit * 2;

    let s13: String = String::from("left:right:last");
    let mut ok13: i32 = 0;
    if let Some((a13, b13)) = s13.rsplit_once(":") {
        if a13 == "left:right" {
            ok13 += 1;
        }
        if b13 == "last" {
            ok13 += 1;
        }
    }
    if ok13 == 2 {
        r += bit;
    }
    bit = bit * 2;

    let s14: String = String::from("a,b");
    if let Some((a16, b16)) = s14.rsplit_once(",") {
        if a16 == "a" && b16 == "b" {
            r += bit;
        }
    }

    r + n * 0
}
