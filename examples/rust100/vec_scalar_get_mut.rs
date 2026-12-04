#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut v: Vec<i32> = vec![1, 2];
    if let Some(x) = v.get_mut(0) {
        *x = 5;
        *x += 1;
        *x = *x * 2;
    }
    if v[0] == 12 {
        r += bit;
    }
    bit = bit * 2;

    if v.len() == 2 {
        r += bit;
    }
    bit = bit * 2;

    let mut s: Vec<String> = vec![String::from("aa")];
    if let Some(t) = s.get_mut(0) {
        *t = String::from("bb");
        *t = String::from("cc");
    }
    let w: String = s[0].clone();
    if w == "cc" {
        r += bit;
    }
    bit = bit * 2;

    if let Some(u) = s.get_mut(0) {
        *u = String::from("dd");
    }
    let w2: String = s[0].clone();
    if w2 == "dd" {
        r += bit;
    }
    bit = bit * 2;

    if let Some(y) = v.get_mut(9) {
        *y = 100;
    } else {
        r += bit;
    }
    bit = bit * 2;

    if let Some(z) = s.get_mut(9) {
        *z = String::from("x");
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut f: Vec<f64> = vec![1.5, 2.5];
    if let Some(q) = f.get_mut(1) {
        *q = 3.75;
    }
    if f[1] == 3.75 {
        r += bit;
    }

    r + n * 0
}
