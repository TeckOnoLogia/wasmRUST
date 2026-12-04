#[derive(Clone)]
struct P {
    a: i32,
    b: String,
}

struct Bag {
    items: Vec<P>,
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

    let mut v: Vec<P> = Vec::new();
    v.push(P { a: 10, b: String::from("x") });
    v.push(P { a: 20, b: String::from("y") });
    if let Some(p) = v.get(0) {
        if p.a == 10 && p.b == "x" {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(q) = v.get(1) {
        if q.a == 20 && q.b == "y" {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(z) = v.get(5) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let i: i32 = 1;
    if let Some(w) = v.get(i as usize) {
        if w.a == 20 {
            r += bit;
        }
    }
    bit = bit * 2;

    if v.len() == 2 && v[0].a == 10 {
        r += bit;
    }
    bit = bit * 2;

    let mut items: Vec<P> = Vec::new();
    items.push(P { a: 7, b: String::from("s") });
    items.push(P { a: 9, b: String::from("t") });
    let bag: Bag = Bag { items: items };
    if let Some(p) = bag.items.get(1) {
        if p.a == 9 && p.b == "t" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut e: Vec<E> = Vec::new();
    e.push(E::A);
    e.push(E::B(5));
    if let Some(x) = e.get(1) {
        if matches!(x, E::B(5)) {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(y) = e.get(0) {
        if matches!(y, E::A) {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut empty: Vec<E> = Vec::new();
    if let Some(z2) = empty.get(0) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut single: Vec<P> = Vec::new();
    single.push(P { a: 3, b: String::from("u") });
    if let Some(p) = single.get(0) {
        if p.a == 3 && p.b == "u" {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut lastv: Vec<P> = Vec::new();
    lastv.push(P { a: 1, b: String::from("a") });
    lastv.push(P { a: 2, b: String::from("b") });
    let idx: i32 = 2 - 1;
    if let Some(p) = lastv.get(idx as usize) {
        if p.b == "b" {
            r += bit;
        }
    }

    r + n * 0
}
