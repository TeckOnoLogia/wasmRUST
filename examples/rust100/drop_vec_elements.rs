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
    xs: Vec<Inner>,
    tag: i32,
}

fn vec1() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
}

fn vec_empty() {
    let v: Vec<Inner> = Vec::new();
}

fn vec_enum() {
    let mut v: Vec<E> = Vec::new();
    v.push(E::B(Inner { v: 3 }));
    v.push(E::A);
    v.push(E::B(Inner { v: 4 }));
}

fn vec_explicit() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 5 });
    drop(v);
}

fn holder() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 6 });
    let h: Holder = Holder { xs: v, tag: 0 };
}

fn vec_early(n: i32) -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 7 });
    if n > 0 {
        return 1;
    }
    0
}

fn vec_move() -> i32 {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 8 });
    let w: Vec<Inner> = v;
    let m: i32 = w.len() as i32;
    m
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe {
        SEQ = 0;
    }
    vec1();
    if unsafe { SEQ } == 12 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    vec_empty();
    if unsafe { SEQ } == 0 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    vec_enum();
    if unsafe { SEQ } == 34 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    vec_explicit();
    if unsafe { SEQ } == 5 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    holder();
    if unsafe { SEQ } == 6 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let e1: i32 = vec_early(1);
    if e1 == 1 && unsafe { SEQ } == 7 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let e0: i32 = vec_early(0);
    if e0 == 0 && unsafe { SEQ } == 7 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let m: i32 = vec_move();
    if m == 1 && unsafe { SEQ } == 8 {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::needs_drop::<Vec<Inner>>() {
        r += bit;
    }
    r + n * 0
}
