use std::fmt;

struct P {
    x: i32,
}

impl fmt::Display for P {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut t: String = String::new();
        if f.alternate() {
            t = format!("P\n  x={}", self.x);
        } else {
            t = format!("P({})", self.x);
        }
        f.write_str(&t)
    }
}

struct Q {
    x: i32,
}

impl fmt::Display for Q {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let p: P = P { x: self.x };
        let inner: String = format!("{}", p);
        let t: String = format!("Q[{}]", inner);
        f.write_str(&t)
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: n };
    let q: Q = Q { x: n };
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if format!("{}", p) == "P(5)" { r = r + bit; } bit = bit * 2;
    if format!("{:#}", p) == "P\n  x=5" { r = r + bit; } bit = bit * 2;
    if format!("{}", q) == "Q[P(5)]" { r = r + bit; } bit = bit * 2;
    if format!("{:#}", q) == "Q[P(5)]" { r = r + bit; } bit = bit * 2;
    if format!("{:#}", 7) == "7" { r = r + bit; } bit = bit * 2;
    if format!("{:#}", "ab") == "ab" { r = r + bit; } bit = bit * 2;
    if format!("{:#}", 1.5) == "1.5" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
