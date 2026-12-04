fn chk(a: String, b: &str) -> bool {
    a == b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: i32 = 0;
    if chk(format!("{:o}", 42), "52") {
        m = m + 1;
    }
    if chk(format!("{:#o}", 42), "0o52") {
        m = m + 2;
    }
    if chk(format!("{:#x}", 42), "0x2a") {
        m = m + 3;
    }
    if chk(format!("{:#X}", 42), "0x2A") {
        m = m + 4;
    }
    if chk(format!("{:#b}", 42), "0b101010") {
        m = m + 5;
    }
    if chk(format!("{:+}", 42), "+42") {
        m = m + 6;
    }
    if chk(format!("{:+}", -42), "-42") {
        m = m + 7;
    }
    if chk(format!("{:05}", -42), "-0042") {
        m = m + 8;
    }
    if chk(format!("{:+05}", 42), "+0042") {
        m = m + 9;
    }
    if chk(format!("{:#06x}", 42), "0x002a") {
        m = m + 10;
    }
    if chk(format!("{:#6x}", 42), "  0x2a") {
        m = m + 11;
    }
    if chk(format!("{:6}", 42), "    42") {
        m = m + 12;
    }
    if chk(format!("{:+6}", 42), "   +42") {
        m = m + 13;
    }
    if chk(format!("{:#o}", 0), "0o0") {
        m = m + 14;
    }
    if chk(format!("{:o}", -1i32), "37777777777") {
        m = m + 15;
    }
    if chk(format!("{:#x}", -1i32), "0xffffffff") {
        m = m + 16;
    }
    if chk(format!("{:o}", -1i64), "1777777777777777777777") {
        m = m + 17;
    }
    if chk(format!("{:+x}", 42), "+2a") {
        m = m + 18;
    }
    if chk(format!("{:<6}", 42), "42    ") {
        m = m + 19;
    }
    if chk(format!("{:>6}", 42), "    42") {
        m = m + 20;
    }
    if chk(format!("{:^6}", 42), "  42  ") {
        m = m + 21;
    }
    if chk(format!("{:*<6}", 42), "42****") {
        m = m + 22;
    }
    if chk(format!("{:*>6}", 42), "****42") {
        m = m + 23;
    }
    if chk(format!("{:#08x}", 42), "0x00002a") {
        m = m + 24;
    }
    if chk(format!("{:#010b}", 5), "0b00000101") {
        m = m + 25;
    }
    if chk(format!("{:+08x}", 42), "+000002a") {
        m = m + 26;
    }
    if chk(format!("{:-6}", 42), "    42") {
        m = m + 27;
    }
    if chk(format!("{:6o}", 42), "    52") {
        m = m + 28;
    }
    if chk(format!("{:#6o}", 42), "  0o52") {
        m = m + 29;
    }
    if chk(format!("{:#06o}", 42), "0o0052") {
        m = m + 30;
    }
    if chk(format!("{:+06o}", 42), "+00052") {
        m = m + 31;
    }
    if chk(format!("{:*<8x}", 255), "ff******") {
        m = m + 32;
    }
    if chk(format!("{:o}", i64::MAX), "777777777777777777777") {
        m = m + 33;
    }
    if chk(format!("{:#b}", 0), "0b0") {
        m = m + 34;
    }
    if chk(format!("{:+}", 0), "+0") {
        m = m + 35;
    }
    if chk(format!("{:#X}", 255), "0xFF") {
        m = m + 36;
    }
    if chk(format!("{:<6x}", 255), "ff    ") {
        m = m + 37;
    }
    m + n * 0
}
