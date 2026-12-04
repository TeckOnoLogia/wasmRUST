struct Bag {
    text: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let s1: String = String::from("  alpha  beta   gamma ");
    let mut c1: i32 = 0;
    let mut l1: i32 = 0;
    for w in s1.split_whitespace() {
        c1 += 1;
        l1 += w.len() as i32;
    }
    if c1 == 3 {
        r += bit;
    }
    bit = bit * 2;
    if l1 == 14 {
        r += bit;
    }
    bit = bit * 2;

    let bag: Bag = Bag {
        text: String::from("a\tb\nc\rd  e"),
    };
    let mut c2: i32 = 0;
    for w in bag.text.split_whitespace() {
        c2 += 1;
    }
    if c2 == 5 {
        r += bit;
    }
    bit = bit * 2;

    let s3: String = String::from("one two three four");
    let mut c3: i32 = 0;
    for w in s3.split_whitespace() {
        if w == "three" {
            break;
        }
        c3 += 1;
    }
    if c3 == 2 {
        r += bit;
    }
    bit = bit * 2;

    let e: String = String::from("   \t ");
    let mut c4: i32 = 7;
    for _w in e.split_whitespace() {
        c4 += 1;
    }
    if c4 == 7 {
        r += bit;
    }
    bit = bit * 2;

    let s5: String = String::from("aa b cc");
    let mut v5: Vec<&str> = Vec::new();
    for w in s5.split_whitespace() {
        v5.push(w);
    }
    if v5.len() == 3 {
        r += bit;
    }
    bit = bit * 2;
    let mut q: i32 = 0;
    let mut i: i32 = 0;
    while i < v5.len() as i32 {
        let x: &str = v5[i as usize];
        q += x.len() as i32;
        i += 1;
    }
    if q == 5 {
        r += bit;
    }
    bit = bit * 2;
    if v5[0] == "aa" && v5[2] == "cc" {
        r += bit;
    }
    bit = bit * 2;

    let s6: String = String::from("x, y.");
    let mut c6: i32 = 0;
    let mut hit: i32 = 0;
    for w in s6.split_whitespace() {
        c6 += 1;
        if w == "x," {
            hit += 1;
        }
    }
    if c6 == 2 && hit == 1 {
        r += bit;
    }
    bit = bit * 2;

    let s7: String = String::from("single");
    let mut c7: i32 = 0;
    for w in s7.split_whitespace() {
        c7 += 1;
    }
    if c7 == 1 {
        r += bit;
    }
    bit = bit * 2;

    let s8: String = String::from("r r r r r");
    let mut c8: i32 = 0;
    for w in s8.split_whitespace() {
        if w == "r" {
            c8 += 1;
        }
    }
    if c8 == 5 {
        r += bit;
    }
    bit = bit * 2;

    let s9: String = String::from("a b c");
    let mut c9: i32 = 0;
    for w in s9.to_string().split_whitespace() {
        c9 += 1;
    }
    if c9 == 3 {
        r += bit;
    }
    bit = bit * 2;

    let s10: String = String::from("z y x");
    let mut c10: i32 = 0;
    for w in s10.split_whitespace() {
        if w == "z" {
            break;
        }
        c10 += 1;
    }
    if c10 == 0 {
        r += bit;
    }
    bit = bit * 2;

    let s11: String = String::from("ab cd ef");
    let mut c11: i32 = 0;
    let mut l11: i32 = 0;
    for w in s11.split_whitespace() {
        c11 += 1;
        l11 += w.len() as i32;
    }
    if c11 == 3 && l11 == 6 {
        r += bit;
    }
    bit = bit * 2;

    let s12: String = String::from("");
    let mut c12: i32 = 9;
    for w in s12.split_whitespace() {
        c12 += 1;
    }
    if c12 == 9 {
        r += bit;
    }
    bit = bit * 2;

    let s13: String = String::from("tab\tsep");
    let s14: String = String::from("  lead");
    let s15: String = String::from("trail  ");
    let mut c13: i32 = 0;
    let mut c14: i32 = 0;
    let mut c15: i32 = 0;
    for w in s13.split_whitespace() {
        c13 += 1;
    }
    for w in s14.split_whitespace() {
        c14 += 1;
    }
    for w in s15.split_whitespace() {
        c15 += 1;
    }
    if c13 == 2 && c14 == 1 && c15 == 1 {
        r += bit;
    }

    r + n * 0
}
