#[derive(Clone, PartialEq)]
enum Inner {
    U,
    M(i32),
}

#[derive(Clone, PartialEq)]
enum E {
    V(Inner),
    N,
}

#[derive(Clone, PartialEq)]
struct P {
    a: i32,
    b: String,
    e: E,
}

#[derive(Clone, PartialEq)]
struct Bag {
    items: Vec<P>,
    tag: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut p1: Vec<P> = Vec::new();
    p1.push(P { a: 1, b: String::from("x"), e: E::V(Inner::M(5)) });
    p1.push(P { a: 2, b: String::from("y"), e: E::N });
    let mut p2: Vec<P> = Vec::new();
    p2.push(P { a: 1, b: String::from("x"), e: E::V(Inner::M(5)) });
    p2.push(P { a: 2, b: String::from("y"), e: E::N });
    let mut p3: Vec<P> = Vec::new();
    p3.push(P { a: 1, b: String::from("x"), e: E::V(Inner::M(6)) });
    p3.push(P { a: 2, b: String::from("y"), e: E::N });
    let mut p4: Vec<P> = Vec::new();
    p4.push(P { a: 1, b: String::from("z"), e: E::V(Inner::M(5)) });
    p4.push(P { a: 2, b: String::from("y"), e: E::N });
    let mut p5: Vec<P> = Vec::new();
    p5.push(P { a: 9, b: String::from("x"), e: E::V(Inner::M(5)) });
    p5.push(P { a: 2, b: String::from("y"), e: E::N });

    if p1 == p2 {
        r += bit;
    }
    bit = bit * 2;
    if p1 == p3 {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if p1 == p4 {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if p1 == p5 {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let b1: Bag = Bag { items: p1.clone(), tag: 1 };
    let b2: Bag = Bag { items: p2.clone(), tag: 1 };
    let b3: Bag = Bag { items: p3.clone(), tag: 1 };
    let b4: Bag = Bag { items: p2.clone(), tag: 2 };
    if b1.items == b2.items {
        r += bit;
    }
    bit = bit * 2;
    if b1.items == b3.items {
        r += 10000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if b1 == b2 {
        r += bit;
    }
    bit = bit * 2;
    if b1 == b4 {
        r += 10000;
    } else {
        r += bit;
    }

    r + n * 0
}
