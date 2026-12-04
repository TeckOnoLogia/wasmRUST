#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let mut a1: Vec<u8> = Vec::new();
    a1.push(104);
    a1.push(128);
    a1.push(105);
    if let Err(e) = String::from_utf8(a1) {
        let i: i32 = e.utf8_error().valid_up_to() as i32;
        if i == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    let mut a2: Vec<u8> = Vec::new();
    a2.push(128);
    if let Err(e) = String::from_utf8(a2) {
        if e.utf8_error().valid_up_to() as i32 == 0 {
            r += bit;
        }
    }
    bit = bit * 2;
    let mut a3: Vec<u8> = Vec::new();
    a3.push(226);
    a3.push(130);
    if let Err(e) = String::from_utf8(a3) {
        if e.utf8_error().valid_up_to() as i32 == 0 {
            r += bit;
        }
    }
    bit = bit * 2;
    let mut a4: Vec<u8> = Vec::new();
    a4.push(192);
    a4.push(175);
    if let Err(e) = String::from_utf8(a4) {
        if e.utf8_error().valid_up_to() as i32 == 0 {
            r += bit;
        }
    }
    bit = bit * 2;
    let mut a5: Vec<u8> = Vec::new();
    a5.push(237);
    a5.push(160);
    a5.push(128);
    if let Err(e) = String::from_utf8(a5) {
        if e.utf8_error().valid_up_to() as i32 == 0 {
            r += bit;
        }
    }
    bit = bit * 2;
    let mut a6: Vec<u8> = Vec::new();
    a6.push(97);
    a6.push(98);
    a6.push(128);
    if let Err(e) = String::from_utf8(a6) {
        if e.utf8_error().valid_up_to() as i32 == 2 {
            r += bit;
        }
    }
    bit = bit * 2;
    let mut a7: Vec<u8> = Vec::new();
    a7.push(244);
    a7.push(144);
    a7.push(128);
    a7.push(128);
    if let Err(e) = String::from_utf8(a7) {
        if e.utf8_error().valid_up_to() as i32 == 0 {
            r += bit;
        }
    }
    bit = bit * 2;
    let mut a8: Vec<u8> = Vec::new();
    a8.push(97);
    a8.push(224);
    a8.push(160);
    a8.push(65);
    if let Err(e) = String::from_utf8(a8) {
        if e.utf8_error().valid_up_to() as i32 == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    let mut a9: Vec<u8> = Vec::new();
    a9.push(97);
    a9.push(98);
    a9.push(226);
    a9.push(130);
    if let Err(e) = String::from_utf8(a9) {
        if e.utf8_error().valid_up_to() as i32 == 2 {
            r += bit;
        }
    }
    bit = bit * 2;
    let mut a10: Vec<u8> = Vec::new();
    a10.push(240);
    a10.push(159);
    a10.push(152);
    if let Err(e) = String::from_utf8(a10) {
        if e.utf8_error().valid_up_to() as i32 == 0 {
            r += bit;
        }
    }
    bit = bit * 2;
    let mut a11: Vec<u8> = Vec::new();
    a11.push(240);
    a11.push(159);
    a11.push(152);
    a11.push(65);
    if let Err(e) = String::from_utf8(a11) {
        if e.utf8_error().valid_up_to() as i32 == 0 {
            r += bit;
        }
    }
    r + n * 0
}
