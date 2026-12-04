static mut N: i32 = 0;

#[derive(Clone)]
struct C {
    v: i32,
}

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

enum E {
    S(String),
    N,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe {
        N = 0;
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let a: R = R { v: 4 };
    let b: R = a;
    if b.v == 4 {
        r += bit;
    }
    bit = bit * 2;
    drop(b);
    let n1: i32 = unsafe { N };
    if n1 == 4 {
        r += bit;
    }
    bit = bit * 2;
    let e1: K = K::A;
    let e2: K = e1;
    drop(e2);
    let n2: i32 = unsafe { N };
    if n2 == 5 {
        r += bit;
    }
    bit = bit * 2;
    let mut c: R = R { v: 2 };
    let d: R = c;
    c = R { v: 3 };
    if c.v == 3 {
        r += bit;
    }
    bit = bit * 2;
    drop(d);
    drop(c);
    let n3: i32 = unsafe { N };
    if n3 == 10 {
        r += bit;
    }
    bit = bit * 2;
    let x: C = C { v: 7 };
    let y: C = x.clone();
    let z: C = x;
    if y.v == 7 && z.v == 7 {
        r += bit;
    }
    bit = bit * 2;
    let k1: K = K::B;
    let k2: K = k1;
    drop(k2);
    let n4: i32 = unsafe { N };
    if n4 == 11 {
        r += bit;
    }
    bit = bit * 2;
    let s1: String = String::from("ab");
    let s2: String = s1;
    if s2.len() == 2 {
        r += bit;
    }
    bit = bit * 2;
    let f1: E = E::S(String::from("xy"));
    let f2: E = f1;
    let mut el: i32 = 0;
    match f2 {
        E::S(t) => {
            el = t.len() as i32;
        }
        E::N => {
            el = 0;
        }
    }
    if el == 2 {
        r += bit;
    }
    r + n * 0
}
