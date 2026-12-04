#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let a1: Vec<u8> = vec![104, 105];
    if String::from_utf8(a1).is_ok() {
        r += bit;
    }
    bit = bit * 2;
    let a2: Vec<u8> = vec![104, 105];
    if !String::from_utf8(a2).is_err() {
        r += bit;
    }
    bit = bit * 2;
    let mut a3: Vec<u8> = Vec::new();
    a3.push(128);
    if String::from_utf8(a3).is_err() {
        r += bit;
    }
    bit = bit * 2;
    let mut a4: Vec<u8> = Vec::new();
    a4.push(128);
    if !String::from_utf8(a4).is_ok() {
        r += bit;
    }
    bit = bit * 2;
    let mut a5: Vec<u8> = Vec::new();
    a5.push(128);
    let mut ok5: i32 = 0;
    if let Err(_) = String::from_utf8(a5) {
        ok5 = 1;
    } else {
        ok5 = -1;
    }
    if ok5 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let a6: Vec<u8> = vec![104, 105];
    let mut ok6: i32 = 0;
    if let Err(_) = String::from_utf8(a6) {
        ok6 = 1;
    } else {
        ok6 = -1;
    }
    if ok6 == -1 {
        r += bit;
    }
    bit = bit * 2;
    let mut a7: Vec<u8> = Vec::new();
    a7.push(128);
    a7.push(129);
    let mut ok7: i32 = 0;
    if let Err(e7) = String::from_utf8(a7) {
        let b7 = e7.as_bytes();
        if b7.len() == 2 && b7[0] == 128 && b7[1] == 129 {
            ok7 = 1;
        }
    } else {
        ok7 = -1;
    }
    if ok7 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let mut a8: Vec<u8> = Vec::new();
    a8.push(244);
    a8.push(144);
    let mut ok8: i32 = 0;
    if let Err(e8) = String::from_utf8(a8) {
        let b8 = e8.as_bytes();
        if b8.len() == 2 && b8[0] == 244 && b8[1] == 144 {
            ok8 = 1;
        }
    } else {
        ok8 = -1;
    }
    if ok8 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let mut a9: Vec<u8> = Vec::new();
    a9.push(128);
    let mut ok9: i32 = 0;
    if let Err(e9) = String::from_utf8(a9) {
        let bb9: Vec<u8> = e9.into_bytes();
        if bb9.len() == 1 && bb9[0] == 128 {
            ok9 = 1;
        }
    } else {
        ok9 = -1;
    }
    if ok9 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let mut a10: Vec<u8> = Vec::new();
    a10.push(226);
    a10.push(130);
    let mut ok10: i32 = 0;
    if let Err(e10) = String::from_utf8(a10) {
        if e10.as_bytes().len() == 2 {
            ok10 = 1;
        }
    } else {
        ok10 = -1;
    }
    if ok10 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let mut a11: Vec<u8> = Vec::new();
    a11.push(104);
    a11.push(105);
    a11.push(255);
    let mut ok11: i32 = 0;
    if let Err(e11) = String::from_utf8(a11) {
        let b11 = e11.as_bytes();
        if b11.len() == 3 && b11[0] == 104 && b11[2] == 255 {
            ok11 = 1;
        }
    } else {
        ok11 = -1;
    }
    if ok11 == 1 {
        r += bit;
    }
    bit = bit * 2;
    let a12: Vec<u8> = vec![104, 105];
    let mut ok12: i32 = 0;
    if let Ok(s12) = String::from_utf8(a12) {
        if s12 == "hi" {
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
    a13.push(240);
    a13.push(159);
    a13.push(152);
    a13.push(128);
    if String::from_utf8(a13).is_ok() {
        r += bit;
    }
    r + n * 0
}
