struct Bag {
    text: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let s1: String = String::from("a bb ccc dddd");
    let c1: i32 = s1.split_whitespace().filter(|w| w.len() > 2).count() as i32;
    if c1 == 2 {
        r += bit;
    }
    bit = bit * 2;

    let s2: String = String::from("x y x z x");
    let c2: i32 = s2.split_whitespace().filter(|w| *w == "x").count() as i32;
    if c2 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let c2a: i32 = s2.split_whitespace().filter(|w| w.len() > 0).count() as i32;
    if c2a == 5 {
        r += bit;
    }
    bit = bit * 2;

    let bag: Bag = Bag {
        text: String::from("  aa b   ccc "),
    };
    let c3: i32 = bag.text.split_whitespace().filter(|w| w.len() >= 2).count() as i32;
    if c3 == 2 {
        r += bit;
    }
    bit = bit * 2;

    let e: String = String::from("   \t ");
    let c4: i32 = e.split_whitespace().filter(|w| w.len() > 0).count() as i32;
    if c4 == 0 {
        r += bit;
    }
    bit = bit * 2;

    let s5: String = String::from("ab cd");
    let c5: i32 = s5.split_whitespace().filter(|w| w.len() > 0).count() as i32;
    if c5 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let c5b: i32 = s5.split_whitespace().filter(|w| w.len() > 5).count() as i32;
    if c5b == 0 {
        r += bit;
    }
    bit = bit * 2;

    let s6: String = String::from("alpha beta gamma beta");
    let c6: i32 = s6.split_whitespace().filter(|w| *w == "beta").count() as i32;
    if c6 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let c6a: i32 = s6.split_whitespace().filter(|w| w.len() == 4).count() as i32;
    if c6a == 2 {
        r += bit;
    }
    bit = bit * 2;
    let c6b: i32 = s6.split_whitespace().filter(|w| w.len() > 0).count() as i32;
    if c6b == 4 {
        r += bit;
    }
    bit = bit * 2;

    let s7: String = String::from("aa\tbb\ncc");
    let c7: i32 = s7.split_whitespace().filter(|w| w.len() == 2).count() as i32;
    if c7 == 3 {
        r += bit;
    }
    bit = bit * 2;

    let s8: String = String::from("alpha beta");
    let c8: i32 = s8.to_string().split_whitespace().filter(|w| w.len() == 5).count() as i32;
    if c8 == 1 {
        r += bit;
    }
    bit = bit * 2;

    let s9: String = String::from("a, b.");
    let c9: i32 = s9.split_whitespace().filter(|w| *w == "a,").count() as i32;
    if c9 == 1 {
        r += bit;
    }
    bit = bit * 2;

    let s10: String = String::from("r r r r r");
    let c10: i32 = s10.split_whitespace().filter(|w| *w == "r").count() as i32;
    if c10 == 5 {
        r += bit;
    }
    bit = bit * 2;

    let s11: String = String::from("solo");
    let c11: i32 = s11.split_whitespace().filter(|w| w.len() == 4).count() as i32;
    if c11 == 1 {
        r += bit;
    }
    bit = bit * 2;

    let s12: String = String::from(" lead trail ");
    let c12: i32 = s12.split_whitespace().filter(|w| w.len() == 4).count() as i32;
    if c12 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let c12b: i32 = s12.split_whitespace().filter(|w| w.len() == 5).count() as i32;
    if c12b == 1 {
        r += bit;
    }

    r + n * 0
}
