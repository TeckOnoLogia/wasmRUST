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

fn vm_opt_unit() -> i32 {
    let o: Option<Inner> = Some(Inner { v: 3 });
    let r: i32 = match o {
        Some(_x) => 7,
        None => 0,
    };
    r
}

fn vm_payload() -> i32 {
    let e: E = E::B(Inner { v: 2 });
    let r: i32 = match e {
        E::A => 0,
        E::B(x) => 4,
    };
    r
}

fn vm_move_arm() -> i32 {
    let o: Option<Inner> = Some(Inner { v: 5 });
    let r: i32 = match o {
        Some(x) => {
            let z: Inner = x;
            9
        }
        None => 0,
    };
    r
}

fn vm_early(n: i32) -> i32 {
    let o: Option<Inner> = Some(Inner { v: 6 });
    let r: i32 = match o {
        Some(x) => {
            if n > 0 {
                return 1;
            }
            8
        }
        None => 0,
    };
    r
}

fn vm_wild() -> i32 {
    let o: Option<Inner> = Some(Inner { v: 4 });
    let r: i32 = match o {
        Some(_) => 7,
        None => 0,
    };
    r
}

fn vm_guard(n: i32) -> i32 {
    let e: E = E::B(Inner { v: 7 });
    let r: i32 = match e {
        E::B(x) if x.v > n => 1,
        E::B(x) => 2,
        E::A => 0,
    };
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe {
        SEQ = 0;
    }
    let v1: i32 = vm_opt_unit();
    let s1: i32 = unsafe { SEQ };
    if v1 == 7 {
        r += bit;
    }
    bit = bit * 2;
    if s1 == 3 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v2: i32 = vm_payload();
    let s2: i32 = unsafe { SEQ };
    if v2 == 4 {
        r += bit;
    }
    bit = bit * 2;
    if s2 == 2 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v3: i32 = vm_move_arm();
    let s3: i32 = unsafe { SEQ };
    if v3 == 9 {
        r += bit;
    }
    bit = bit * 2;
    if s3 == 5 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v4a: i32 = vm_early(1);
    let s4a: i32 = unsafe { SEQ };
    unsafe {
        SEQ = 0;
    }
    let v4b: i32 = vm_early(0);
    let s4b: i32 = unsafe { SEQ };
    if v4a == 1 {
        r += bit;
    }
    bit = bit * 2;
    if v4b == 8 {
        r += bit;
    }
    bit = bit * 2;
    if s4a == 6 {
        r += bit;
    }
    bit = bit * 2;
    if s4b == 6 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v5: i32 = vm_wild();
    let s5: i32 = unsafe { SEQ };
    if v5 == 7 {
        r += bit;
    }
    bit = bit * 2;
    if s5 == 4 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v6a: i32 = vm_guard(0);
    let s6a: i32 = unsafe { SEQ };
    unsafe {
        SEQ = 0;
    }
    let v6b: i32 = vm_guard(100);
    let s6b: i32 = unsafe { SEQ };
    if v6a == 1 {
        r += bit;
    }
    bit = bit * 2;
    if v6b == 2 {
        r += bit;
    }
    bit = bit * 2;
    if s6a == 7 {
        r += bit;
    }
    bit = bit * 2;
    if s6b == 7 {
        r += bit;
    }
    r + n * 0
}
