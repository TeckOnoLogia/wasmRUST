#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let name: String = String::from("wasmrustwasm_t3_vfs_basic.txt");
    fs::write(name.clone(), "alpha");
    let s: String = fs::read_to_string(name.clone());
    let mut r: i32 = 0;
    if s == "alpha" {
        r += 1;
    }
    if fs::exists(name.clone()) {
        r += 2;
    }
    if fs::file_size(name.clone()) == 5 {
        r += 4;
    }
    if fs::is_file(name.clone()) {
        r += 8;
    }
    fs::write(name.clone(), "beta");
    let t: String = fs::read_to_string(name.clone());
    if t == "beta" {
        r += 16;
    }
    fs::remove_file(name.clone());
    if !fs::exists(name.clone()) {
        r += 32;
    }
    let e: String = fs::read_to_string(name.clone());
    if e.len() == 0 {
        r += 64;
    }
    r + n * 0
}

// expect-run: 127
