#[cfg(all())]
struct A {
    x: i32,
}

#[cfg(any())]
struct B {
    x: Vec<Vec<i32>>,
}

#[cfg_attr(all(not(test), not(debug_assertions)), derive(Debug))]
struct Q {
    v: i32,
}

struct S {
    x: i32,
    #[cfg(all(test, not(test)))]
    bad: Vec<Vec<i32>>,
    #[cfg(any(test, debug_assertions))]
    bad2: String,
    #[cfg(all(not(test), not(debug_assertions)))]
    z: i32,
}

impl S {
    fn base(&self) -> i32 {
        self.x
    }

    #[cfg(any(test, debug_assertions))]
    fn bad(&self) -> i32 {
        nonexistent_fn()
    }

    #[cfg(all(not(test), not(debug_assertions)))]
    fn kept(&self) -> i32 {
        self.x + 2
    }

    #[cfg(not(any(test, debug_assertions)))]
    fn kept2(&self) -> i32 {
        self.z * 3
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: S = S { x: n, z: 1 };
    let a: A = A { x: 0 };
    let mut r: i32 = s.base() + s.kept() + s.kept2() + a.x;
    let q: Q = Q { v: r };
    let d: String = format!("{:?}", q);
    r = r + d.len() as i32;
    r
}
