const GREETING: &str = "hallo";
static WORLD: &'static str = "welt";
const EMPTY: &str = "";

fn combined() -> String {
    let mut s: String = GREETING.to_string();
    s.push_str(WORLD);
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if GREETING == "hallo" {
        r = r + 1;
    }
    if GREETING.len() == 5 {
        r = r + 2;
    }
    if WORLD.len() == 4 {
        r = r + 4;
    }
    if EMPTY.is_empty() {
        r = r + 8;
    }
    let s: String = combined();
    if s == "hallowelt" {
        r = r + 16;
    }
    let f: String = format!("{}-{}", GREETING, WORLD);
    if f == "hallo-welt" {
        r = r + 32;
    }
    if GREETING.contains("all") {
        r = r + 64;
    }
    if WORLD.starts_with("we") {
        r = r + 128;
    }
    let e: String = EMPTY.to_string();
    if e.len() == 0 {
        r = r + 256;
    }
    r + n * 0
}
