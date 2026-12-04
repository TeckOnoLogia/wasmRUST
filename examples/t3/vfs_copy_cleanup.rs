#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    fs::create_dir_all("work/a/b");
    fs::write("work/a/b/one.txt", "1");
    fs::write("work/a/two.txt", "22");
    if fs::is_dir("work/a/b") && fs::exists("work/a/b/one.txt") {
        r += bit;
    }
    bit = bit * 2;
    fs::copy("work/a/b/one.txt", "work/a/copy.txt");
    if fs::read_to_string("work/a/copy.txt") == "1" {
        r += bit;
    }
    bit = bit * 2;
    fs::rename("work/a/copy.txt", "work/a/moved.txt");
    if fs::exists("work/a/moved.txt") && !fs::exists("work/a/copy.txt") {
        r += bit;
    }
    bit = bit * 2;
    let entries: Vec<String> = fs::read_dir("work/a");
    let mut has_b: i32 = 0;
    let mut has_two: i32 = 0;
    let mut has_moved: i32 = 0;
    let mut i: i32 = 0;
    while i < entries.len() {
        let name: String = entries[i].clone();
        if name == "b" {
            has_b = 1;
        }
        if name == "two.txt" {
            has_two = 1;
        }
        if name == "moved.txt" {
            has_moved = 1;
        }
        i += 1;
    }
    if entries.len() == 3 && has_b == 1 && has_two == 1 && has_moved == 1 {
        r += bit;
    }
    bit = bit * 2;
    if fs::read_to_string("work/a/two.txt") == "22" {
        r += bit;
    }
    bit = bit * 2;
    fs::copy("work/a/two.txt", "work/z/deep/copy2.txt");
    if fs::read_to_string("work/z/deep/copy2.txt") == "22" {
        r += bit;
    }
    bit = bit * 2;
    fs::remove_dir_all("work");
    let left: Vec<String> = fs::read_dir("work");
    if !fs::exists("work/a/b/one.txt") && left.len() == 0 {
        r += bit;
    }
    bit = bit * 2;
    fs::write("loose.txt", "x");
    fs::remove_file("loose.txt");
    if !fs::exists("loose.txt") {
        r += bit;
    }
    bit = bit * 2;
    fs::write("out/report.txt", "done");
    if fs::read_to_string("out/report.txt") == "done" {
        r += bit;
    }

    r + n * 0
}

// out: out/report.txt=done
// expect-run: 511
