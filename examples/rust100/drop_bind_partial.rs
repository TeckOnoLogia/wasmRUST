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
    B(Inner, Inner),
    C { i: Inner, k: Inner },
    D,
}

fn pm_first_bind() {
    let e: E = E::B(Inner { v: 1 }, Inner { v: 2 });
    match e {
        E::B(a, _) => {
            let z: i32 = a.v;
            let _ = z;
        }
        _ => {}
    }
}

fn pm_second_bind() {
    let e: E = E::B(Inner { v: 1 }, Inner { v: 2 });
    match e {
        E::B(_, b) => {
            let z: i32 = b.v;
            let _ = z;
        }
        _ => {}
    }
}

fn pm_value() -> i32 {
    let e: E = E::B(Inner { v: 1 }, Inner { v: 2 });
    let r: i32 = match e {
        E::B(a, _) => a.v,
        _ => 0,
    };
    r
}

fn pm_struct() {
    let e: E = E::C {
        i: Inner { v: 3 },
        k: Inner { v: 4 },
    };
    match e {
        E::C { i, .. } => {
            let z: i32 = i.v;
            let _ = z;
        }
        _ => {}
    }
}

fn pm_all_wild() {
    let e: E = E::C {
        i: Inner { v: 3 },
        k: Inner { v: 4 },
    };
    match e {
        E::C { .. } => {}
        _ => {}
    }
}

fn pm_early(n: i32) {
    let e: E = E::B(Inner { v: 5 }, Inner { v: 6 });
    match e {
        E::B(a, _) => {
            if n > 0 {
                return;
            }
            let z: i32 = a.v;
            let _ = z;
        }
        _ => {}
    }
}

fn pm_guard(n: i32) -> i32 {
    let e: E = E::B(Inner { v: 1 }, Inner { v: 2 });
    let r: i32 = match e {
        E::B(a, _) if a.v > n => 1,
        E::B(_, b) => b.v,
        _ => 0,
    };
    r
}

fn pmv_early(n: i32) -> i32 {
    let e: E = E::B(Inner { v: 1 }, Inner { v: 2 });
    let r: i32 = match e {
        E::B(a, _) => {
            if n > 0 {
                return 1;
            }
            let z: i32 = a.v;
            z + 10
        }
        _ => 0,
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
    pm_first_bind();
    let s1: i32 = unsafe { SEQ };
    if s1 == 12 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    pm_second_bind();
    let s2: i32 = unsafe { SEQ };
    if s2 == 21 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let v3: i32 = pm_value();
    let s3: i32 = unsafe { SEQ };
    if v3 == 1 {
        r += bit;
    }
    bit = bit * 2;
    if s3 == 12 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    pm_struct();
    let s4: i32 = unsafe { SEQ };
    if s4 == 34 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    pm_all_wild();
    let s5: i32 = unsafe { SEQ };
    if s5 == 34 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    pm_early(1);
    let s6a: i32 = unsafe { SEQ };
    unsafe {
        SEQ = 0;
    }
    pm_early(0);
    let s6b: i32 = unsafe { SEQ };
    if s6a == 56 {
        r += bit;
    }
    bit = bit * 2;
    if s6b == 56 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let g1: i32 = pm_guard(10);
    let gs1: i32 = unsafe { SEQ };
    unsafe {
        SEQ = 0;
    }
    let g2: i32 = pm_guard(0);
    let gs2: i32 = unsafe { SEQ };
    if g1 == 2 {
        r += bit;
    }
    bit = bit * 2;
    if gs1 == 21 {
        r += bit;
    }
    bit = bit * 2;
    if g2 == 1 {
        r += bit;
    }
    bit = bit * 2;
    if gs2 == 12 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let p1: i32 = pmv_early(1);
    let ps1: i32 = unsafe { SEQ };
    unsafe {
        SEQ = 0;
    }
    let p0: i32 = pmv_early(0);
    let ps0: i32 = unsafe { SEQ };
    if p1 == 1 {
        r += bit;
    }
    bit = bit * 2;
    if p0 == 11 {
        r += bit;
    }
    bit = bit * 2;
    if ps1 == 12 {
        r += bit;
    }
    bit = bit * 2;
    if ps0 == 12 {
        r += bit;
    }
    r + n * 0
}
