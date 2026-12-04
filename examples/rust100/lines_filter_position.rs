#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("a\nbc\ndef\nb");
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    if let Some(i) = s.lines().filter(|l| l.len() > 1).position(|l| l == "bc") {
        if i == 0 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(i) = s.lines().filter(|l| l.len() > 1).position(|l| l == "def") {
        if i == 1 {
            r += bit;
        }
    }
    bit = bit * 2;
    if s.lines().filter(|l| l.len() > 9).position(|l| l == "a").is_none() {
        r += bit;
    }
    bit = bit * 2;
    if s.lines().filter(|l| l.len() > 1).position(|l| l == "a").is_none() {
        r += bit;
    }
    bit = bit * 2;
    if s.lines().filter(|l| l.len() > 1).position(|l| l == "def").unwrap_or(0) == 1 {
        r += bit;
    }
    bit = bit * 2;

    let lim: i32 = 1 + n * 0;
    if let Some(i) = s.lines().filter(|l| l.len() as i32 > lim).position(|l| l == "def") {
        if i == 1 {
            r += bit;
        }
    }
    bit = bit * 2;

    let o: Option<usize> = s.lines().filter(|l| l.len() > 1).position(|l| l == "bc");
    if let Some(i) = o {
        if i == 0 {
            r += bit;
        }
    }
    bit = bit * 2;
    let o2 = s.lines().filter(|l| l.len() > 2).position(|l| l == "def");
    if let Some(i) = o2 {
        if i == 0 {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(i) = s.lines().position(|l| l == "b") {
        if i == 3 {
            r += bit;
        }
    }
    bit = bit * 2;

    let t: String = String::from("x\nyy\n");
    if let Some(i) = t.lines().filter(|l| l.len() > 1).position(|l| l == "yy") {
        if i == 0 {
            r += bit;
        }
    }
    bit = bit * 2;

    let e: String = String::new();
    if e.lines().filter(|l| l.len() > 0).position(|l| l == "x").is_none() {
        r += bit;
    }

    r + n * 0
}
