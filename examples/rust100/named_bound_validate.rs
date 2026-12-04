trait Getter {
    fn get(&self) -> i32;
}

trait Scale {
    fn scale(&self, k: i32) -> i32;
}

struct P {
    x: i32,
}

impl Getter for P {
    fn get(&self) -> i32 {
        self.x
    }
}

impl Scale for P {
    fn scale(&self, k: i32) -> i32 {
        self.x * k
    }
}

struct Q {
    y: i32,
}

impl Getter for Q {
    fn get(&self) -> i32 {
        self.y * 2
    }
}

impl Scale for Q {
    fn scale(&self, k: i32) -> i32 {
        self.y + k
    }
}

fn twice<T: Getter>(v: T) -> i32 {
    v.get() * 2
}

fn scaled<T: Getter + Scale>(v: T, k: i32) -> i32 {
    v.get() + v.scale(k)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: n };
    let q: Q = Q { y: n + 1 };
    twice(p) * 1000 + scaled(q, 10)
}
