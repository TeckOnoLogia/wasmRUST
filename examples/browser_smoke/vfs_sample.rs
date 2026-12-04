use std::fs;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    if !fs::exists("in.txt") {
        return -1;
    }
    let s: String = fs::read_to_string("in.txt");
    let mut ok: i32 = 0;
    if s == "hallo" {
        ok += 1;
    }
    let out: String = format!("{}-{}", s, n);
    fs::write("out.txt", &out);
    ok + 2
}
