#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    fs::write("out/result.txt", "ok");
    let mut r: i32 = 0;
    if fs::exists("out/result.txt") {
        r += 1;
    }
    let s: String = fs::read_to_string("out/result.txt");
    if s == "ok" {
        r += 2;
    }
    if fs::file_size("out/result.txt") == 2 {
        r += 4;
    }
    r + n * 0
}

// out: out/result.txt=ok
// expect-run: 7
