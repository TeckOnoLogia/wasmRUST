struct Bag {
    text: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let s1: String = String::from("a bb ccc dddd");
    let t1: i32 = s1.split_whitespace().filter(|w| w.len() > 1).map(|w| w.len() as i32).sum();
    if t1 == 9 {
        r += bit;
    }
    bit = bit * 2;
    let t2: i32 = s1.split_whitespace().filter(|w| w.len() > 5).map(|w| w.len() as i32).sum();
    if t2 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let t3: i32 = s1.split_whitespace().filter(|w| w.len() > 0).map(|w| 1).sum();
    if t3 == 4 {
        r += bit;
    }
    bit = bit * 2;
    let t4: i32 = s1.split_whitespace().filter(|w| w.len() == 2).map(|w| w.len() as i32).sum();
    if t4 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let t5: i32 = s1.split_whitespace().filter(|w| w.len() >= 3).map(|w| w.len() as i32).sum();
    if t5 == 7 {
        r += bit;
    }
    bit = bit * 2;
    let t6: i32 = s1.split_whitespace().filter(|w| w.len() > 0).map(|w| (w.len() as i32) * 2).sum();
    if t6 == 20 {
        r += bit;
    }
    bit = bit * 2;
    let t7: i32 = s1.split_whitespace().filter(|w| w.len() > 1).map(|w| (w.len() as i32) * (w.len() as i32)).sum();
    if t7 == 29 {
        r += bit;
    }
    bit = bit * 2;

    let e: String = String::from("   \t ");
    let t8: i32 = e.split_whitespace().filter(|w| w.len() > 0).map(|w| w.len() as i32).sum();
    if t8 == 0 {
        r += bit;
    }
    bit = bit * 2;

    let t9: i64 = s1.split_whitespace().filter(|w| w.len() > 2).map(|w| w.len() as i64).sum();
    if t9 == 7 {
        r += bit;
    }
    bit = bit * 2;
    let t10: f64 = s1.split_whitespace().filter(|w| w.len() > 2).map(|w| w.len() as f64).sum();
    if t10 == 7.0 {
        r += bit;
    }
    bit = bit * 2;

    let bag: Bag = Bag {
        text: String::from("aa\tbbb\nc"),
    };
    let t11: i32 = bag.text.split_whitespace().filter(|w| w.len() >= 2).map(|w| (w.len() as i32) * 2).sum();
    if t11 == 10 {
        r += bit;
    }
    bit = bit * 2;

    let s2: String = String::from("x y z");
    let t12: i32 = s2.to_string().split_whitespace().filter(|w| w.len() == 1).map(|w| 1).sum();
    if t12 == 3 {
        r += bit;
    }
    bit = bit * 2;

    let solo: String = String::from("solo");
    let t13: i32 = solo.split_whitespace().filter(|w| w.len() > 0).map(|w| w.len() as i32).sum();
    if t13 == 4 {
        r += bit;
    }
    bit = bit * 2;

    let s3: String = String::from("one two three");
    let t14: i32 = s3.split_whitespace().filter(|w| w.len() > 3).map(|w| w.len() as i32).sum();
    if t14 == 5 {
        r += bit;
    }
    bit = bit * 2;

    let t15: i32 = s3.split_whitespace().filter(|w| w.len() > 10).map(|w| 1).sum();
    if t15 == 0 {
        r += bit;
    }

    r + n * 0
}
