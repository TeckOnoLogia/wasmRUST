fn chk(a: String, b: &str) -> bool {
    a == b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if chk(concat!("abc", "def").to_string(), "abcdef") {
        r = r + 1;
    }
    if chk(concat!(1, 2, 3).to_string(), "123") {
        r = r + 2;
    }
    if chk(concat!(0x10, "-", 1_000, "-", -0x10, "-", 0b101).to_string(), "16-1000--16-5") {
        r = r + 4;
    }
    if chk(concat!(1e3, "-", 1.50, "-", 1.5e2).to_string(), "1e3-1.50-1.5e2") {
        r = r + 8;
    }
    if chk(concat!('a', 'b').to_string(), "ab") {
        r = r + 16;
    }
    if chk(concat!().to_string(), "") {
        r = r + 32;
    }
    if chk(stringify!(a + b).to_string(), "a + b") {
        r = r + 64;
    }
    if chk(stringify!(a+b).to_string(), "a+b") {
        r = r + 128;
    }
    if chk(stringify!(f(x)).to_string(), "f(x)") {
        r = r + 256;
    }
    if chk(stringify!( a  +  b ).to_string(), "a + b") {
        r = r + 512;
    }
    if chk(stringify!(Vec<i32>).to_string(), "Vec<i32>") {
        r = r + 1024;
    }
    if chk(concat!(concat!("a"), "b").to_string(), "ab") {
        r = r + 2048;
    }
    if chk(concat!("a",).to_string(), "a") {
        r = r + 4096;
    }
    if chk(concat!("$", "{", "}").to_string(), "${}") {
        r = r + 8192;
    }
    if chk(concat!("a", "").to_string(), "a") {
        r = r + 16384;
    }
    if chk(concat!("\"q\"", "\\", "\n").to_string(), "\"q\"\\\n") {
        r = r + 32768;
    }
    if chk(stringify!(a /* c */ + b).to_string(), "a + b") {
        r = r + 65536;
    }
    r + n * 0
}
