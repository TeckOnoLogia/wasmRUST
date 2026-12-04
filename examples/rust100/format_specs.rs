#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let d: String = format!("{}", n);
    if d == "0" {
        r = r + 1;
    }
    if d == "42" {
        r = r + 2;
    }
    if d == "-42" {
        r = r + 4;
    }
    let w: String = format!("{:5}", n);
    if w == "    0" {
        r = r + 8;
    }
    if w == "   42" {
        r = r + 16;
    }
    if w == "  -42" {
        r = r + 32;
    }
    let z: String = format!("{:05}", n);
    if z == "00000" {
        r = r + 64;
    }
    if z == "00042" {
        r = r + 128;
    }
    if z == "-0042" {
        r = r + 256;
    }
    let hx: String = format!("{:x}", n);
    if hx == "0" {
        r = r + 512;
    }
    if hx == "2a" {
        r = r + 1024;
    }
    if hx == "ffffffd6" {
        r = r + 2048;
    }
    let hu: String = format!("{:X}", n);
    if hu == "0" {
        r = r + 4096;
    }
    if hu == "2A" {
        r = r + 8192;
    }
    let bi: String = format!("{:b}", n);
    if bi == "0" {
        r = r + 16384;
    }
    if bi == "101010" {
        r = r + 32768;
    }
    let pz: String = format!("{:08x}", n);
    if pz == "00000000" {
        r = r + 65536;
    }
    if pz == "0000002a" {
        r = r + 131072;
    }
    r
}
