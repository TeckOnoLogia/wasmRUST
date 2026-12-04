struct Bag {
    text: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let s1: String = String::from("  alpha  beta   gamma ");
    let v1: Vec<&str> = s1.split_whitespace().collect();
    if v1.len() == 3 {
        r += bit;
    }
    bit = bit * 2;
    let c1: i32 = s1.split_whitespace().count() as i32;
    if v1.len() as i32 == c1 {
        r += bit;
    }
    bit = bit * 2;
    if v1[0] == "alpha" && v1[1] == "beta" && v1[2] == "gamma" {
        r += bit;
    }
    bit = bit * 2;

    let s2: String = String::from("");
    let v2: Vec<&str> = s2.split_whitespace().collect();
    if v2.len() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let s3: String = String::from("   \t\n\r ");
    let v3: Vec<&str> = s3.split_whitespace().collect();
    if v3.len() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let s4: String = String::from("solo");
    let v4: Vec<&str> = s4.split_whitespace().collect();
    if v4.len() == 1 && v4[0] == "solo" {
        r += bit;
    }
    bit = bit * 2;

    let s5: String = String::from("a\tb\nc\rd  e");
    let v5: Vec<&str> = s5.split_whitespace().collect();
    if v5.len() == 5 {
        r += bit;
    }
    bit = bit * 2;
    let mut sum: i32 = 0;
    let mut i: i32 = 0;
    while i < v5.len() as i32 {
        let w: &str = v5[i as usize];
        sum += w.len() as i32;
        i += 1;
    }
    if sum == 5 {
        r += bit;
    }
    bit = bit * 2;

    let s6: String = String::from(" (x) ");
    let v6: Vec<&str> = s6.split_whitespace().collect();
    if v6.len() == 1 && v6[0] == "(x)" {
        r += bit;
    }
    bit = bit * 2;

    let s7: String = String::from("a   b");
    let v7: Vec<&str> = s7.split_whitespace().collect();
    if v7.len() == 2 && v7[0] == "a" && v7[1] == "b" {
        r += bit;
    }
    bit = bit * 2;

    let bag: Bag = Bag {
        text: String::from("one two three"),
    };
    let v8: Vec<&str> = bag.text.split_whitespace().collect();
    if v8.len() == 3 && v8[2] == "three" {
        r += bit;
    }
    bit = bit * 2;

    let s9: String = String::from("a a a a a");
    let v9: Vec<&str> = s9.split_whitespace().collect();
    if v9.len() == 5 {
        r += bit;
    }
    bit = bit * 2;

    let mut cnt: i32 = 0;
    let mut j: i32 = 0;
    while j < v9.len() as i32 {
        let w: &str = v9[j as usize];
        if w == "a" {
            cnt += 1;
        }
        j += 1;
    }
    if cnt == 5 {
        r += bit;
    }
    bit = bit * 2;

    let s10: String = String::from("rust wasm 100%");
    let v10: Vec<&str> = s10.split_whitespace().collect();
    if v10.len() == 3 && v10[2] == "100%" {
        r += bit;
    }
    bit = bit * 2;

    let s11: String = String::from("a_1  b2");
    let v11: Vec<&str> = s11.split_whitespace().collect();
    if v11.len() == 2 && v11[0] == "a_1" && v11[1] == "b2" {
        r += bit;
    }
    bit = bit * 2;

    let s12: String = String::from("x");
    let v12: Vec<&str> = s12.split_whitespace().collect();
    let w12: &str = v12[0];
    if v12.len() == 1 && w12.len() == 1 {
        r += bit;
    }

    r + n * 0
}
