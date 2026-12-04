use std::fmt;

struct P {
    x: i32,
}

impl fmt::Display for P {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "P({})", self.x)
    }
}

struct Q {
    x: i32,
}

impl fmt::Display for Q {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s: String = format!("Q({})", self.x);
        f.pad(&s)
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: 5 };
    let q: Q = Q { x: 5 };
    let mut r: i32 = 0;
    if format!("{:>8}", p) == "P(5)" {
        r = r + 1;
    }
    if format!("{:^8}", p) == "P(5)" {
        r = r + 2;
    }
    if format!("{:>8}", q) == "    Q(5)" {
        r = r + 4;
    }
    if format!("{:<8}", q) == "Q(5)    " {
        r = r + 8;
    }
    if format!("{:^8}", q) == "  Q(5)  " {
        r = r + 16;
    }
    if format!("{:*>8}", q) == "****Q(5)" {
        r = r + 32;
    }
    if format!("{:8}", q) == "Q(5)    " {
        r = r + 64;
    }
    r + n
}
