#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let a1: Vec<u8> = vec![104, 105];
    let s1: String = String::from_utf8(a1).unwrap();
    if s1 == "hi" {
        r += bit;
    }
    bit = bit * 2;
    let a2: Vec<u8> = vec![104, 105];
    if String::from_utf8(a2).unwrap().len() == 2 {
        r += bit;
    }
    bit = bit * 2;
    let mut a3: Vec<u8> = Vec::new();
    a3.push(195);
    a3.push(169);
    let s3: String = String::from_utf8(a3).unwrap();
    let b3 = s3.as_bytes();
    if s3.len() == 2 && b3[0] == 195 && b3[1] == 169 {
        r += bit;
    }
    bit = bit * 2;
    let mut a4: Vec<u8> = Vec::new();
    a4.push(240);
    a4.push(159);
    a4.push(152);
    a4.push(128);
    let s4: String = String::from_utf8(a4).unwrap();
    let b4 = s4.as_bytes();
    if s4.len() == 4 && b4[0] == 240 && b4[3] == 128 {
        r += bit;
    }
    bit = bit * 2;
    let mut a5: Vec<u8> = Vec::new();
    a5.push(128);
    let s5: String = String::from_utf8(a5).unwrap_or(String::from("fb"));
    if s5 == "fb" {
        r += bit;
    }
    bit = bit * 2;
    let mut a6: Vec<u8> = Vec::new();
    a6.push(128);
    let s6: String = String::from_utf8(a6).unwrap_or_default();
    if s6.len() == 0 {
        r += bit;
    }
    bit = bit * 2;
    let mut a7: Vec<u8> = Vec::new();
    a7.push(226);
    a7.push(130);
    let s7: String = String::from_utf8(a7).unwrap_or(String::from("fb"));
    if s7 == "fb" {
        r += bit;
    }
    bit = bit * 2;
    let mut a8: Vec<u8> = Vec::new();
    a8.push(192);
    a8.push(175);
    let s8: String = String::from_utf8(a8).unwrap_or(String::from("fb"));
    if s8 == "fb" {
        r += bit;
    }
    bit = bit * 2;
    let mut a9: Vec<u8> = Vec::new();
    a9.push(237);
    a9.push(160);
    a9.push(128);
    let s9: String = String::from_utf8(a9).unwrap_or(String::from("fb"));
    if s9 == "fb" {
        r += bit;
    }
    bit = bit * 2;
    let mut a10: Vec<u8> = Vec::new();
    a10.push(244);
    a10.push(144);
    a10.push(128);
    a10.push(128);
    let s10: String = String::from_utf8(a10).unwrap_or(String::from("fb"));
    if s10 == "fb" {
        r += bit;
    }
    bit = bit * 2;
    let mut a11: Vec<u8> = Vec::new();
    a11.push(244);
    a11.push(143);
    a11.push(191);
    a11.push(191);
    let s11: String = String::from_utf8(a11).unwrap();
    if s11.len() == 4 {
        r += bit;
    }
    bit = bit * 2;
    let a12: Vec<u8> = vec![104, 105];
    let mut ok12: i32 = 0;
    if let Ok(s12) = String::from_utf8(a12) {
        let sb12 = s12.as_bytes();
        if s12.len() == 2 && sb12[0] == 104 && sb12[1] == 105 {
            ok12 = 1;
        }
    } else {
        ok12 = -1;
    }
    if ok12 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let mut a13: Vec<u8> = Vec::new();
    a13.push(128);
    let mut ok13: i32 = 0;
    if let Ok(_s13) = String::from_utf8(a13) {
        ok13 = 1;
    } else {
        ok13 = -1;
    }
    if ok13 == -1 {
        r += bit;
    }
    bit = bit * 2;
    let mut a14: Vec<u8> = Vec::new();
    a14.push(128);
    let mut ok14: i32 = 0;
    if let Ok(_) = String::from_utf8(a14) {
        ok14 = 1;
    } else {
        ok14 = -1;
    }
    if ok14 == -1 {
        r += bit;
    }
    bit = bit * 2;
    let a15: Vec<u8> = vec![104, 105];
    let s15: String = str::from_utf8(&a15).unwrap().to_string();
    if s15 == "hi" {
        r += bit;
    }
    bit = bit * 2;
    let mut a16: Vec<u8> = Vec::new();
    a16.push(255);
    let s16: String = str::from_utf8(&a16).unwrap_or("fb").to_string();
    if s16 == "fb" {
        r += bit;
    }
    r + n * 0
}
