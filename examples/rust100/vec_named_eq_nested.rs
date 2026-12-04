#[derive(Clone, PartialEq)]
enum Inner {
    U,
    M(i32),
    S(String),
}

#[derive(Clone, PartialEq)]
enum E {
    V(Inner),
    N,
}

#[derive(Clone, PartialEq)]
struct Bag {
    xs: Vec<E>,
    tag: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut ia: Vec<Inner> = Vec::new();
    ia.push(Inner::U);
    ia.push(Inner::M(5));
    let mut ib: Vec<Inner> = Vec::new();
    ib.push(Inner::U);
    ib.push(Inner::M(5));
    let mut ic: Vec<Inner> = Vec::new();
    ic.push(Inner::U);
    ic.push(Inner::M(6));
    if ia == ib {
        r += bit;
    }
    bit = bit * 2;
    if ia == ic {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut a: Vec<E> = Vec::new();
    a.push(E::V(Inner::U));
    a.push(E::V(Inner::M(5)));
    a.push(E::V(Inner::S(String::from("x"))));
    let mut b: Vec<E> = Vec::new();
    b.push(E::V(Inner::U));
    b.push(E::V(Inner::M(5)));
    b.push(E::V(Inner::S(String::from("x"))));
    let mut c: Vec<E> = Vec::new();
    c.push(E::V(Inner::U));
    c.push(E::V(Inner::M(6)));
    c.push(E::V(Inner::S(String::from("x"))));
    let mut d: Vec<E> = Vec::new();
    d.push(E::V(Inner::U));
    d.push(E::V(Inner::M(5)));
    d.push(E::V(Inner::S(String::from("y"))));
    let mut e: Vec<E> = Vec::new();
    e.push(E::V(Inner::U));
    e.push(E::V(Inner::M(5)));
    if a == b {
        r += bit;
    }
    bit = bit * 2;
    if a == c {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if a == d {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if a == e {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut empty1: Vec<E> = Vec::new();
    let mut empty2: Vec<E> = Vec::new();
    if empty1 == empty2 {
        r += bit;
    }
    bit = bit * 2;
    empty2.push(E::N);
    if empty1 == empty2 {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let s1: Vec<i32> = vec![1, 2, 3];
    let s2: Vec<i32> = vec![1, 2, 3];
    let s3: Vec<i32> = vec![1, 2];
    if s1 == s2 {
        r += bit;
    }
    bit = bit * 2;
    if s1 == s3 {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let t1: Vec<String> = vec![String::from("aa"), String::from("bb")];
    let t2: Vec<String> = vec![String::from("aa"), String::from("bb")];
    let t3: Vec<String> = vec![String::from("aa"), String::from("cc")];
    if t1 == t2 {
        r += bit;
    }
    bit = bit * 2;
    if t1 == t3 {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if s1 != s3 {
        r += bit;
    }
    bit = bit * 2;

    let mut f1: Vec<f64> = Vec::new();
    f1.push(1.5);
    let mut f2: Vec<f64> = Vec::new();
    f2.push(1.5);
    if f1 == f2 {
        r += bit;
    }
    bit = bit * 2;

    let b1: Bag = Bag { xs: a.clone(), tag: 1 };
    let b2: Bag = Bag { xs: b.clone(), tag: 1 };
    let b3: Bag = Bag { xs: c.clone(), tag: 1 };
    if b1.xs == b2.xs {
        r += bit;
    }
    bit = bit * 2;
    if b1.xs == b3.xs {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if b1 == b2 {
        r += bit;
    }

    r + n * 0
}
