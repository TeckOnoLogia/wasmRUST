fn walk(dir: String) -> (i32, i32, i32, i32) {
    let mut dirs: i32 = 0;
    let mut files: i32 = 0;
    let mut manifests: i32 = 0;
    let mut rust_files: i32 = 0;
    let entries: Vec<String> = fs::read_dir(dir.clone());
    let mut i: i32 = 0;
    while i < entries.len() {
        let name: String = entries[i].clone();
        let path: String = format!("{}/{}", dir, name);
        if fs::is_dir(path.clone()) {
            dirs += 1;
            let (sd, sf, sm, sr) = walk(path);
            dirs += sd;
            files += sf;
            manifests += sm;
            rust_files += sr;
        } else {
            files += 1;
            if name == "Cargo.toml" {
                manifests += 1;
            }
            if name.ends_with(".rs") {
                rust_files += 1;
            }
        }
        i += 1;
    }
    (dirs, files, manifests, rust_files)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (dirs, files, manifests, rust_files) = walk(String::from("ws"));

    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if dirs == 8 {
        r += bit;
    }
    bit = bit * 2;
    if files == 8 {
        r += bit;
    }
    bit = bit * 2;
    if manifests == 4 {
        r += bit;
    }
    bit = bit * 2;
    if rust_files == 4 {
        r += bit;
    }
    bit = bit * 2;
    fs::write("out/walk.txt", format!("{}/{}/{}/{}", dirs, files, manifests, rust_files));
    let summary: String = fs::read_to_string("out/walk.txt");
    if summary == "8/8/4/4" {
        r += bit;
    }

    r + n * 0
}

// mount: ws/Cargo.toml=[package] name = "ws"
// mount: ws/crates/a/Cargo.toml=[package] name = "a"
// mount: ws/crates/a/src/lib.rs=pub fn a() {}
// mount: ws/crates/b/Cargo.toml=[package] name = "b"
// mount: ws/crates/b/src/lib.rs=pub fn b() {}
// mount: ws/crates/b/src/util.rs=pub fn u() {}
// mount: ws/vendor/foo/Cargo.toml=[package] name = "foo"
// mount: ws/vendor/foo/src/lib.rs=pub fn foo() {}
// out: out/walk.txt=8/8/4/4
// expect-run: 31
