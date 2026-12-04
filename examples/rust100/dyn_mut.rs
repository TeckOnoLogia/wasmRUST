trait Bump {
    fn bump(&mut self);
    fn add(&mut self, k: i32);
}

struct A {
    x: i32,
}

impl Bump for A {
    fn bump(&mut self) {
        self.x = self.x + 10;
    }
    fn add(&mut self, k: i32) {
        self.x = self.x + k;
    }
}

struct B {
    y: i32,
}

impl Bump for B {
    fn bump(&mut self) {
        self.y = self.y * 2;
    }
    fn add(&mut self, k: i32) {
        self.y = self.y + k;
    }
}

fn drive(b: &mut dyn Bump, k: i32) {
    b.bump();
    b.add(k);
}

fn reset<T>(v: T) {
    let _ = v;
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: A = A { x: n };
    let mut b: B = B { y: n + 1 };
    drive(&mut a, 3);
    drive(&mut b, 4);
    let p: A = A { x: n * 2 };
    reset(p);
    a.x * 1000 + b.y * 10
}
