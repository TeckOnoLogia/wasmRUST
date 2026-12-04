fn param_cfg(
    n: i32,
    #[cfg(any())] hidden: i32,
    #[cfg(all())] shown: i32,
    #[cfg_attr(all(), cfg(any()))] hidden2: i32,
    #[cfg_attr(any(), cfg(any()))] shown2: i32,
) -> i32 {
    n + shown * 10 + shown2 * 100
}

enum E {
    A(
        i32,
        #[cfg(any())] i32,
        #[cfg(all())] i32,
        #[cfg_attr(all(), cfg(any()))] i32,
        #[cfg_attr(any(), cfg(any()))] i32,
    ),
    B {
        x: i32,
        #[cfg(any())] y: i32,
        #[cfg(all())] z: i32,
        #[cfg_attr(all(), cfg(any()))] w: i32,
        #[cfg_attr(any(), cfg(any()))] v: i32,
    },
    C,
}

struct S {
    a: i32,
    #[cfg(any())] b: i32,
    #[cfg(all())] c: i32,
    #[cfg_attr(all(), cfg(any()))] d: i32,
    #[cfg_attr(any(), cfg(any()))] e: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;

    if param_cfg(n, 2, 3) == n + 320 {
        r += 1;
    }

    let a: E = E::A(1, 2, 3);
    match a {
        E::A(p, q, s) => {
            if p + q * 10 + s * 100 == 321 {
                r += 2;
            }
        }
        E::B { .. } => {}
        E::C => {}
    }

    let b: E = E::B { x: 4, z: 5, v: 6 };
    match b {
        E::A(..) => {}
        E::B { x, z, v } => {
            if x + z * 10 + v * 100 == 654 {
                r += 4;
            }
        }
        E::C => {}
    }

    let s: S = S { a: 7, c: 8, e: 9 };
    if s.a + s.c * 10 + s.e * 100 == 987 {
        r += 16;
    }

    let c: E = E::C;
    match c {
        E::A(..) => {}
        E::B { .. } => {}
        E::C => {
            r += 32;
        }
    }

    r + n * 0
}
