#[derive(Clone, Copy)]
struct P {
    x: i32,
    y: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum E {
    A,
    B,
}

fn make_p(n: i32) -> Vec<P> {
    let mut v: Vec<P> = Vec::new();
    v.push(P { x: n, y: n + 1 });
    v.push(P { x: n + 2, y: n + 3 });
    v
}

fn maybe_p(n: i32) -> Option<Vec<P>> {
    if n > 0 {
        Some(make_p(n))
    } else {
        None
    }
}

fn take_op(o: Option<Vec<P>>) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = o {
        let p: P = v[0];
        r = v.len() as i32 * 10 + p.x;
    }
    r
}

fn make_e(n: i32) -> Vec<E> {
    let mut v: Vec<E> = Vec::new();
    v.push(E::A);
    v.push(E::B);
    let mut i: i32 = 0;
    while i < n % 2 {
        v.push(E::A);
        i += 1;
    }
    v
}

fn maybe_e(n: i32) -> Option<Vec<E>> {
    if n > 0 {
        Some(make_e(n))
    } else {
        None
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = maybe_p(n) {
        let p: P = v[1];
        r = v.len() as i32 * 100 + p.x + p.y;
    } else {
        r = 1;
    }
    let none_p: Option<Vec<P>> = None;
    let mut q: i32 = 0;
    if let Some(w) = none_p {
        q = 999 + w.len() as i32;
    } else {
        q = 7;
    }
    let mut e: i32 = 0;
    let ov: Option<Vec<E>> = maybe_e(n);
    match ov {
        Some(u) => {
            let u0: E = u[0];
            let u1: E = u[1];
            if u0 == E::A {
                e = 10;
            }
            if u1 == E::B {
                e = e + 5;
            }
        }
        None => {
            e = 3;
        }
    }
    let ov2: Option<Vec<E>> = maybe_e(n);
    let mut f: i32 = 0;
    if let Some(w) = ov2 {
        f = w.len() as i32;
    }
    r + q + e + f + take_op(Some(make_p(n)))
}
