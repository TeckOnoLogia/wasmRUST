#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let root: String = fs::read_to_string("ws/Cargo.toml");
    if root.contains("default-members") {
        r += bit;
    }
    bit = bit * 2;
    if root.contains("\"crates/a\"") {
        r += bit;
    }
    bit = bit * 2;
    if root.contains("resolver = \"2\"") {
        r += bit;
    }
    bit = bit * 2;
    let crates: Vec<String> = fs::read_dir("ws/crates");
    if crates.len() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if fs::is_dir("ws/crates/a") && fs::is_dir("ws/crates/b") {
        r += bit;
    }
    bit = bit * 2;
    let a: String = fs::read_to_string("ws/crates/a/Cargo.toml");
    if a.contains("path = \"../b\"") {
        r += bit;
    }
    bit = bit * 2;
    let local: Vec<String> = fs::read_dir("ws/crates/a/vendor");
    if local.len() == 1 {
        r += bit;
    }
    bit = bit * 2;
    let config: String = fs::read_to_string("ws/.cargo/config.toml");
    if config.contains("vendored-sources") {
        r += bit;
    }
    bit = bit * 2;
    let b: String = fs::read_to_string("ws/crates/b/src/lib.rs");
    if b.contains("b_value") {
        r += bit;
    }
    bit = bit * 2;
    if !fs::exists("ws/crates/c") {
        r += bit;
    }
    bit = bit * 2;
    fs::write("out/ws.txt", format!("{}/{}", crates.len(), local.len()));
    let summary: String = fs::read_to_string("out/ws.txt");
    if summary == "2/1" {
        r += bit;
    }
    bit = bit * 2;
    if fs::file_size("ws/crates/a/Cargo.toml") > 0 {
        r += bit;
    }

    r + n * 0
}

// mount: ws/Cargo.toml=[workspace] members = ["crates/a", "crates/b"] default-members = ["crates/a"] resolver = "2"
// mount: ws/crates/a/Cargo.toml=[package] name = "a" dependencies b = { path = "../b" }
// mount: ws/crates/a/src/lib.rs=pub fn a_value() -> i32 { 5 }
// mount: ws/crates/b/Cargo.toml=[package] name = "b"
// mount: ws/crates/b/src/lib.rs=pub fn b_value() -> i32 { 6 }
// mount: ws/crates/a/vendor/foo/Cargo.toml=[package] name = "foo"
// mount: ws/crates/a/vendor/foo/src/lib.rs=pub fn foo() {}
// mount: ws/.cargo/config.toml=[source.crates-io] replace-with = "vendored-sources"
// out: out/ws.txt=2/1
// expect-run: 4095
