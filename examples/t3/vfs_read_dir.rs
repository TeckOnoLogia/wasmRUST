#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let v: Vec<String> = fs::read_dir(".");
    if v.len() == 3 {
        r += bit;
    }
    bit = bit * 2;
    let w: Vec<String> = fs::read_dir("sub");
    if w.len() == 1 {
        r += bit;
    }
    bit = bit * 2;
    let e: Vec<String> = fs::read_dir("missing");
    if e.len() == 0 {
        r += bit;
    }
    bit = bit * 2;
    let mut has: i32 = 0;
    let mut i: i32 = 0;
    while i < v.len() {
        let s: String = v[i];
        if s == "a.txt" {
            has += 1;
        }
        if s == "b.txt" {
            has += 2;
        }
        if s == "sub" {
            has += 4;
        }
        i += 1;
    }
    if has == 7 {
        r += bit;
    }
    bit = bit * 2;
    let mut i2: i32 = 0;
    let mut seg: i32 = 0;
    while i2 < w.len() {
        let s2: String = w[i2];
        if s2 == "deep.txt" {
            seg += 1;
        }
        i2 += 1;
    }
    if seg == 1 {
        r += bit;
    }
    bit = bit * 2;
    let n1: Vec<String> = fs::read_dir("./sub");
    if n1.len() == 1 {
        r += bit;
    }
    bit = bit * 2;
    let n2: Vec<String> = fs::read_dir("sub/");
    if n2.len() == 1 {
        r += bit;
    }
    bit = bit * 2;
    let n3: Vec<String> = fs::read_dir("sub/../sub");
    if n3.len() == 1 {
        r += bit;
    }
    bit = bit * 2;
    let n4: Vec<String> = fs::read_dir("././");
    if n4.len() == 3 {
        r += bit;
    }
    bit = bit * 2;
    let n5: Vec<String> = fs::read_dir("sub/.");
    if n5.len() == 1 {
        r += bit;
    }
    bit = bit * 2;
    let mut nm_ok: i32 = 0;
    if n1.len() == 1 {
        let nm: String = n1[0];
        if nm == "deep.txt" {
            nm_ok = 1;
        }
    }
    if nm_ok == 1 {
        r += bit;
    }
    bit = bit * 2;
    let n7: Vec<String> = fs::read_dir("./sub/");
    if n7.len() == 1 {
        r += bit;
    }
    r + n * 0
}

// mount: a.txt=A
// mount: b.txt=B
// mount: sub/deep.txt=D
// expect-run: 4095
