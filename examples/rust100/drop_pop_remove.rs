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

fn pop_basic() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    let mut out: i32 = 0;
    if let Some(x) = v.pop() {
        out = x.v;
    }
    let s: i32 = unsafe { SEQ };
    out * 10 + s
}

fn pop_empty() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    let mut out: i32 = 0;
    if let Some(x) = v.pop() {
        out = x.v;
    } else {
        out = 7;
    }
    out
}

fn pop_explicit_drop() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    if let Some(x) = v.pop() {
        drop(x);
    }
    let s: i32 = unsafe { SEQ };
    s
}

fn pop_move() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    if let Some(x) = v.pop() {
        let y: Inner = x;
        let z: i32 = y.v;
        let _ = z;
    }
    let s: i32 = unsafe { SEQ };
    s
}

fn pop_early(n: i32) -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    if let Some(x) = v.pop() {
        if n > 0 {
            return 1;
        }
        let z: i32 = x.v;
        let _ = z;
    }
    8
}

fn rem0() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    v.push(Inner { v: 3 });
    let x: Inner = v.remove(0);
    let r: i32 = x.v;
    r
}

fn rem1() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    v.push(Inner { v: 3 });
    let x: Inner = v.remove(1);
    let r: i32 = x.v;
    r
}

fn pop_enum() -> i32 {
    let mut v: Vec<EV> = Vec::new();
    v.push(EV::B(Inner { v: 1 }));
    v.push(EV::A);
    v.push(EV::B(Inner { v: 2 }));
    let mut r: i32 = 0;
    if let Some(x) = v.pop() {
        r = match x {
            EV::A => 0,
            EV::B(i) => i.v,
        };
    }
    let s: i32 = unsafe { SEQ };
    r * 10 + s
}

fn rem_enum() -> i32 {
    let mut v: Vec<EV> = Vec::new();
    v.push(EV::B(Inner { v: 1 }));
    v.push(EV::A);
    v.push(EV::B(Inner { v: 2 }));
    let x: EV = v.remove(0);
    let r0: i32 = match x {
        EV::A => 0,
        EV::B(i) => i.v,
    };
    let r: i32 = r0;
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe {
        SEQ = 0;
    }
    let v1: i32 = pop_basic();
    if v1 == 22 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v2: i32 = pop_empty();
    if v2 == 7 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v3: i32 = pop_explicit_drop();
    if v3 == 2 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v4: i32 = pop_move();
    if v4 == 2 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v6a: i32 = pop_early(1);
    let q6a: i32 = unsafe { SEQ };
    unsafe {
        SEQ = 0;
    }
    let v6b: i32 = pop_early(0);
    let q6b: i32 = unsafe { SEQ };
    if v6a == 1 {
        r += bit;
    }
    bit = bit * 2;
    if q6a == 21 {
        r += bit;
    }
    bit = bit * 2;
    if v6b == 8 {
        r += bit;
    }
    bit = bit * 2;
    if q6b == 21 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v7: i32 = rem0();
    let q7: i32 = unsafe { SEQ };
    if v7 == 1 {
        r += bit;
    }
    bit = bit * 2;
    if q7 == 123 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v8: i32 = rem1();
    let q8: i32 = unsafe { SEQ };
    if v8 == 2 {
        r += bit;
    }
    bit = bit * 2;
    if q8 == 213 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v9: i32 = pop_enum();
    let q9: i32 = unsafe { SEQ };
    if v9 == 22 {
        r += bit;
    }
    bit = bit * 2;
    if q9 == 21 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v10: i32 = rem_enum();
    let q10: i32 = unsafe { SEQ };
    if v10 == 1 {
        r += bit;
    }
    bit = bit * 2;
    if q10 == 12 {
        r += bit;
    }
    r + n * 0
}
