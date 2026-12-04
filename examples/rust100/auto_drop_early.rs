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

fn early1(n: i32) -> i32 {
    let a: R = R { v: 1 };
    let mut r: i32 = 0;
    if n > 0 {
        r = 9;
        return r;
    }
    r = 2;
    r
}

fn early2(n: i32) -> i32 {
    let a: R = R { v: 2 };
    let mut i: i32 = 0;
    while i < 3 {
        if i == n {
            return 100 + i;
        }
        i += 1;
    }
    i
}

fn early3(n: i32) -> i32 {
    let mut i: i32 = 0;
    let mut acc: i32 = 0;
    while i < 4 {
        let w: R = R { v: 5 };
        i += 1;
        if i == n {
            break;
        }
        if i == 2 {
            continue;
        }
        acc += w.v;
    }
    acc
}

fn early4(n: i32) -> i32 {
    let a: R = R { v: 4 };
    {
        let b: R = R { v: 8 };
        if n > 0 {
            return 1;
        }
    }
    let r: i32 = 2;
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe {
        N = 0;
    }
    let t1: i32 = early1(1);
    let n1: i32 = unsafe { N };
    if t1 == 9 {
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
    let t2: i32 = early1(0);
    let n2: i32 = unsafe { N };
    if t2 == 2 {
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
    let t3: i32 = early2(1);
    let n3: i32 = unsafe { N };
    if t3 == 101 {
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
    let t4: i32 = early2(5);
    let n4: i32 = unsafe { N };
    if t4 == 3 {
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
    let t5: i32 = early3(3);
    let n5: i32 = unsafe { N };
    if t5 == 5 {
        r += bit;
    }
    bit = bit * 2;
    if n5 == 15 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        N = 0;
    }
    let t6: i32 = early4(1);
    let n6: i32 = unsafe { N };
    if t6 == 1 {
        r += bit;
    }
    bit = bit * 2;
    if n6 == 12 {
        r += bit;
    }
    bit = bit * 2;
    unsafe {
        N = 0;
    }
    let t7: i32 = early4(0);
    let n7: i32 = unsafe { N };
    if t7 == 2 {
        r += bit;
    }
    bit = bit * 2;
    if n7 == 12 {
        r += bit;
    }
    r + n * 0
}
