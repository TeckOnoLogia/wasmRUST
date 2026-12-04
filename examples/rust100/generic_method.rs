struct Pair<A, B> {
    a: A,
    b: B,
}

impl<A, B> Pair<A, B> {
    fn first(self) -> A {
        self.a
    }
}

impl<T: PartialOrd> Pair<T, T> {
    fn max2(self) -> T {
        if self.a < self.b {
            self.b
        } else {
            self.a
        }
    }
}

enum Wrap<T> {
    Empty,
    Full(T),
}

impl<T> Wrap<T> {
    fn or_else(self, d: T) -> T {
        match self {
            Wrap::Empty => d,
            Wrap::Full(v) => v,
        }
    }
}

fn zip<A, B>(x: A, y: B) -> Pair<A, B> {
    Pair { a: x, b: y }
}

fn full<T>(x: T) -> Wrap<T> {
    Wrap::Full(x)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p1 = zip(n * 2, n + 3);
    let p2 = zip(n * 2, n + 3);
    let e = full(n - 10);
    p1.first() + p2.max2() * 10 + e.or_else(0)
}
