#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let v: Vec<i32> = vec![1, 2, 3, 4, 5];

    if v.iter().take(2).count() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().take(0).count() == 0 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().take(10).count() == 5 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().skip(2).count() == 3 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().skip(0).count() == 5 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().skip(10).count() == 0 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().rev().count() == 5 {
        r += bit;
    }
    bit = bit * 2;

    let e: Vec<i32> = Vec::new();
    if e.iter().take(3).count() == 0 {
        r += bit;
    }
    bit = bit * 2;
    if e.iter().skip(3).count() == 0 {
        r += bit;
    }
    bit = bit * 2;
    if e.iter().rev().count() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let k: usize = (2 + n * 0) as usize;
    if v.iter().take(k).count() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().skip(k * 2).count() == 1 {
        r += bit;
    }
    bit = bit * 2;

    let s: Vec<String> = vec![
        String::from("aa"),
        String::from("bb"),
        String::from("cc"),
    ];
    if s.iter().take(2).count() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if s.iter().skip(1).count() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if s.iter().rev().count() == 3 {
        r += bit;
    }
    bit = bit * 2;

    let t: String = String::from("alpha");
    if t.bytes().count() == 5 {
        r += bit;
    }
    bit = bit * 2;
    let u: String = String::new();
    if u.bytes().count() == 0 {
        r += bit;
    }

    let a: i32 = v.iter().take(3).count() as i32;
    let b: i32 = v.iter().skip(3).count() as i32;
    r += a * 10000 + b * 100000;

    r + n * 0
}
