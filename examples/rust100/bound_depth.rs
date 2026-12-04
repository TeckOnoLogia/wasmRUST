#[derive(Clone)]
struct Named {
    x: i32,
    s: String,
}

#[derive(Clone, Copy, PartialEq)]
struct Pt {
    x: i32,
    y: f64,
}

#[derive(Clone)]
struct Bag {
    x: i32,
    v: Vec<i32>,
}

#[derive(PartialEq)]
struct KV {
    x: i32,
    s: String,
}

#[derive(Clone)]
enum Ev {
    A,
    B(i32),
    C(String),
}

fn dupn<T: Clone>(v: T) -> T {
    v.clone()
}

fn dupt<T: Clone>(v: T) -> T {
    v.clone()
}

fn dupb<T: Clone>(v: T) -> T {
    v.clone()
}

fn dupe<T: Clone>(v: T) -> T {
    v.clone()
}

fn cpp<T: Copy>(v: T) -> T {
    v
}

fn sameb<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: Named = Named { x: n, s: format!("ab{}", n) };
    let b: Named = dupn(a);

    let p: Pt = Pt { x: n + 1, y: 2.5 };
    let q: Pt = cpp(p);
    let r: Pt = dupt(q);

    let mut g1: Bag = Bag { x: n, v: Vec::new() };
    g1.v.push(n);
    g1.v.push(3);
    let g2: Bag = dupb(g1);
    let mut g3: Bag = Bag { x: n, v: Vec::new() };
    g3.v.push(n);
    g3.v.push(3);

    let mut hit: i32 = 0;
    let k1: KV = KV { x: n, s: format!("ab{}", n) };
    let k2: KV = KV { x: n, s: format!("ab{}", n) };
    if sameb(k1, k2) {
        hit = hit + 1;
    }

    let e: Ev = Ev::C(format!("cd{}", n));
    let f: Ev = dupe(e);
    let mut ev: i32 = 0;
    match f {
        Ev::A => {}
        Ev::B(v) => {
            ev = ev + v;
        }
        Ev::C(s) => {
            ev = ev + s.len() as i32;
        }
    }

    b.x * 100000
        + b.s.len() as i32 * 10000
        + r.x * 1000
        + r.y as i32 * 100
        + hit * 10
        + ev
}
