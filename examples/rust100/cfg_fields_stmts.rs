#[cfg_attr(not(test), derive(Debug))]
struct Q {
    v: i32,
}

#[cfg_attr(test, derive(Debug))]
struct R {
    v: i32,
}

struct P {
    x: i32,
    #[cfg(test)]
    hidden: Vec<Vec<i32>>,
    #[cfg(not(test))]
    z: i32,
    #[cfg(test)]
    s: String,
}

enum E {
    A,
    #[cfg(test)]
    Bad(Vec<Vec<i32>>),
    #[cfg(not(test))]
    C(i32),
    #[cfg(test)]
    D,
}

#[cfg(test)]
fn unsupported(a: Vec<Vec<Vec<i32>>>) -> i32 {
    a.len() as i32
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: n, z: 1 };
    let mut r: i32 = p.x + p.z;
    #[cfg(test)]
    {
        r = r + nonexistent_fn();
    }
    #[cfg(not(test))]
    {
        r = r + 3;
    }
    let q: Q = Q { v: r };
    let d: String = format!("{:?}", q);
    r = r + d.len() as i32;
    let rr: R = R { v: 2 };
    r = r + rr.v;
    let e: E = E::C(n);
    match e {
        E::A => {
            r = r + 100;
        }
        E::C(v) => {
            r = r + v * 10;
        }
    }
    r
}
