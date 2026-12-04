#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    if fs::exists("app/Cargo.toml") {
        r += bit;
    }
    bit = bit * 2;
    let manifest: String = fs::read_to_string("app/Cargo.toml");
    if manifest.contains("foo = \"0.1\"") {
        r += bit;
    }
    bit = bit * 2;
    if manifest.contains("^0.2.3") {
        r += bit;
    }
    bit = bit * 2;
    if manifest.contains("package = \"real-bar\"") {
        r += bit;
    }
    bit = bit * 2;
    let vendor: Vec<String> = fs::read_dir("app/vendor");
    if vendor.len() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if fs::is_dir("app/vendor/real-bar") {
        r += bit;
    }
    bit = bit * 2;
    let foo: String = fs::read_to_string("app/vendor/foo/Cargo.toml");
    if foo.contains("version = \"0.9.0\"") {
        r += bit;
    }
    bit = bit * 2;
    let real: String = fs::read_to_string("app/vendor/real-bar/Cargo.toml");
    if real.contains("name = \"real-bar\"") {
        r += bit;
    }
    bit = bit * 2;
    if fs::file_size("app/vendor/foo/src/lib.rs") > 10 {
        r += bit;
    }
    bit = bit * 2;
    if !fs::exists("app/vendor/foo/vendor") {
        r += bit;
    }
    bit = bit * 2;
    fs::write("out/versions.txt", format!("{}/{}", vendor.len(), 2));
    let summary: String = fs::read_to_string("out/versions.txt");
    if summary == "2/2" {
        r += bit;
    }
    bit = bit * 2;
    let missing: Vec<String> = fs::read_dir("app/vendor/missing");
    if missing.len() == 0 {
        r += bit;
    }
    bit = bit * 2;
    let lock: String = fs::read_to_string("app/Cargo.lock");
    if lock.contains("checksum") {
        r += bit;
    }

    r + n * 0
}

// mount: app/Cargo.toml=[package] name = "app" dependencies foo = "0.1" bar = { version = "^0.2.3", package = "real-bar" }
// mount: app/Cargo.lock=[[package]] name = "foo" version = "0.9.0" checksum = "abc"
// mount: app/vendor/foo/Cargo.toml=[package] name = "foo" version = "0.9.0"
// mount: app/vendor/foo/src/lib.rs=pub fn foo_value() -> i32 { 1 }
// mount: app/vendor/real-bar/Cargo.toml=[package] name = "real-bar" version = "1.0.0"
// mount: app/vendor/real-bar/src/lib.rs=pub fn real_value() -> i32 { 2 }
// out: out/versions.txt=2/2
// expect-run: 8191
