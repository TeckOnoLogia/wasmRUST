#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("abc");
    let mut sum: i32 = 0;
    let mut hits: i32 = 0;
    for ch in s.chars() {
        let cv: i32 = ch as i32;
        sum = sum + cv;
        if cv == 98 { hits = hits + 1; }
    }
    let mut names: Vec<String> = Vec::new();
    names.push(String::from("aa"));
    names.push(String::from("bb"));
    let mut q: i32 = 0;
    let mut nums: Vec<i32> = Vec::new();
    if let Some(x) = nums.first() { q = 1; } else { q = 2; }
    nums.push(n + 7);
    nums.push(n + 9);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if sum == 294 { r = r + bit; } bit = bit * 2;
    if hits == 1 { r = r + bit; } bit = bit * 2;
    if let Some(f) = names.first() {
        if f.as_str() == "aa" { r = r + bit; }
    }
    bit = bit * 2;
    if let Some(l) = names.last() {
        if l.as_str() == "bb" { r = r + bit; }
    }
    bit = bit * 2;
    if q == 2 { r = r + bit; } bit = bit * 2;
    if let Some(x) = nums.first() {
        if *x == n + 7 { r = r + bit; }
    }
    bit = bit * 2;
    if let Some(y) = nums.last() {
        if *y == n + 9 { r = r + bit; }
    }
    bit = bit * 2;
    r + n * 0
}
