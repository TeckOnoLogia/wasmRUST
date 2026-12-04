use std::fmt;

struct PairI {
    a: i32,
    b: i32,
}

impl PairI {
    fn total(&self) -> i32 {
        self.a + self.b
    }
}

fn first<T>(a: T, b: T) -> T {
    let _ = b;
    a
}

struct Wrapped {
    v: i32,
}

impl fmt::Display for Wrapped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let t: String = format!("W({})", self.v);
        f.write_str(&t)
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: PairI = PairI { a: n, b: 7 };
    let a: i32 = first(n, 9);
    let b: f64 = first(2.5, 9.5);
    let w: Wrapped = Wrapped { v: n };
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if p.total() == n + 7 { r = r + bit; } bit = bit * 2;
    if a == n && b == 2.5 { r = r + bit; } bit = bit * 2;
    if format!("{}", w) == "W(5)" { r = r + bit; } bit = bit * 2;
    if format!("[{}]", w) == "[W(5)]" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
