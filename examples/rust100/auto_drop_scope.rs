static mut N: i32 = 0;
static mut SEQ: i32 = 0;

struct R {
    v: i32,
}

impl Drop for R {
    fn drop(&mut self) {
        unsafe {
            N = N + self.v;
            SEQ = SEQ * 10 + self.v;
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

fn work1() {
    let x: R = R { v: 5 };
}

fn work2() {
    let a: R = R { v: 2 };
    let b: R = R { v: 3 };
}

fn kwork() {
    let k: K = K::A;
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe {
        N = 0;
        SEQ = 0;
    }
    work1();
    let n1: i32 = unsafe { N };
    unsafe {
        SEQ = 0;
    }
    work2();
    let n2: i32 = unsafe { N };
    let s2: i32 = unsafe { SEQ };
    if true {
        let z: R = R { v: 9 };
    }
    let n3: i32 = unsafe { N };
    let mut i: i32 = 0;
    while i < 2 {
        let w: R = R { v: 1 };
        i += 1;
    }
    let n4: i32 = unsafe { N };
    let q: R = R { v: 11 };
    drop(q);
    let n5: i32 = unsafe { N };
    if n >= 0 {
        let p: R = R { v: 4 };
    } else {
        let p2: R = R { v: 6 };
    }
    let n6: i32 = unsafe { N };
    kwork();
    let n7: i32 = unsafe { N };
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if n1 == 5 {
        r += bit;
    }
    bit = bit * 2;
    if n2 == 10 {
        r += bit;
    }
    bit = bit * 2;
    if s2 == 32 {
        r += bit;
    }
    bit = bit * 2;
    if n3 == 19 {
        r += bit;
    }
    bit = bit * 2;
    if n4 == 21 {
        r += bit;
    }
    bit = bit * 2;
    if n5 == 32 {
        r += bit;
    }
    bit = bit * 2;
    if n6 == 36 {
        r += bit;
    }
    bit = bit * 2;
    if n7 == 37 {
        r += bit;
    }
    r + n * 0
}
