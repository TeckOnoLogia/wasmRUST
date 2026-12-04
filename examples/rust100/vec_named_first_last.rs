#[derive(Clone)]
struct P {
    a: i32,
    b: String,
}

#[derive(Clone)]
enum E {
    A,
    B(i32),
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut empty: Vec<P> = Vec::new();
    if let Some(p) = empty.first() {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut v: Vec<P> = Vec::new();
    v.push(P { a: 10, b: String::from("x") });
    v.push(P { a: 20, b: String::from("y") });
    if let Some(p) = v.first() {
        if p.a == 10 && p.b == "x" {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(q) = v.last() {
        if q.a == 20 && q.b == "y" {
            r += bit;
        }
    }
    bit = bit * 2;

    if v.len() == 2 && v[0].a == 10 && v[1].a == 20 {
        r += bit;
    }
    bit = bit * 2;

    let mut one: Vec<P> = Vec::new();
    one.push(P { a: 7, b: String::from("z") });
    if let Some(p) = one.first() {
        if p.a == 7 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(q) = one.last() {
        if q.a == 7 && q.b == "z" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut e1: Vec<E> = Vec::new();
    e1.push(E::A);
    e1.push(E::B(9));
    if let Some(x) = e1.first() {
        if matches!(x, E::A) {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(y) = e1.last() {
        if matches!(y, E::B(9)) {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut e2: Vec<E> = Vec::new();
    if let Some(z) = e2.last() {
        r += 2000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut w: Vec<P> = Vec::new();
    w.push(P { a: 1, b: String::from("a") });
    w.push(P { a: 2, b: String::from("b") });
    w.push(P { a: 3, b: String::from("c") });
    if let Some(p) = w.last() {
        if p.b == "c" {
            r += bit;
        }
    }
    bit = bit * 2;

    let wc: String = w[2].b.clone();
    if w.len() == 3 && wc == "c" {
        r += bit;
    }
    bit = bit * 2;

    let mut last_str: String = String::from("");
    if let Some(p) = w.last() {
        last_str = p.b.clone();
    }
    if last_str == "c" {
        r += bit;
    }
    bit = bit * 2;

    if let Some(p) = w.first() {
        if let Some(q) = w.last() {
            if p.a == 1 && q.a == 3 {
                r += bit;
            }
        }
    }

    r + n * 0
}
