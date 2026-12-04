trait Speak {
    fn speak(&self) -> i32;
    fn weighted(&self, k: i32) -> i32;
}

struct A {
    x: i32,
}

impl Speak for A {
    fn speak(&self) -> i32 {
        self.x
    }
    fn weighted(&self, k: i32) -> i32 {
        self.x * k
    }
}

struct B {
    y: i32,
}

impl Speak for B {
    fn speak(&self) -> i32 {
        self.y * 2
    }
    fn weighted(&self, k: i32) -> i32 {
        self.y * 3 + k
    }
}

trait Getter {
    fn get(&self) -> i32;
}

struct P {
    x: i32,
}

impl Getter for P {
    fn get(&self) -> i32 {
        self.x
    }
}

fn total(s: &dyn Speak) -> i32 {
    s.speak()
}

fn total_box(s: Box<dyn Speak>) -> i32 {
    s.speak()
}

fn wsum(s: &dyn Speak, k: i32) -> i32 {
    s.weighted(k)
}

fn idp<T>(v: T) -> T {
    v
}

fn getx<T: Getter>(v: T) -> i32 {
    v.get()
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: A = A { x: n };
    let b: B = B { y: n + 1 };
    let p: P = P { x: n * 2 };
    let q: P = idp(p);
    let tb: i32 = total_box(Box::new(b));
    total(&a) * 100000 + tb * 10000 + wsum(&a, 10) * 100 + q.x + getx(q) * 1000000
}
