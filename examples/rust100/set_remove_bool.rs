use std::collections::BTreeSet;
use std::collections::HashSet;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: HashSet<String> = HashSet::new();
    s.insert(String::from("a"));
    s.insert(String::from("b"));
    let mut r: i32 = 0;
    if s.remove("b") {
        r += 1;
    }
    if !s.remove("b") {
        r += 2;
    }
    if !s.remove("zz") {
        r += 4;
    }
    let ok: bool = s.remove("a");
    if ok {
        r += 8;
    }
    if s.insert(String::from("q")) {
        r += 16;
    }
    if !s.insert(String::from("q")) {
        r += 32;
    }
    if s.len() == 1 {
        r += 64;
    }

    let mut b: BTreeSet<String> = BTreeSet::new();
    b.insert(String::from("x"));
    if b.remove("x") {
        r += 128;
    }
    if b.insert(String::from("y")) {
        r += 256;
    }

    r + n * 0
}
