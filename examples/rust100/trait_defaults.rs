trait Shape {
    fn area(&self) -> i32;

    fn twice(&self) -> i32 {
        self.area() * 2
    }

    fn plus(&self, k: i32) -> i32 {
        self.area() + k
    }
}

struct Rect {
    w: i32,
    h: i32,
}

impl Shape for Rect {
    fn area(&self) -> i32 {
        self.w * self.h
    }
}

struct Square {
    a: i32,
}

impl Shape for Square {
    fn area(&self) -> i32 {
        self.a * self.a
    }

    fn twice(&self) -> i32 {
        self.a * 200
    }
}

#[derive(Default)]
enum Mode {
    #[default]
    Idle,
    Busy,
}

#[derive(Default)]
struct Config {
    mode: Mode,
    label: String,
    vals: Vec<i32>,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: Rect = Rect { w: n, h: 3 };
    let s: Square = Square { a: n + 1 };
    let c: Config = Config::default();
    let m = Mode::default();
    let mut acc: i32 = r.twice() + r.plus(5) + s.twice();
    match c.mode {
        Mode::Idle => {
            acc = acc + 7;
        }
        Mode::Busy => {
            acc = acc + 900;
        }
    }
    match m {
        Mode::Idle => {
            acc = acc + 1;
        }
        Mode::Busy => {
            acc = acc + 800;
        }
    }
    acc + c.label.len() as i32 + c.vals.len() as i32
}
