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

struct Outer {
    a: Inner,
    b: i32,
}

struct WithOwn {
    x: i32,
    a: Inner,
    c: Inner,
}

impl Drop for WithOwn {
    fn drop(&mut self) {
        unsafe {
            SEQ = SEQ * 10 + 9;
        }
    }
}

struct Mid {
    i: Inner,
    k: i32,
}

struct Top {
    m: Mid,
}

fn plain() {
    let o: Outer = Outer {
        a: Inner { v: 1 },
        b: 2,
    };
}

fn own() {
    let w: WithOwn = WithOwn {
        x: 0,
        a: Inner { v: 3 },
        c: Inner { v: 4 },
    };
}

fn deep() {
    let t: Top = Top {
        m: Mid {
            i: Inner { v: 5 },
            k: 6,
        },
    };
}

fn explicit() {
    let w: WithOwn = WithOwn {
        x: 0,
        a: Inner { v: 7 },
        c: Inner { v: 8 },
    };
    drop(w);
}

fn early(n: i32) -> i32 {
    let w: WithOwn = WithOwn {
        x: 0,
        a: Inner { v: 2 },
        c: Inner { v: 1 },
    };
    if n > 0 {
        return 1;
    }
    0
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe {
        SEQ = 0;
    }
    plain();
    let s1: i32 = unsafe { SEQ };
    if s1 == 1 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    own();
    let s2: i32 = unsafe { SEQ };
    if s2 == 934 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    deep();
    let s3: i32 = unsafe { SEQ };
    if s3 == 5 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    explicit();
    let s4: i32 = unsafe { SEQ };
    if s4 == 978 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let e1: i32 = early(1);
    let s5: i32 = unsafe { SEQ };
    if e1 == 1 && s5 == 921 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        SEQ = 0;
    }
    let e0: i32 = early(0);
    let s6: i32 = unsafe { SEQ };
    if e0 == 0 && s6 == 921 {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::needs_drop::<Outer>() {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::needs_drop::<Mid>() {
        r += bit;
    }
    bit = bit * 2;
    if !std::mem::needs_drop::<i32>() {
        r += bit;
    }
    r + n * 0
}
