#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let mut v: Vec<i32> = vec![1, 2, 3];
    v.resize(5, 7);
    if v.len() == 5 && v[0] == 1 && v[3] == 7 && v[4] == 7 {
        r += bit;
    }
    bit = bit * 2;
    v.resize(2, 0);
    if v.len() == 2 && v[1] == 2 {
        r += bit;
    }
    bit = bit * 2;
    v.resize(4, 9);
    if v.len() == 4 && v[2] == 9 {
        r += bit;
    }
    bit = bit * 2;
    let mut e: Vec<i32> = Vec::new();
    e.resize(3, 5);
    if e.len() == 3 && e[0] == 5 && e[2] == 5 {
        r += bit;
    }
    bit = bit * 2;
    e.resize(0, 0);
    if e.len() == 0 {
        r += bit;
    }
    bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push(String::from("a"));
    s.resize(3, String::from("x"));
    if s.len() == 3 && s[0] == "a" && s[1] == "x" && s[2] == "x" {
        r += bit;
    }
    bit = bit * 2;
    s.resize(1, String::from("y"));
    if s.len() == 1 && s[0] == "a" {
        r += bit;
    }
    bit = bit * 2;
    let mut l: Vec<i64> = vec![10];
    l.resize(2, 20);
    if l.len() == 2 && l[0] + l[1] == 30 {
        r += bit;
    }
    bit = bit * 2;
    let mut f: Vec<f64> = vec![1.5];
    f.resize(3, 2.5);
    if f.len() == 3 && f[0] + f[1] + f[2] == 6.5 {
        r += bit;
    }
    bit = bit * 2;
    let mut b: Vec<bool> = vec![true];
    b.resize(2, false);
    if b.len() == 2 && b[0] && !b[1] {
        r += bit;
    }
    r + n * 0
}
