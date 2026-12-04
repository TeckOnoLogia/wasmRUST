static mut SEQ: i32 = 0;

struct Inner {
    v: i32,
}

impl Drop for Inner {
    fn drop(&mut self) {
        unsafe {
            SEQ = SEQ * 10 + self.v;
        }
    }
}

enum E {
    A,
    B(Inner),
    C { i: Inner, k: i32 },
}

enum W {
    X(i32),
    Y(Inner, Inner),
}

impl Drop for W {
    fn drop(&mut self) {
        unsafe {
            SEQ = SEQ * 10 + 9;
        }
    }
}

enum F {
    P(E),
    Q,
}

fn ea() {
    let e: E = E::A;
}

fn eb() {
    let e: E = E::B(Inner { v: 3 });
}

fn ec() {
    let e: E = E::C {
        i: Inner { v: 5 },
        k: 1,
    };
}

fn wy() {
    let w: W = W::Y(Inner { v: 2 }, Inner { v: 4 });
}

fn wx() {
    let w: W = W::X(7);
}

fn eearly(n: i32) -> i32 {
    let e: E = E::B(Inner { v: 6 });
    if n > 0 {
        return 1;
    }
    0
}

fn fdeep() {
    let f: F = F::P(E::B(Inner { v: 9 }));
}

fn opt(n: i32) -> i32 {
    let o: Option<Inner> = if n > 0 {
        Some(Inner { v: 8 })
    } else {
        None
    };
    0
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe {
        SEQ = 0;
    }
    ea();
    if unsafe { SEQ } == 0 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    eb();
    if unsafe { SEQ } == 3 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    ec();
    if unsafe { SEQ } == 5 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    wy();
    if unsafe { SEQ } == 924 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    wx();
    if unsafe { SEQ } == 9 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let e1: i32 = eearly(1);
    if e1 == 1 && unsafe { SEQ } == 6 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let e0: i32 = eearly(0);
    if e0 == 0 && unsafe { SEQ } == 6 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    fdeep();
    if unsafe { SEQ } == 9 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    opt(1);
    if unsafe { SEQ } == 8 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    opt(0);
    if unsafe { SEQ } == 0 {
        r += bit;
    }
    r + n * 0
}
