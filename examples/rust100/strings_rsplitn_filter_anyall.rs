struct Bag {
    text: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let s1: String = String::from("a,b,c");
    let c1: i32 = s1.rsplitn(2, ",").count() as i32;
    if c1 == 2 {
        r += bit;
    }
    bit = bit * 2;
    let c2: i32 = s1.rsplitn(10, ",").count() as i32;
    if c2 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let c3: i32 = s1.rsplitn(0, ",").count() as i32;
    if c3 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let c4: i32 = s1.rsplitn(1, ",").count() as i32;
    if c4 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let c5: i32 = s1.rsplitn(5, ";").count() as i32;
    if c5 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let sn: i32 = s1.splitn(2, ",").count() as i32;
    if sn == c1 {
        r += bit;
    }
    bit = bit * 2;
    let e: String = String::from("");
    let ce1: i32 = e.rsplitn(3, ",").count() as i32;
    if ce1 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let ce2: i32 = e.rsplitn(0, ",").count() as i32;
    if ce2 == 0 {
        r += bit;
    }
    bit = bit * 2;

    let s2: String = String::from("a bb ccc");
    if s2.split_whitespace().filter(|w| w.len() == 2).any(|w| w == "bb") {
        r += bit;
    }
    bit = bit * 2;
    if !(s2.split_whitespace().filter(|w| w.len() > 5).any(|w| w.len() > 0)) {
        r += bit;
    }
    bit = bit * 2;
    if !(s2.split_whitespace().filter(|w| w.len() > 0).all(|w| w.len() > 1)) {
        r += bit;
    }
    bit = bit * 2;
    if s2.split_whitespace().filter(|w| w.len() >= 2).all(|w| w.len() >= 2) {
        r += bit;
    }
    bit = bit * 2;

    let bag: Bag = Bag {
        text: String::from("  x  y  "),
    };
    if bag.text.split_whitespace().filter(|w| w.len() == 1).all(|w| w == "x" || w == "y") {
        r += bit;
    }
    bit = bit * 2;

    let ws: String = String::from("   \t ");
    if !(ws.split_whitespace().filter(|w| w.len() > 0).any(|w| w.len() > 0)) {
        r += bit;
    }
    bit = bit * 2;
    if ws.split_whitespace().filter(|w| w.len() > 0).all(|w| w.len() > 0) {
        r += bit;
    }
    bit = bit * 2;

    let solo: String = String::from("solo");
    if solo.split_whitespace().filter(|w| w.len() == 4).any(|w| w == "solo") {
        r += bit;
    }
    bit = bit * 2;
    if solo.split_whitespace().filter(|w| w.len() == 4).all(|w| w.len() == 4) {
        r += bit;
    }

    r + n * 0
}
