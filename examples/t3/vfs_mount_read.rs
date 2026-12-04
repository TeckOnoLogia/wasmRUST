#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let s: String = fs::read_to_string("input.txt");
    if s == "abc" {
        r += 1;
    }
    let d: String = fs::read_to_string("sub/deep.txt");
    if d == "deep" {
        r += 2;
    }
    if fs::file_size("input.txt") == 3 {
        r += 4;
    }
    if fs::is_dir("sub") {
        r += 8;
    }
    if fs::is_file("sub/deep.txt") {
        r += 16;
    }
    if !fs::exists("missing.txt") {
        r += 32;
    }
    r + n * 0
}

// mount: input.txt=abc
// mount: sub/deep.txt=deep
// expect-run: 63
