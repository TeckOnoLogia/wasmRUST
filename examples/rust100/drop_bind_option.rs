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
}

fn mk3() -> Option<Inner> {
    Some(Inner { v: 3 })
}

fn mk9() -> Option<Inner> {
    Some(Inner { v: 9 })
}

fn mke() -> Option<E> {
    Some(E::B(Inner { v: 4 }))
}

fn f_unused() {
    if let Some(x) = mk3() {
    }
}

fn f_drop() {
    if let Some(x) = mk3() {
        drop(x);
    }
}

fn f_move() {
    if let Some(x) = mk3() {
        let y: Inner = x;
    }
}

fn f_early(n: i32) -> i32 {
    if let Some(x) = mk9() {
        if n > 0 {
            return 1;
        }
    }
    0
}

fn f_enum() {
    if let Some(x) = mke() {
    }
}

fn f_read() -> i32 {
    let mut r: i32 = 0;
    if let Some(x) = mk3() {
        r = x.v;
    }
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe {
        SEQ = 0;
    }
    f_unused();
    if unsafe { SEQ } == 3 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    f_drop();
    if unsafe { SEQ } == 3 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    f_move();
    if unsafe { SEQ } == 3 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let e1: i32 = f_early(1);
    if e1 == 1 && unsafe { SEQ } == 9 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let e0: i32 = f_early(0);
    if e0 == 0 && unsafe { SEQ } == 9 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    f_enum();
    if unsafe { SEQ } == 4 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v: i32 = f_read();
    if v == 3 && unsafe { SEQ } == 3 {
        r += bit;
    }
    r + n * 0
}
