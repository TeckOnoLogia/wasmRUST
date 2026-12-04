#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let s: String = String::from("aa;bb;cc");

    if s.split(';').count() == 3 {
        r += bit;
    }
    bit = bit * 2;
    if s.splitn(2, ';').count() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if s.split_terminator(';').count() == 3 {
        r += bit;
    }
    bit = bit * 2;
    if s.rsplit(';').count() == 3 {
        r += bit;
    }
    bit = bit * 2;

    let mut total: i32 = 0;
    for p in s.split(';') {
        total += p.len() as i32;
    }
    if total == 6 {
        r += bit;
    }
    bit = bit * 2;

    if let Some((a, b)) = s.split_once(';') {
        if a == "aa" && b == "bb;cc" {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some((a2, b2)) = s.rsplit_once(';') {
        if a2 == "aa;bb" && b2 == "cc" {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some((_x, _y)) = s.split_once('z') {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    if s.contains(';') {
        r += bit;
    }
    bit = bit * 2;
    if s.starts_with('a') {
        r += bit;
    }
    bit = bit * 2;
    if s.ends_with('c') {
        r += bit;
    }
    bit = bit * 2;
    if let Some(i) = s.find(';') {
        if i == 2 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(i) = s.rfind(';') {
        if i == 5 {
            r += bit;
        }
    }
    bit = bit * 2;

    let t: String = s.replace(';', ":");
    if t == "aa:bb:cc" {
        r += bit;
    }
    bit = bit * 2;

    let w: String = String::from("!rest");
    if let Some(p) = w.strip_prefix('!') {
        if p == "rest" {
            r += bit;
        }
    }

    r + n * 0
}
