#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    if fs::exists("app/Cargo.toml") {
        r += bit;
    }
    bit = bit * 2;
    let manifest: String = fs::read_to_string("app/Cargo.toml");
    if manifest.contains("name = \"app\"") {
        r += bit;
    }
    bit = bit * 2;
    let root_entries: Vec<String> = fs::read_dir("app");
    if root_entries.len() == 3 {
        r += bit;
    }
    bit = bit * 2;
    let vendor_entries: Vec<String> = fs::read_dir("app/vendor");
    let mut vendor_has_foo: i32 = 0;
    let mut i: i32 = 0;
    while i < vendor_entries.len() {
        let name: String = vendor_entries[i].clone();
        if name == "foo" {
            vendor_has_foo = 1;
        }
        i += 1;
    }
    if vendor_entries.len() == 1 && vendor_has_foo == 1 {
        r += bit;
    }
    bit = bit * 2;
    if fs::is_dir("app/vendor/foo") {
        r += bit;
    }
    bit = bit * 2;
    if fs::is_file("app/vendor/foo/src/lib.rs") {
        r += bit;
    }
    bit = bit * 2;
    if fs::file_size("app/vendor/foo/src/lib.rs") > 0 {
        r += bit;
    }
    bit = bit * 2;
    let lib: String = fs::read_to_string("app/vendor/foo/src/lib.rs");
    if lib.contains("foo_value") {
        r += bit;
    }
    bit = bit * 2;
    let vendor_manifest: String = fs::read_to_string("app/vendor/foo/Cargo.toml");
    if vendor_manifest.contains("[package]") {
        r += bit;
    }
    bit = bit * 2;
    if !fs::exists("app/vendor/bar") {
        r += bit;
    }
    bit = bit * 2;
    fs::write("out/scan.txt", "ok");
    if fs::read_to_string("out/scan.txt") == "ok" {
        r += bit;
    }
    bit = bit * 2;
    let missing: Vec<String> = fs::read_dir("app/vendor/missing");
    if missing.len() == 0 {
        r += bit;
    }

    r + n * 0
}

// mount: app/Cargo.toml=[package] name = "app" version = "0.1.0"
// mount: app/vendor/foo/Cargo.toml=[package] name = "foo" version = "0.1.0"
// mount: app/vendor/foo/src/lib.rs=pub fn foo_value() -> i32 { 7 }
// mount: app/src/lib.rs=pub fn run() {}
// out: out/scan.txt=ok
// expect-run: 4095
