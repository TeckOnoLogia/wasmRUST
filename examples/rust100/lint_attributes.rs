#![allow(dead_code)]
#![deny(unused_mut)]

#[allow(dead_code)]
#[inline]
#[must_use]
#[doc = "hilfsfunktion"]
#[cold]
#[track_caller]
fn helper(#[allow(unused)] x: i32) -> i32 {
    x + 1
}

#[must_use]
#[repr(C)]
#[derive(Clone, PartialEq)]
struct S {
    /// dokumentiertes feld
    #[allow(dead_code)]
    a: i32,
    #[must_use]
    b: i32,
}

#[must_use]
#[repr(u8)]
#[derive(Clone, PartialEq)]
enum E {
    #[allow(dead_code)]
    A,
    #[must_use]
    B(#[allow(unused)] i32),
    C {
        #[allow(dead_code)]
        x: i32,
        y: i32,
    },
}

trait T {
    #[must_use]
    fn val(&self) -> i32;
}

#[allow(dead_code)]
impl S {
    #[inline]
    fn sum(&self) -> i32 {
        self.a + self.b
    }
}

impl T for S {
    #[inline]
    fn val(&self) -> i32 {
        self.a * 2
    }
}

#[allow(dead_code)]
const K: i32 = 5;
#[must_use]
static G: i32 = 7;

#[no_mangle]
#[allow(clippy::needless_return)]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    #[allow(unused_variables)]
    let unused: i32 = 9;
    if helper(n) == n + 1 {
        r += bit;
    }
    bit = bit * 2;

    let s: S = S { a: 2, b: 3 };
    if s.sum() == 5 {
        r += bit;
    }
    bit = bit * 2;
    if s.val() == 4 {
        r += bit;
    }
    bit = bit * 2;

    let e1: E = E::B(4);
    let e2: E = E::C { x: 6, y: 8 };
    let e3: E = E::A;
    match e1 {
        #[allow(unused)]
        E::B(v) => {
            if v == 4 {
                r += bit;
            }
        }
        #[allow(unused)]
        E::A => {}
        #[allow(unused)]
        E::C { x, y } => {}
    }
    bit = bit * 2;
    match e2 {
        E::C { x, y } => {
            if x + y == 14 {
                r += bit;
            }
        }
        _ => {}
    }
    bit = bit * 2;
    if matches!(e3, E::A) {
        r += bit;
    }
    bit = bit * 2;

    let mut acc: i32 = 0;
    for i in 0..2 {
        acc += i;
    }
    if acc == 1 {
        r += bit;
    }
    bit = bit * 2;

    let v: Vec<i32> = vec![1, 2, 3];
    let any: bool = v.iter().any(|#[allow(unused)] x| *x == 2);
    if any {
        r += bit;
    }
    bit = bit * 2;

    if K + G == 12 {
        r += bit;
    }
    bit = bit * 2;

    #[allow(unused_mut)]
    let mut m: i32 = n;
    m += 1;
    if m == n + 1 {
        r += bit;
    }
    bit = bit * 2;

    let c: E = e1.clone();
    if c == E::B(4) {
        r += bit;
    }

    r + n * 0
}
