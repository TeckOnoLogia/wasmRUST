struct Bag {
    text: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let s1: String = String::from("a bb ccc dddd");
    let t1: i32 = s1.split_whitespace().map(|w| w.len() as i32).sum();
    if t1 == 10 {
        r += bit;
    }
    bit = bit * 2;
    let t2: i32 = s1.split_whitespace().map(|w| 1).sum();
    if t2 == 4 {
        r += bit;
    }
    bit = bit * 2;
    let t3: i32 = s1.split_whitespace().map(|w| (w.len() as i32) * (w.len() as i32)).sum();
    if t3 == 30 {
        r += bit;
    }
    bit = bit * 2;
    let t4: i32 = s1.split_whitespace().map(|w| (w.len() as i32) * 2).sum();
    if t4 == 20 {
        r += bit;
    }
    bit = bit * 2;

    let e: String = String::from("");
    let t5: i32 = e.split_whitespace().map(|w| w.len() as i32).sum();
    if t5 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let w2: String = String::from("   \t\n ");
    let t6: i32 = w2.split_whitespace().map(|w| w.len() as i32).sum();
    if t6 == 0 {
        r += bit;
    }
    bit = bit * 2;

    let s2: String = String::from("aa\tbbb\nc");
    let t7: i32 = s2.split_whitespace().map(|w| w.len() as i32).sum();
    if t7 == 6 {
        r += bit;
    }
    bit = bit * 2;
    let s3: String = String::from("  a   b ");
    let t8: i32 = s3.split_whitespace().map(|w| w.len() as i32).sum();
    if t8 == 2 {
        r += bit;
    }
    bit = bit * 2;

    let t9: i64 = s1.split_whitespace().map(|w| w.len() as i64).sum();
    if t9 == 10 {
        r += bit;
    }
    bit = bit * 2;
    let t10: f64 = s1.split_whitespace().map(|w| w.len() as f64).sum();
    if t10 == 10.0 {
        r += bit;
    }
    bit = bit * 2;

    let bag: Bag = Bag {
        text: String::from("aa\tbbb\nc"),
    };
    let t11: i32 = bag.text.split_whitespace().map(|w| w.len() as i32).sum();
    if t11 == 6 {
        r += bit;
    }
    bit = bit * 2;

    let s4: String = String::from("x y");
    let t12: i32 = s4.to_string().split_whitespace().map(|w| w.len() as i32).sum();
    if t12 == 2 {
        r += bit;
    }
    bit = bit * 2;

    let solo: String = String::from("solo");
    let t13: i32 = solo.split_whitespace().map(|w| w.len() as i32).sum();
    if t13 == 4 {
        r += bit;
    }
    bit = bit * 2;

    let s5: String = String::from("one two three");
    let t14: i32 = s5.split_whitespace().map(|w| w.len() as i32).sum();
    if t14 == 11 {
        r += bit;
    }
    bit = bit * 2;
    let t15: i32 = s5.split_whitespace().map(|w| 1).sum();
    if t15 == 3 {
        r += bit;
    }

    r + n * 0
}
