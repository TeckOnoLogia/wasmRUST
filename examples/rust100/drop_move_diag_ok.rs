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

enum E1 {
    A,
    B(i32),
}

impl Drop for E1 {
    fn drop(&mut self) {
        unsafe {
            SEQ = SEQ * 10 + 1;
        }
    }
}

enum EC {
    A,
    B(Option<i32>),
}

impl Drop for EC {
    fn drop(&mut self) {
        unsafe {
            SEQ = SEQ * 10 + 2;
        }
    }
}

enum N {
    A,
    B(Inner),
}

struct S3 {
    e: N,
    other: i32,
}

impl Drop for S3 {
    fn drop(&mut self) {
        unsafe {
            SEQ = SEQ * 10 + 3;
        }
    }
}

fn f_copy(n: i32) -> i32 {
    let e: E1 = E1::B(n);
    let r: i32 = match e {
        E1::A => 0,
        E1::B(x) => x,
    };
    r
}

fn f_opt_copy() -> i32 {
    let e: EC = EC::B(Some(7));
    let r: i32 = match e {
        EC::A => 0,
        EC::B(v) => v.unwrap_or(-1),
    };
    r
}

fn f_unit() -> i32 {
    let e: E1 = E1::A;
    let r: i32 = match e {
        E1::A => 0,
        E1::B(x) => x,
    };
    r
}

fn f_wild() -> i32 {
    let e: E1 = E1::B(9);
    let r: i32 = match e {
        E1::A => 0,
        E1::B(_) => 1,
    };
    r
}

fn f_field_no_move() -> i32 {
    let s: S3 = S3 {
        e: N::B(Inner { v: 3 }),
        other: 0,
    };
    match s.e {
        N::A => {}
        N::B(_) => {}
    }
    1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe {
        SEQ = 0;
    }
    let v1: i32 = f_copy(5);
    let q1: i32 = unsafe { SEQ };
    if v1 == 5 {
        r += bit;
    }
    bit = bit * 2;
    if q1 == 1 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v2: i32 = f_opt_copy();
    let q2: i32 = unsafe { SEQ };
    if v2 == 7 {
        r += bit;
    }
    bit = bit * 2;
    if q2 == 2 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v3: i32 = f_unit();
    let q3: i32 = unsafe { SEQ };
    if v3 == 0 {
        r += bit;
    }
    bit = bit * 2;
    if q3 == 1 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v4: i32 = f_wild();
    let q4: i32 = unsafe { SEQ };
    if v4 == 1 {
        r += bit;
    }
    bit = bit * 2;
    if q4 == 1 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v5: i32 = f_field_no_move();
    let q5: i32 = unsafe { SEQ };
    if v5 == 1 {
        r += bit;
    }
    bit = bit * 2;
    if q5 == 33 {
        r += bit;
    }
    r + n * 0
}
