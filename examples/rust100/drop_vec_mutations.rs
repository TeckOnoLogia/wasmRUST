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

struct Holder {
    xs: Vec<Inner>,
    tag: i32,
}

fn clear1() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    v.push(Inner { v: 3 });
    v.clear();
}

fn clear_reuse() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 4 });
    v.clear();
    v.push(Inner { v: 5 });
}

fn trunc1() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    v.push(Inner { v: 3 });
    v.push(Inner { v: 4 });
    v.truncate(2);
}

fn trunc0() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    v.truncate(0);
}

fn trunc_big() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.truncate(5);
}

fn field_clear() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 6 });
    let mut h: Holder = Holder { xs: v, tag: 0 };
    h.xs.clear();
}

fn field_trunc() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 7 });
    v.push(Inner { v: 8 });
    v.push(Inner { v: 9 });
    let mut h: Holder = Holder { xs: v, tag: 0 };
    h.xs.truncate(1);
}

fn clear_empty() {
    let mut v: Vec<Inner> = Vec::new();
    v.clear();
}

fn clear_scalar() {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.clear();
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe {
        SEQ = 0;
    }
    clear1();
    if unsafe { SEQ } == 123 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    clear_reuse();
    if unsafe { SEQ } == 45 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    trunc1();
    if unsafe { SEQ } == 3412 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    trunc0();
    if unsafe { SEQ } == 12 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    trunc_big();
    if unsafe { SEQ } == 1 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    field_clear();
    if unsafe { SEQ } == 6 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    field_trunc();
    if unsafe { SEQ } == 897 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    clear_empty();
    if unsafe { SEQ } == 0 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    clear_scalar();
    if unsafe { SEQ } == 0 {
        r += bit;
    }
    r + n * 0
}
