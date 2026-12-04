
use std::fmt;

struct P {
    x: i32,
}

impl fmt::Debug for P {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let t: String = format!("P({})", self.x);
        f.write_str(&t)
    }
}

impl fmt::Display for P {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let t: String = format!("P={}", self.x);
        f.write_str(&t)
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: n };
    let a: String = format!("{:?}", p);
    let b: String = format!("{:#?}", p);
    let c: String = format!("{}", p);
    let mut r: i32 = 0;
    if a == "P(5)" { r = r + 1; }
    if b == "P(5)" { r = r + 2; }
    if c == "P=5" { r = r + 4; }
    r + n * 0
}
