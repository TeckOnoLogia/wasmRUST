struct Point {
    x: i32,
    y: i32,
}

impl std::ops::Add for Point {
    type Output = Point;

    fn add(self, rhs: Point) -> Point {
        Point {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl std::ops::Sub for Point {
    type Output = Point;

    fn sub(self, rhs: Point) -> Point {
        Point {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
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

trait Shape {
    fn area(&self) -> i32;

    fn twice(&self) -> i32 {
        self.area() * 2
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: Point = Point { x: n, y: 2 };
    let b: Point = Point { x: 3, y: 5 };
    let c: Point = a + b;
    let e: Point = Point { x: 10, y: 10 };
    let f: Point = Point { x: 4, y: 8 };
    let d: Point = e - f;
    let r: Rect = Rect { w: n, h: 3 };
    d.x * 10 + d.y + c.x + r.twice()
}
