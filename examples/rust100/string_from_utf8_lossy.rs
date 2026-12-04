use std::borrow::Cow;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let a1: Vec<u8> = vec![104, 105];
    let s1: String = String::from_utf8_lossy(&a1).to_string();
    if s1 == "hi" {
        r += bit;
    }
    bit = bit * 2;
    let mut a2: Vec<u8> = Vec::new();
    a2.push(128);
    let s2: String = String::from_utf8_lossy(&a2).to_string();
    let b2 = s2.as_bytes();
    if s2.len() == 3 && b2[0] == 239 && b2[1] == 191 && b2[2] == 189 {
        r += bit;
    }
    bit = bit * 2;
    let mut a3: Vec<u8> = Vec::new();
    a3.push(97);
    a3.push(128);
    a3.push(98);
    let s3: String = String::from_utf8_lossy(&a3).to_string();
    let b3 = s3.as_bytes();
    if s3.len() == 5 && b3[0] == 97 && b3[1] == 239 && b3[4] == 98 {
        r += bit;
    }
    bit = bit * 2;
    let mut a4: Vec<u8> = Vec::new();
    a4.push(192);
    a4.push(175);
    let s4: String = String::from_utf8_lossy(&a4).to_string();
    let b4 = s4.as_bytes();
    if s4.len() == 6 && b4[0] == 239 && b4[3] == 239 && b4[5] == 189 {
        r += bit;
    }
    bit = bit * 2;
    let mut a5: Vec<u8> = Vec::new();
    a5.push(226);
    a5.push(130);
    let s5: String = String::from_utf8_lossy(&a5).to_string();
    if s5.len() == 3 {
        r += bit;
    }
    bit = bit * 2;
    let mut a6: Vec<u8> = Vec::new();
    a6.push(224);
    a6.push(160);
    a6.push(65);
    let s6: String = String::from_utf8_lossy(&a6).to_string();
    let b6 = s6.as_bytes();
    if s6.len() == 4 && b6[0] == 239 && b6[3] == 65 {
        r += bit;
    }
    bit = bit * 2;
    let mut a7: Vec<u8> = Vec::new();
    a7.push(195);
    a7.push(169);
    let s7: String = String::from_utf8_lossy(&a7).to_string();
    let b7 = s7.as_bytes();
    if s7.len() == 2 && b7[0] == 195 && b7[1] == 169 {
        r += bit;
    }
    bit = bit * 2;
    let mut a8: Vec<u8> = Vec::new();
    a8.push(240);
    a8.push(159);
    a8.push(152);
    a8.push(128);
    let s8: String = String::from_utf8_lossy(&a8).to_string();
    if s8.len() == 4 {
        r += bit;
    }
    bit = bit * 2;
    let mut a9: Vec<u8> = Vec::new();
    a9.push(244);
    a9.push(144);
    a9.push(128);
    a9.push(128);
    let s9: String = String::from_utf8_lossy(&a9).to_string();
    if s9.len() == 12 {
        r += bit;
    }
    bit = bit * 2;
    let mut a10: Vec<u8> = Vec::new();
    a10.push(237);
    a10.push(160);
    a10.push(128);
    let s10: String = String::from_utf8_lossy(&a10).to_string();
    if s10.len() == 9 {
        r += bit;
    }
    bit = bit * 2;
    let a11: Vec<u8> = vec![104, 105];
    let c11: Cow<str> = String::from_utf8_lossy(&a11);
    let s11: String = c11.to_string();
    if s11 == "hi" {
        r += bit;
    }
    bit = bit * 2;
    let a12: Vec<u8> = Vec::new();
    let s12: String = String::from_utf8_lossy(&a12).to_string();
    if s12.len() == 0 {
        r += bit;
    }
    bit = bit * 2;
    let mut a13: Vec<u8> = Vec::new();
    a13.push(104);
    a13.push(105);
    a13.push(255);
    a13.push(111);
    a13.push(107);
    let s13: String = String::from_utf8_lossy(&a13).to_string();
    let b13 = s13.as_bytes();
    if s13.len() == 7 && b13[0] == 104 && b13[2] == 239 && b13[5] == 111 {
        r += bit;
    }
    r + n * 0
}
