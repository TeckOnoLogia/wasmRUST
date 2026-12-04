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
    if format!("{:.2}", p) == "P(5)" {
        r = r + 1;
    }
    if format!("{:>8.2}", p) == "P(5)" {
        r = r + 2;
    }
    if format!("{:.2}", q) == "Q(" {
        r = r + 4;
    }
    if format!("{:>8.2}", q) == "      Q(" {
        r = r + 8;
    }
    if format!("{:^8.2}", q) == "   Q(   " {
        r = r + 16;
    }
    if format!("{:.2}", 3.14159f64) == "3.14" {
        r = r + 32;
    }
    let s: String = format!("abcdef");
    if format!("{:.2}", s) == "ab" {
        r = r + 64;
    }
    if format!("{:>6.2}", s) == "    ab" {
        r = r + 128;
    }
    if format!("{:^6.2}", s) == "  ab  " {
        r = r + 256;
    }
    if format!("{:.0}", s) == "" {
        r = r + 512;
    }
    if format!("{:.2}", "xyz") == "xy" {
        r = r + 1024;
    }
    if format!("{:.9}", s) == "abcdef" {
        r = r + 2048;
    }
    if format!("{:.2}", format!("qrst")) == "qr" {
        r = r + 4096;
    }
    r + n * 0
}
