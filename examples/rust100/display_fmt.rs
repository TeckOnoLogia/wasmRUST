use std::fmt;

struct Point {
    x: i32,
    y: i32,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s: String = format!("({}, {})", self.x, self.y);
        f.write_str(&s)
    }
}

struct Name {
    first: String,
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<");
        f.write_str(&self.first);
        f.write_str(">")
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: Point = Point { x: n, y: 2 };
    let s: String = format!("{}", p);
    let mut r: i32 = 0;
    if s == "(5, 2)" {
        r = r + 1;
    }
    if s == "(0, 2)" {
        r = r + 2;
    }
    let q: Name = Name { first: "ab".to_string() };
    let t: String = format!("{}", q);
    if t == "<ab>" {
        r = r + 4;
    }
    let u: String = format!("p={}", p);
    if u == "p=(5, 2)" {
        r = r + 8;
    }
    r + s.len() as i32 * 10 + t.len() as i32 + n * 0
}
