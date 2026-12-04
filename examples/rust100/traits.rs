trait Shape {
    fn area(&self) -> i32;
    fn twice(&self) -> i32;
}

struct Rect {
    w: i32,
    h: i32,
}

impl Shape for Rect {
    fn area(&self) -> i32 {
        self.w * self.h
    }

    fn twice(&self) -> i32 {
        self.w * 2
    }
}

trait Tag {
    fn tag(&self) -> i32;
}

struct Pair<A, B> {
    a: A,
    b: B,
}

impl<T> Tag for Pair<T, T> {
    fn tag(&self) -> i32 {
        7
    }
}

fn zip<A, B>(x: A, y: B) -> Pair<A, B> {
    Pair { a: x, b: y }
}

#[derive(Clone, PartialEq, Default)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Clone, PartialEq)]
enum Flag {
    On,
    Off,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: Rect = Rect { w: n, h: 3 };
    let p = zip(n, n + 1);
    let z: Point = Point::default();
    let z2 = Point::default();
    let a: Point = Point { x: n, y: 2 };
    let b: Point = a.clone();
    let f: Flag = Flag::On;
    let g: Flag = f.clone();
    let mut acc: i32 = r.area() + r.twice() + p.tag() + z.x + z2.y;
    if b == a {
        acc = acc + 100;
    }
    if g == Flag::On {
        acc = acc + 10;
    }
    acc
}
