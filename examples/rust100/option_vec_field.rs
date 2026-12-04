#[derive(Clone, Copy)]
struct P {
    x: i32,
}

#[derive(Clone, Copy, PartialEq)]
enum E {
    A,
    B,
}

struct Bag {
    xs: Option<Vec<P>>,
    tag: i32,
}

struct BagE {
    es: Option<Vec<E>>,
    tag: i32,
}

fn make_p(n: i32) -> Vec<P> {
    let mut v: Vec<P> = Vec::new();
    v.push(P { x: n });
    v.push(P { x: n + 1 });
    v
}

fn make_e(n: i32) -> Vec<E> {
    let mut v: Vec<E> = Vec::new();
    v.push(E::A);
    if n > 0 {
        v.push(E::B);
    }
    v
}

fn take_ov(o: Option<Vec<P>>) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = o {
        let p: P = v[0];
        r = v.len() as i32 * 100 + p.x;
    } else {
        r = -1;
    }
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: Bag = Bag { xs: Some(make_p(n)), tag: 2 };
    let mut r: i32 = 0;
    if let Some(v) = b.xs {
        let p: P = v[1];
        r = v.len() as i32 * 10 + p.x + b.tag;
    }
    let be: BagE = BagE { es: Some(make_e(n)), tag: 4 };
    let mut e: i32 = 0;
    if let Some(u) = be.es {
        let u0: E = u[0];
        if u0 == E::A {
            e = 15;
        }
        e = e + u.len() as i32 + be.tag;
    }
    let t: i32 = take_ov(Some(make_p(n)));
    let mut b3: Bag = Bag { xs: None, tag: 7 };
    let mut u: i32 = 0;
    if b3.xs.is_some() {
        u = 9;
    }
    if b3.xs.is_none() {
        u = u + 3;
    }
    let copy: Option<Vec<P>> = b3.xs;
    let mut cp: i32 = 0;
    if let Some(w) = copy {
        cp = 500 + w.len() as i32;
    }
    b3.xs = Some(make_p(n));
    let asg_vals: Option<Vec<P>> = b3.xs;
    let mut asg: i32 = 0;
    if let Some(w2) = asg_vals {
        asg = 600 + w2.len() as i32;
    }
    let mut b4: Bag = Bag { xs: None, tag: 7 };
    b4.xs = Some(make_p(n));
    let t2: i32 = take_ov(b4.xs);
    r + e + t + t2 + u + cp + asg
}
