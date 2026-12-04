use std::mem::ManuallyDrop;

static mut N: i32 = 0;

struct R {
    v: i32,
}

impl Drop for R {
    fn drop(&mut self) {
        unsafe {
            N = N + self.v;
        }
    }
}

struct S {
    s: String,
}

struct P {
    x: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe {
        N = 0;
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let a: R = R { v: 5 };
    std::mem::forget(a);
    let na: i32 = unsafe { N };
    if na == 0 {
        r += bit;
    }
    bit = bit * 2;
    let b: R = R { v: 3 };
    let md: ManuallyDrop<R> = ManuallyDrop::new(b);
    let c: R = ManuallyDrop::into_inner(md);
    drop(c);
    let nb: i32 = unsafe { N };
    if nb == 3 {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::needs_drop::<R>() {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::needs_drop::<String>() {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::needs_drop::<S>() {
        r += bit;
    }
    bit = bit * 2;
    if !std::mem::needs_drop::<i32>() {
        r += bit;
    }
    bit = bit * 2;
    if !std::mem::needs_drop::<P>() {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::needs_drop::<Vec<i32>>() {
        r += bit;
    }
    bit = bit * 2;
    let s: ManuallyDrop<i32> = ManuallyDrop::new(5);
    let s2: i32 = ManuallyDrop::into_inner(s);
    if s2 == 5 {
        r += bit;
    }
    bit = bit * 2;
    if std::mem::needs_drop::<Option<String>>() {
        r += bit;
    }
    bit = bit * 2;
    if !std::mem::needs_drop::<Option<i32>>() {
        r += bit;
    }
    r + n * 0
}
