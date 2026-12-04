struct Bag {
    text: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let s1: String = String::from("a bb ccc dddd");
    let v1: Vec<&str> = s1.split_whitespace().filter(|w| w.len() > 2).collect();
    if v1.len() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if v1[0] == "ccc" && v1[1] == "dddd" {
        r += bit;
    }
    bit = bit * 2;

    let s2: String = String::from("x y x z x");
    let v2: Vec<&str> = s2.split_whitespace().filter(|w| *w == "x").collect();
    if v2.len() == 3 {
        r += bit;
    }
    bit = bit * 2;
    if v2[0] == "x" && v2[2] == "x" {
        r += bit;
    }
    bit = bit * 2;
    let v2a: Vec<&str> = s2.split_whitespace().filter(|w| w.len() > 0).collect();
    if v2a.len() == 5 {
        r += bit;
    }
    bit = bit * 2;

    let e: String = String::from("   \t ");
    let v3: Vec<&str> = e.split_whitespace().filter(|w| w.len() > 0).collect();
    if v3.len() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let bag: Bag = Bag {
        text: String::from("  aa b   ccc "),
    };
    let v4: Vec<&str> = bag.text.split_whitespace().filter(|w| w.len() >= 2).collect();
    if v4.len() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if v4[0] == "aa" && v4[1] == "ccc" {
        r += bit;
    }
    bit = bit * 2;

    let s5: String = String::from("aa\tbb\ncc");
    let v5: Vec<&str> = s5.split_whitespace().filter(|w| w.len() == 2).collect();
    if v5.len() == 3 {
        r += bit;
    }
    bit = bit * 2;

    let s6: String = String::from("ab cd ef");
    let v6: Vec<&str> = s6.split_whitespace().filter(|w| w.len() > 5).collect();
    if v6.len() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let s7: String = String::from("solo");
    let v7: Vec<&str> = s7.split_whitespace().filter(|w| w.len() == 4).collect();
    if v7.len() == 1 && v7[0] == "solo" {
        r += bit;
    }
    bit = bit * 2;

    let s8: String = String::from("a, b.");
    let v8: Vec<&str> = s8.split_whitespace().filter(|w| *w == "a,").collect();
    if v8.len() == 1 && v8[0] == "a," {
        r += bit;
    }
    bit = bit * 2;

    let s9: String = String::from("r r r r r");
    let v9: Vec<&str> = s9.split_whitespace().filter(|w| *w == "r").collect();
    if v9.len() == 5 {
        r += bit;
    }
    bit = bit * 2;

    let s10: String = String::from(" lead trail ");
    let v10: Vec<&str> = s10.split_whitespace().filter(|w| w.len() == 4).collect();
    if v10.len() == 1 && v10[0] == "lead" {
        r += bit;
    }
    bit = bit * 2;

    let s11: String = String::from("alpha beta gamma beta");
    let v11: Vec<&str> = s11.split_whitespace().filter(|w| w.len() == 4).collect();
    if v11.len() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if v11[0] == "beta" && v11[1] == "beta" {
        r += bit;
    }
    bit = bit * 2;

    let mut sum: i32 = 0;
    let mut i: i32 = 0;
    while i < v1.len() as i32 {
        let w: &str = v1[i as usize];
        sum += w.len() as i32;
        i += 1;
    }
    if sum == 7 {
        r += bit;
    }
    bit = bit * 2;

    let mut cnt: i32 = 0;
    let mut j: i32 = 0;
    while j < v9.len() as i32 {
        let w: &str = v9[j as usize];
        if w == "r" {
            cnt += 1;
        }
        j += 1;
    }
    if cnt == 5 {
        r += bit;
    }

    r + n * 0
}
