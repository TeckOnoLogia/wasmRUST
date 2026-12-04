struct Bag {
    text: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let s1: String = String::from("a,b,c");
    let mut c1: i32 = 0;
    let mut l1: i32 = 0;
    let mut f1: i32 = 0;
    let mut g1: i32 = 0;
    for p in s1.rsplitn(2, ",") {
        c1 += 1;
        l1 += p.len() as i32;
        if c1 == 1 && p == "c" {
            f1 = 1;
        }
        if c1 == 2 && p == "a,b" {
            g1 = 1;
        }
    }
    if c1 == 2 {
        r += bit;
    }
    bit = bit * 2;
    if l1 == 4 {
        r += bit;
    }
    bit = bit * 2;
    if f1 == 1 {
        r += bit;
    }
    bit = bit * 2;
    if g1 == 1 {
        r += bit;
    }
    bit = bit * 2;

    let mut c2: i32 = 0;
    let mut hit2: i32 = 0;
    for p in s1.rsplitn(10, ",") {
        c2 += 1;
        if p == "b" {
            hit2 = 1;
        }
    }
    if c2 == 3 && hit2 == 1 {
        r += bit;
    }
    bit = bit * 2;

    let mut c3: i32 = 0;
    for _p in s1.rsplitn(0, ",") {
        c3 += 1;
    }
    if c3 == 0 {
        r += bit;
    }
    bit = bit * 2;

    let mut c4: i32 = 0;
    let mut l4: i32 = 0;
    for p in s1.rsplitn(1, ",") {
        c4 += 1;
        l4 += p.len() as i32;
    }
    if c4 == 1 && l4 == 5 {
        r += bit;
    }
    bit = bit * 2;

    let s2: String = String::from("a,b,");
    let mut c5: i32 = 0;
    let mut e5: i32 = 0;
    let mut b5: i32 = 0;
    for p in s2.rsplitn(5, ",") {
        c5 += 1;
        if c5 == 1 && p == "" {
            e5 = 1;
        }
        if c5 == 2 && p == "b" {
            b5 = 1;
        }
    }
    if c5 == 3 && e5 == 1 && b5 == 1 {
        r += bit;
    }
    bit = bit * 2;

    let e: String = String::from("");
    let mut c6: i32 = 0;
    let mut e6: i32 = 0;
    for p in e.rsplitn(3, ",") {
        c6 += 1;
        if p == "" {
            e6 = 1;
        }
    }
    if c6 == 1 && e6 == 1 {
        r += bit;
    }
    bit = bit * 2;

    let x: String = String::from("none");
    let mut c7: i32 = 0;
    let mut h7: i32 = 0;
    for p in x.rsplitn(4, ";") {
        c7 += 1;
        if p == "none" {
            h7 = 1;
        }
    }
    if c7 == 1 && h7 == 1 {
        r += bit;
    }
    bit = bit * 2;

    let bag: Bag = Bag {
        text: String::from("x::y::z"),
    };
    let mut c8: i32 = 0;
    let mut z8: i32 = 0;
    let mut y8: i32 = 0;
    for p in bag.text.rsplitn(2, "::") {
        c8 += 1;
        if c8 == 1 && p == "z" {
            z8 = 1;
        }
        if c8 == 2 && p == "x::y" {
            y8 = 1;
        }
    }
    if c8 == 2 && z8 == 1 && y8 == 1 {
        r += bit;
    }
    bit = bit * 2;

    let s3: String = String::from("one two three");
    let mut c9: i32 = 0;
    for p in s3.rsplitn(5, " ") {
        if p == "three" {
            break;
        }
        c9 += 1;
    }
    if c9 == 0 {
        r += bit;
    }
    bit = bit * 2;

    let s4: String = String::from(",a");
    let mut c10: i32 = 0;
    let mut a10: i32 = 0;
    let mut e10: i32 = 0;
    for p in s4.rsplitn(5, ",") {
        c10 += 1;
        if c10 == 1 && p == "a" {
            a10 = 1;
        }
        if c10 == 2 && p == "" {
            e10 = 1;
        }
    }
    if c10 == 2 && a10 == 1 && e10 == 1 {
        r += bit;
    }
    bit = bit * 2;

    let s5: String = String::from("aXbXc");
    let mut c11: i32 = 0;
    let mut s11: i32 = 0;
    for p in s5.rsplitn(3, "X") {
        c11 += 1;
        s11 += p.len() as i32;
    }
    if c11 == 3 && s11 == 3 {
        r += bit;
    }
    bit = bit * 2;

    let s6: String = String::from("a,b,c,d");
    let mut c12: i32 = 0;
    let mut d12: i32 = 0;
    for p in s6.rsplitn(2, ",") {
        c12 += 1;
        if c12 == 1 && p == "d" {
            d12 = 1;
        }
    }
    if c12 == 2 && d12 == 1 {
        r += bit;
    }
    bit = bit * 2;

    let sep: String = String::from(",");
    let mut c13: i32 = 0;
    for p in s6.rsplitn(3, &sep) {
        c13 += 1;
        if p == "b,c" {
            r += bit;
        }
    }
    bit = bit * 2;

    let s7: String = String::from("ab");
    let mut c14: i32 = 0;
    let mut h14: i32 = 0;
    for p in s7.rsplitn(2, "a") {
        c14 += 1;
        if c14 == 1 && p == "b" {
            h14 = 1;
        }
    }
    if c14 == 2 && h14 == 1 {
        r += bit;
    }
    bit = bit * 2;

    if c13 == 3 {
        r += bit;
    }

    r + n * 0
}
