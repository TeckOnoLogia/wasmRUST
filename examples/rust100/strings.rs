fn tag(name: &str) -> i32 {
    if name.starts_with("ab") {
        return 1;
    }
    if name.len() > 3 {
        return 2;
    }
    3
}

fn build(n: i32) -> String {
    let mut s: String = String::from("x");
    let mut i: i32 = 0;
    while i < n {
        s.push('y');
        i += 1;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = build(n);
    let mut t: String = String::new();
    if n > 0 {
        t = s.clone();
    }
    tag(&t) * 100 + t.len() as i32
}
