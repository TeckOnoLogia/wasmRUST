#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if fs::exists("app/Cargo.toml") {
        r += bit;
    }
    bit = bit * 2;
    let app: String = fs::read_to_string("app/Cargo.toml");
    if app.contains("foo-bar") {
        r += bit;
    }
    bit = bit * 2;
    let vendor: Vec<String> = fs::read_dir("app/vendor");
    if vendor.len() == 3 {
        r += bit;
    }
    bit = bit * 2;
    if fs::is_dir("app/vendor/real-pkg") {
        r += bit;
    }
    bit = bit * 2;
    let real: String = fs::read_to_string("app/vendor/real-pkg/Cargo.toml");
    if real.contains("real-pkg") {
        r += bit;
    }
    bit = bit * 2;
    let inner: String = fs::read_to_string("app/vendor/inner-real/Cargo.toml");
    if inner.contains("inner-real") {
        r += bit;
    }
    bit = bit * 2;
    let hyphen: String = fs::read_to_string("app/vendor/foo-bar/Cargo.toml");
    if hyphen.contains("foo-bar") {
        r += bit;
    }
    bit = bit * 2;
    let config: String = fs::read_to_string("app/.cargo/config.toml");
    if config.contains("vendored-sources") {
        r += bit;
    }
    bit = bit * 2;
    fs::write("out/registry.txt", format!("{}", vendor.len()));
    let summary: String = fs::read_to_string("out/registry.txt");
    if summary == "3" {
        r += bit;
    }
    bit = bit * 2;
    let missing: Vec<String> = fs::read_dir("app/vendor/missing");
    if missing.len() == 0 {
        r += bit;
    }

    r + n * 0
}

// mount: app/Cargo.toml=[package] name = "app" dependencies foo-bar alias
// mount: app/.cargo/config.toml=[source.crates-io] replace-with = "vendored-sources"
// mount: app/vendor/real-pkg/Cargo.toml=[package] name = "real-pkg"
// mount: app/vendor/real-pkg/src/lib.rs=pub fn real() {}
// mount: app/vendor/inner-real/Cargo.toml=[package] name = "inner-real"
// mount: app/vendor/inner-real/src/lib.rs=pub fn inner() {}
// mount: app/vendor/foo-bar/Cargo.toml=[package] name = "foo-bar"
// mount: app/vendor/foo-bar/src/lib.rs=pub fn foo_bar() {}
// out: out/registry.txt=3
// expect-run: 1023
