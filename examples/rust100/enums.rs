enum Shape {
    Point,
    Line(i32),
    Rect(i32, i32),
}

fn area(s: Shape) -> i32 {
    match s {
        Shape::Point => 0,
        Shape::Line(w) => w,
        Shape::Rect(w, h) => w * h,
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: Shape = Shape::Point;
    if n > 0 {
        s = Shape::Line(n);
    }
    if n > 5 {
        s = Shape::Rect(n, 2);
    }
    area(s) + n
}
