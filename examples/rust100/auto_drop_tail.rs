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

fn tail1() -> i32 {
    let a: R = R { v: 3 };
    let r: i32 = 7;
    r
}

fn tail2() -> i32 {
    let a: R = R { v: 4 };
    let mut i: i32 = 0;
    while i < 2 {
        let w: R = R { v: 1 };
        i += 1;
        continue;
    }
    let r2: i32 = 2;
    r2
}

fn tail3() -> i32 {
    let a: R = R { v: 5 };
    let r3: i32 = 9;
    return r3;
}

fn loopbreak() -> i32 {
    let mut i: i32 = 0;
    while i < 2 {
        let w: R = R { v: 2 };
        i += 1;
        break;
    }
    i
}

fn tail_unit() {
    let a: R = R { v: 6 };
}

fn tail_bin() -> i32 {
    let a: R = R { v: 8 };
    let x: i32 = 2;
    let y: i32 = 3;
    x * 10 + y
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe {
        N = 0;
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let t1: i32 = tail1();
    let n1: i32 = unsafe { N };
    if t1 == 7 {
        r += bit;
    }
    bit = bit * 2;
    if n1 == 3 {
        r += bit;
    }
    bit = bit * 2;
    let t2: i32 = tail2();
    let n2: i32 = unsafe { N };
    if t2 == 2 {
        r += bit;
    }
    bit = bit * 2;
    if n2 == 9 {
        r += bit;
    }
    bit = bit * 2;
    let t3: i32 = tail3();
    let n3: i32 = unsafe { N };
    if t3 == 9 {
        r += bit;
    }
    bit = bit * 2;
    if n3 == 14 {
        r += bit;
    }
    bit = bit * 2;
    let lb: i32 = loopbreak();
    let n4: i32 = unsafe { N };
    if lb == 1 {
        r += bit;
    }
    bit = bit * 2;
    if n4 == 16 {
        r += bit;
    }
    bit = bit * 2;
    tail_unit();
    let n5: i32 = unsafe { N };
    if n5 == 22 {
        r += bit;
    }
    bit = bit * 2;
    let tb: i32 = tail_bin();
    let n6: i32 = unsafe { N };
    if tb == 23 {
        r += bit;
    }
    bit = bit * 2;
    if n6 == 30 {
        r += bit;
    }
    r + n * 0
}
