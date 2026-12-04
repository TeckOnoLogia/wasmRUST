#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: String = String::from("wasmrustwasm_t3_vfs_a.txt");
    let b: String = String::from("wasmrustwasm_t3_vfs_b.txt");
    fs::write(a.clone(), "one");
    let mut r: i32 = 0;
    if fs::exists(a.clone()) {
        r += 1;
    }
    fs::copy(a.clone(), b.clone());
    if fs::read_to_string(b.clone()) == "one" {
        r += 2;
    }
    fs::rename(b.clone(), a.clone());
    if fs::read_to_string(a.clone()) == "one" {
        r += 4;
    }
    if !fs::exists(b.clone()) {
        r += 8;
    }
    fs::remove_file(a.clone());
    fs::remove_file(b.clone());
    r + n * 0
}

// expect-run: 15
