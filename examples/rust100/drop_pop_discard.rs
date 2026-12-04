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

enum EV {
    A,
    B(Inner),
}

fn f_pop() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    v.pop();
    let s: i32 = unsafe { SEQ };
    s
}

fn f_remove0() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    v.push(Inner { v: 3 });
    v.remove(0);
    let s: i32 = unsafe { SEQ };
    s
}

fn f_remove1() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    v.push(Inner { v: 3 });
    v.remove(1);
    let s: i32 = unsafe { SEQ };
    s
}

fn f_remove2() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    v.push(Inner { v: 3 });
    v.remove(2);
    let s: i32 = unsafe { SEQ };
    s
}

fn f_empty() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.pop();
    let s: i32 = unsafe { SEQ };
    s
}

fn f_enum_pop() -> i32 {
    let mut v: Vec<EV> = Vec::new();
    v.push(EV::B(Inner { v: 1 }));
    v.push(EV::A);
    v.push(EV::B(Inner { v: 2 }));
    v.pop();
    let s: i32 = unsafe { SEQ };
    s
}

fn f_enum_rem() -> i32 {
    let mut v: Vec<EV> = Vec::new();
    v.push(EV::B(Inner { v: 1 }));
    v.push(EV::A);
    v.push(EV::B(Inner { v: 2 }));
    v.remove(0);
    let s: i32 = unsafe { SEQ };
    s
}

fn f_loop() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    v.push(Inner { v: 3 });
    while v.len() > 0 {
        v.pop();
    }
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
    let v1: i32 = f_pop();
    let q1: i32 = unsafe { SEQ };
    if v1 == 2 {
        r += bit;
    }
    bit = bit * 2;
    if q1 == 21 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v2: i32 = f_remove0();
    let q2: i32 = unsafe { SEQ };
    if v2 == 1 {
        r += bit;
    }
    bit = bit * 2;
    if q2 == 123 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v3: i32 = f_remove1();
    let q3: i32 = unsafe { SEQ };
    if v3 == 2 {
        r += bit;
    }
    bit = bit * 2;
    if q3 == 213 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v4: i32 = f_remove2();
    let q4: i32 = unsafe { SEQ };
    if v4 == 3 {
        r += bit;
    }
    bit = bit * 2;
    if q4 == 312 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v5: i32 = f_empty();
    let q5: i32 = unsafe { SEQ };
    if v5 == 0 {
        r += bit;
    }
    bit = bit * 2;
    if q5 == 0 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v6: i32 = f_enum_pop();
    let q6: i32 = unsafe { SEQ };
    if v6 == 2 {
        r += bit;
    }
    bit = bit * 2;
    if q6 == 21 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v7: i32 = f_enum_rem();
    let q7: i32 = unsafe { SEQ };
    if v7 == 1 {
        r += bit;
    }
    bit = bit * 2;
    if q7 == 12 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v8: i32 = f_loop();
    let q8: i32 = unsafe { SEQ };
    if v8 == 321 {
        r += bit;
    }
    bit = bit * 2;
    if q8 == 321 {
        r += bit;
    }
    r + n * 0
}
