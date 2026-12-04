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

enum K {
    A,
    B,
}

impl Drop for K {
    fn drop(&mut self) {
        unsafe {
            N = N + 1;
        }
    }
}

struct S {
    s: String,
}

impl Drop for S {
    fn drop(&mut self) {
        unsafe {
            let l: i32 = self.s.len() as i32;
            N = N + l;
        }
    }
}

fn mk(v: i32) -> R {
    R { v }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe {
        N = 0;
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let a: R = R { v: 5 };
    drop(a);
    let mut na: i32 = 0;
    unsafe {
        na = N;
    }
    if na == 5 {
        r += bit;
    }
    bit = bit * 2;
    let b: R = R { v: 7 };
    drop(b);
    let mut nb: i32 = 0;
    unsafe {
        nb = N;
    }
    if nb == 12 {
        r += bit;
    }
    bit = bit * 2;
    let mut i: i32 = 0;
    while i < 3 {
        let c: R = R { v: i + 1 };
        drop(c);
        i += 1;
    }
    let mut nc: i32 = 0;
    unsafe {
        nc = N;
    }
    if nc == 18 {
        r += bit;
    }
    bit = bit * 2;
    let e: K = K::A;
    drop(e);
    let mut ne: i32 = 0;
    unsafe {
        ne = N;
    }
    if ne == 19 {
        r += bit;
    }
    bit = bit * 2;
    let s: S = S {
        s: String::from("abc"),
    };
    drop(s);
    let mut ns: i32 = 0;
    unsafe {
        ns = N;
    }
    if ns == 22 {
        r += bit;
    }
    bit = bit * 2;
    let d: R = mk(4);
    drop(d);
    let mut nd: i32 = 0;
    unsafe {
        nd = N;
    }
    if nd == 26 {
        r += bit;
    }
    bit = bit * 2;
    let g: R = R { v: 2 };
    std::mem::drop(g);
    let mut ng: i32 = 0;
    unsafe {
        ng = N;
    }
    if ng == 28 {
        r += bit;
    }
    bit = bit * 2;
    if true {
        let h: R = R { v: 3 };
        drop(h);
    }
    let mut nh: i32 = 0;
    unsafe {
        nh = N;
    }
    if nh == 31 {
        r += bit;
    }
    bit = bit * 2;
    let mut i2: i32 = 0;
    loop {
        let x: R = R { v: 1 };
        drop(x);
        i2 += 1;
        if i2 == 2 {
            break;
        }
    }
    let mut nl: i32 = 0;
    unsafe {
        nl = N;
    }
    if nl == 33 {
        r += bit;
    }
    bit = bit * 2;
    let k2: K = K::B;
    drop(k2);
    let mut nk: i32 = 0;
    unsafe {
        nk = N;
    }
    if nk == 34 {
        r += bit;
    }
    bit = bit * 2;
    let s2: S = S {
        s: String::from("de"),
    };
    drop(s2);
    let mut ns2: i32 = 0;
    unsafe {
        ns2 = N;
    }
    if ns2 == 36 {
        r += bit;
    }
    bit = bit * 2;
    let fin: i32 = unsafe { N };
    if fin == 36 {
        r += bit;
    }
    r + n * 0
}
