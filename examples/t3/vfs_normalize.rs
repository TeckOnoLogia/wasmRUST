#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    fs::create_dir_all("./d/e");
    fs::write("./d/e/f.txt", "v");
    if fs::exists("d/e/f.txt") {
        r += 1;
    }
    if fs::read_to_string("./d/./e/f.txt") == "v" {
        r += 2;
    }
    fs::write("x.txt", "a");
    if fs::exists("./x.txt") {
        r += 4;
    }
    fs::write("d/e/../g.txt", "b");
    if fs::exists("d/g.txt") {
        r += 8;
    }
    fs::remove_file("./x.txt");
    if !fs::exists("x.txt") {
        r += 16;
    }
    fs::remove_dir_all("./d/");
    if !fs::exists("d/g.txt") {
        r += 32;
    }
    fs::remove_dir("./d");
    r + n * 0
}

// expect-run: 63
