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

struct Holder {
    e: E,
    other: i32,
}

struct Holder2 {
    e: E,
    other: Inner,
}

fn f_arm_end() -> i32 {
    let h = Holder {
        e: E::B(Inner { v: 3 }),
        other: 0,
    };
    match h.e {
        E::A => {}
        E::B(x) => {
            let z: i32 = x.v;
            let _ = z;
        }
    }
    let s: i32 = unsafe { SEQ };
    s
}

fn f_explicit_drop() -> i32 {
    let h = Holder {
        e: E::B(Inner { v: 3 }),
        other: 0,
    };
    match h.e {
        E::A => {}
        E::B(x) => {
            drop(x);
        }
    }
    let s: i32 = unsafe { SEQ };
    s
}

fn f_move_bind() -> i32 {
    let h = Holder {
        e: E::B(Inner { v: 3 }),
        other: 0,
    };
    match h.e {
        E::A => {}
        E::B(x) => {
            let y: Inner = x;
            let z: i32 = y.v;
            let _ = z;
        }
    }
    let s: i32 = unsafe { SEQ };
    s
}

fn f_other_field() -> i32 {
    let h = Holder2 {
        e: E::B(Inner { v: 3 }),
        other: Inner { v: 4 },
    };
    match h.e {
        E::A => {}
        E::B(x) => {
            let z: i32 = x.v;
            let _ = z;
        }
    }
    let after: i32 = unsafe { SEQ };
    let r: i32 = h.other.v;
    r * 100 + after
}

fn f_guard(n: i32) -> i32 {
    let h = Holder {
        e: E::B(Inner { v: 3 }),
        other: 0,
    };
    let r: i32 = match h.e {
        E::B(x) if x.v > n => 1,
        E::B(x) => 2,
        E::A => 0,
    };
    r
}

fn f_unit() -> i32 {
    let h = Holder {
        e: E::A,
        other: 0,
    };
    match h.e {
        E::A => {}
        E::B(x) => {
            let z: i32 = x.v;
            let _ = z;
        }
    }
    let s: i32 = unsafe { SEQ };
    s
}

fn f_value() -> i32 {
    let h = Holder {
        e: E::B(Inner { v: 5 }),
        other: 0,
    };
    let r: i32 = match h.e {
        E::B(x) => x.v,
        E::A => 0,
    };
    r
}

fn f_reassign() -> i32 {
    let mut h = Holder {
        e: E::B(Inner { v: 3 }),
        other: 0,
    };
    match h.e {
        E::A => {}
        E::B(x) => {
            let z: i32 = x.v;
            let _ = z;
        }
    }
    h.e = E::B(Inner { v: 7 });
    let s: i32 = unsafe { SEQ };
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe {
        SEQ = 0;
    }
    let v1: i32 = f_arm_end();
    let q1: i32 = unsafe { SEQ };
    if v1 == 3 {
        r += bit;
    }
    bit = bit * 2;
    if q1 == 3 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v2: i32 = f_explicit_drop();
    let q2: i32 = unsafe { SEQ };
    if v2 == 3 {
        r += bit;
    }
    bit = bit * 2;
    if q2 == 3 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v3: i32 = f_move_bind();
    let q3: i32 = unsafe { SEQ };
    if v3 == 3 {
        r += bit;
    }
    bit = bit * 2;
    if q3 == 3 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v5: i32 = f_other_field();
    let q5: i32 = unsafe { SEQ };
    if v5 == 403 {
        r += bit;
    }
    bit = bit * 2;
    if q5 == 34 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let g1: i32 = f_guard(10);
    let gs1: i32 = unsafe { SEQ };
    unsafe {
        SEQ = 0;
    }
    let g2: i32 = f_guard(0);
    let gs2: i32 = unsafe { SEQ };
    if g1 == 2 {
        r += bit;
    }
    bit = bit * 2;
    if gs1 == 3 {
        r += bit;
    }
    bit = bit * 2;
    if g2 == 1 {
        r += bit;
    }
    bit = bit * 2;
    if gs2 == 3 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v7: i32 = f_unit();
    let q7: i32 = unsafe { SEQ };
    if v7 == 0 {
        r += bit;
    }
    bit = bit * 2;
    if q7 == 0 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v8: i32 = f_value();
    let q8: i32 = unsafe { SEQ };
    if v8 == 5 {
        r += bit;
    }
    bit = bit * 2;
    if q8 == 5 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v9: i32 = f_reassign();
    let q9: i32 = unsafe { SEQ };
    if v9 == 3 {
        r += bit;
    }
    bit = bit * 2;
    if q9 == 37 {
        r += bit;
    }
    r + n * 0
}
