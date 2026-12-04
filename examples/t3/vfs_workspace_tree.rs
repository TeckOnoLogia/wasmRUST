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
    if dirs == 10 {
        r += bit;
    }
    bit = bit * 2;
    if files == 9 {
        r += bit;
    }
    bit = bit * 2;
    if manifests == 5 {
        r += bit;
    }
    bit = bit * 2;
    if rust_files == 4 {
        r += bit;
    }
    bit = bit * 2;
    let root: String = fs::read_to_string("ws/Cargo.toml");
    if root.contains("members") {
        r += bit;
    }
    bit = bit * 2;
    let vendor: Vec<String> = fs::read_dir("ws/vendor");
    if vendor.len() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if fs::is_dir("ws/vendor/foo-bar") {
        r += bit;
    }
    bit = bit * 2;
    let hyphen: String = fs::read_to_string("ws/vendor/foo-bar/Cargo.toml");
    if hyphen.contains("foo-bar") {
        r += bit;
    }
    bit = bit * 2;
    fs::write("out/workspace.txt", format!("{}/{}/{}/{}", dirs, files, manifests, rust_files));
    let summary: String = fs::read_to_string("out/workspace.txt");
    if summary == "10/9/5/4" {
        r += bit;
    }

    r + n * 0
}

// mount: ws/Cargo.toml=[workspace] members = ["crates/a", "crates/b"]
// mount: ws/crates/a/Cargo.toml=[package] name = "a"
// mount: ws/crates/a/src/lib.rs=pub fn a() {}
// mount: ws/crates/b/Cargo.toml=[package] name = "b"
// mount: ws/crates/b/src/lib.rs=pub fn b() {}
// mount: ws/vendor/foo/Cargo.toml=[package] name = "foo"
// mount: ws/vendor/foo/src/lib.rs=pub fn foo() {}
// mount: ws/vendor/foo-bar/Cargo.toml=[package] name = "foo-bar"
// mount: ws/vendor/foo-bar/src/lib.rs=pub fn foo_bar() {}
// out: out/workspace.txt=10/9/5/4
// expect-run: 511
