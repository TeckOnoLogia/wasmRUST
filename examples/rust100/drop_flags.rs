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

fn cond_drop(n: i32) -> i32 {
    let a: R = R { v: 1 };
    let mut r: i32 = 0;
    if n > 0 {
        drop(a);
        r = 3;
    } else {
        r = 4;
    }
    r
}

fn cond_move(n: i32) -> i32 {
    let a: R = R { v: 2 };
    let mut r: i32 = 0;
    if n > 0 {
        let b: R = a;
        r = b.v;
    } else {
        r = 5;
    }
    r
}

fn cond_reinit(n: i32) -> i32 {
    let mut a: R = R { v: 8 };
    if n > 0 {
        drop(a);
    }
    a = R { v: 16 };
    let r: i32 = a.v;
    r
}

fn always_move() -> i32 {
    let a: R = R { v: 32 };
    let b: R = a;
    let r: i32 = b.v;
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe {
        N = 0;
    }
    let t1: i32 = cond_drop(1);
    let n1: i32 = unsafe { N };
    if t1 == 3 {
        r += bit;
    }
    bit = bit * 2;
    if n1 == 1 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        N = 0;
    }
    let t2: i32 = cond_drop(0);
    let n2: i32 = unsafe { N };
    if t2 == 4 {
        r += bit;
    }
    bit = bit * 2;
    if n2 == 1 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        N = 0;
    }
    let t3: i32 = cond_move(1);
    let n3: i32 = unsafe { N };
    if t3 == 2 {
        r += bit;
    }
    bit = bit * 2;
    if n3 == 2 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        N = 0;
    }
    let t4: i32 = cond_move(0);
    let n4: i32 = unsafe { N };
    if t4 == 5 {
        r += bit;
    }
    bit = bit * 2;
    if n4 == 2 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        N = 0;
    }
    let t5: i32 = cond_reinit(1);
    let n5: i32 = unsafe { N };
    if t5 == 16 {
        r += bit;
    }
    bit = bit * 2;
    if n5 == 24 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        N = 0;
    }
    let t6: i32 = cond_reinit(0);
    let n6: i32 = unsafe { N };
    if t6 == 16 {
        r += bit;
    }
    bit = bit * 2;
    if n6 == 24 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        N = 0;
    }
    let t7: i32 = always_move();
    let n7: i32 = unsafe { N };
    if t7 == 32 {
        r += bit;
    }
    bit = bit * 2;
    if n7 == 32 {
        r += bit;
    }
    r + n * 0
}
