#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    fs::create_dir_all("d/e");
    fs::write("d/e/f.txt", "x");
    let mut r: i32 = 0;
    if fs::exists("d/e/f.txt") {
        r += 1;
    }
    if fs::read_to_string("d/e/f.txt") == "x" {
        r += 2;
    }
    fs::remove_dir_all("d");
    if !fs::exists("d/e/f.txt") {
        r += 4;
    }
    let e: String = fs::read_to_string("d/e/f.txt");
    if e.len() == 0 {
        r += 8;
    }
    r + n * 0
}

// expect-run: 15
