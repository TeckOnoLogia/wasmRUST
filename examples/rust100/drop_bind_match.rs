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

fn f_opt_unused() {
    let o: Option<Inner> = Some(Inner { v: 1 });
    if let Some(x) = o {
    }
}

fn f_opt_drop() {
    let o: Option<Inner> = Some(Inner { v: 2 });
    if let Some(x) = o {
        drop(x);
    }
}

fn f_opt_none() {
    let o: Option<Inner> = None;
    if let Some(x) = o {
    }
}

fn f_enum_unused() {
    let e: E = E::B(Inner { v: 3 });
    match e {
        E::A => {}
        E::B(x) => {}
    }
}

fn f_enum_drop() {
    let e: E = E::B(Inner { v: 4 });
    match e {
        E::A => {}
        E::B(x) => {
            drop(x);
        }
    }
}

fn f_enum_unit() {
    let e: E = E::A;
    match e {
        E::A => {}
        E::B(x) => {}
    }
}

fn f_early(n: i32) {
    let e: E = E::B(Inner { v: 5 });
    match e {
        E::A => {}
        E::B(x) => {
            if n > 0 {
                return;
            }
        }
    }
}

fn f_move() {
    let e: E = E::B(Inner { v: 6 });
    match e {
        E::A => {}
        E::B(x) => {
            let y: Inner = x;
        }
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe {
        SEQ = 0;
    }
    f_opt_unused();
    if unsafe { SEQ } == 1 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    f_opt_drop();
    if unsafe { SEQ } == 2 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    f_opt_none();
    if unsafe { SEQ } == 0 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    f_enum_unused();
    if unsafe { SEQ } == 3 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    f_enum_drop();
    if unsafe { SEQ } == 4 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    f_enum_unit();
    if unsafe { SEQ } == 0 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    f_early(1);
    if unsafe { SEQ } == 5 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    f_early(0);
    if unsafe { SEQ } == 5 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    f_move();
    if unsafe { SEQ } == 6 {
        r += bit;
    }
    r + n * 0
}
