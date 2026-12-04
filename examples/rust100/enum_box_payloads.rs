#[derive(PartialEq)]
struct P {
    x: i32,
    s: String,
}

#[derive(PartialEq)]
enum K {
    X,
    Y(i32),
}

#[derive(PartialEq)]
enum E {
    A,
    B(Box<i32>),
    S(Box<String>),
    P(Box<P>),
    K(Box<K>),
}

#[derive(PartialEq)]
struct Bag {
    v: Vec<E>,
    o: Option<E>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

fn eq(a: E, b: E) -> bool {
    a == b
}

fn mkp(x: i32) -> P {
    P { x: x, s: format!("a{}", x) }
}

fn mks(n: i32) -> String {
    format!("ab{}", n)
}

fn peek(e: E) -> i32 {
    let mut r: i32 = 0;
    match e {
        E::A => {
            r = -1;
        }
        E::B(b) => {
            r = *b + 1;
        }
        E::S(s) => {
            r = s.len() as i32;
        }
        E::P(p) => {
            r = p.x + p.s.len() as i32 * 10;
        }
        E::K(k) => {
            let kk: K = *k;
            match kk {
                K::X => {
                    r = 500;
                }
                K::Y(v) => {
                    r = v + 600;
                }
            }
        }
    }
    r
}

fn mkbag(n: i32, tag: i32) -> Bag {
    let mut b: Bag = Bag { v: Vec::new(), o: None };
    if tag == 0 {
        let p: P = mkp(n);
        let e1: E = E::P(Box::new(p));
        b.v.push(e1);
    } else if tag == 1 {
        let e2: E = E::B(Box::new(n));
        b.v.push(e2);
    } else {
        b.v.push(E::A);
    }
    b.v.push(E::A);
    if tag == 0 {
        let p2: P = mkp(n);
        let e3: E = E::P(Box::new(p2));
        b.o = Some(e3);
    } else {
        b.o = None;
    }
    b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    r = r + peek(E::B(Box::new(n)));
    let s: String = mks(n);
    r = r + peek(E::S(Box::new(s))) * 10;
    let p: P = mkp(n);
    r = r + peek(E::P(Box::new(p))) * 100;
    let k: K = K::Y(n);
    r = r + peek(E::K(Box::new(k))) * 1000;
    let p1: P = mkp(n);
    let p2: P = mkp(n);
    let p3: P = mkp(n + 1);
    let e1: E = E::P(Box::new(p1));
    let e2: E = E::P(Box::new(p2));
    let e3: E = E::P(Box::new(p3));
    if eq(e1, e2) {
        r = r + 1000000;
    }
    let q1: E = E::P(Box::new(mkp(n)));
    let q2: E = E::P(Box::new(mkp(n + 1)));
    if eq(q1, q2) {
        r = r + 10000000;
    }
    if E::B(Box::new(n)) == E::B(Box::new(n)) {
        r = r + 100000000;
    }
    let g1: Bag = mkbag(n, 0);
    let g2: Bag = mkbag(n, 0);
    if same(g1, g2) {
        r = r + 1000000000;
    }
    let g3: Bag = mkbag(n, 0);
    let g4: Bag = mkbag(n, 1);
    if same(g3, g4) {
        r = r + 1;
    }
    let g5: Bag = mkbag(n, 2);
    let g6: Bag = mkbag(n, 2);
    if same(g5, g6) {
        r = r + 10;
    }
    r
}
