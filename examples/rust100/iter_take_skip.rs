#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    let mut k: i32 = 0;
    while k < 6 {
        v.push(k);
        k = k + 1;
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let mut s1: i32 = 0;
    for x in v.iter().take(2) {
        s1 = s1 + x;
    }
    if s1 == 1 { r = r + bit; } bit = bit * 2;
    let mut s2: i32 = 0;
    for x in v.iter().skip(3) {
        s2 = s2 + x;
    }
    if s2 == 12 { r = r + bit; } bit = bit * 2;
    let mut s3: i32 = 0;
    for x in v.iter().skip(1).take(2) {
        s3 = s3 + x;
    }
    if s3 == 3 { r = r + bit; } bit = bit * 2;
    let mut s4: i32 = 0;
    for x in v.iter().take(4).skip(1) {
        s4 = s4 + x;
    }
    if s4 == 6 { r = r + bit; } bit = bit * 2;
    let mut s5: i32 = 0;
    for x in v.iter().take(n as usize) {
        s5 = s5 + 1;
    }
    if s5 == n { r = r + bit; } bit = bit * 2;
    let mut s6: i32 = 0;
    for x in v.iter().take(0) {
        s6 = s6 + x;
    }
    if s6 == 0 { r = r + bit; } bit = bit * 2;
    let mut s7: i32 = 0;
    for x in v.iter().skip(100) {
        s7 = s7 + 1;
    }
    if s7 == 0 { r = r + bit; } bit = bit * 2;
    let mut s8: i32 = 0;
    for x in v.iter().take(100) {
        s8 = s8 + 1;
    }
    if s8 == 6 { r = r + bit; } bit = bit * 2;
    let mut names: Vec<String> = Vec::new();
    names.push("a".to_string());
    names.push("b".to_string());
    names.push("c".to_string());
    let mut s9: i32 = 0;
    for x in names.iter().skip(1).take(1) {
        if x == "b" { s9 = 1; }
    }
    if s9 == 1 { r = r + bit; } bit = bit * 2;
    let mut s10: i32 = 0;
    for x in v.iter().skip(2) {
        s10 = s10 + 1;
    }
    if s10 == 4 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
