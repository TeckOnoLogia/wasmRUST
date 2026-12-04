const fn double(x: i32) -> i32 {
    x * 2
}

const fn clamp8(x: i32) -> i32 {
    if x < 0 {
        0
    } else if x > 8 {
        8
    } else {
        x
    }
}

const fn sum_to(n: i32) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    while i < n {
        s = s + i;
        i = i + 1;
    }
    s
}

pub const fn add(a: i32, b: i32) -> i32 {
    a + b
}

struct P {
    x: i32,
}

impl P {
    const fn mk(x: i32) -> P {
        P { x: x }
    }

    const fn get(&self) -> i32 {
        self.x
    }

    const fn bump(self, d: i32) -> P {
        P { x: self.x + d }
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = double(n);
    let b: i32 = clamp8(n);
    let c: i32 = sum_to(5);
    let d: i32 = add(n, 3);
    let p: P = P::mk(n + 1);
    let e: i32 = p.get();
    let q: P = p.bump(2);
    let f: i32 = q.get();
    a * 1000 + b * 100 + c + d * 10000 + e * 100000 + f * 1000000
}
