#[derive(Clone)]
struct P {
    a: i32,
    b: String,
}

struct Bag {
    items: Vec<P>,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut v: Vec<P> = Vec::new();
    v.push(P { a: 10, b: String::from("x") });
    v.push(P { a: 20, b: String::from("y") });
    v.push(P { a: 20, b: String::from("z") });

    if let Some(p) = v.iter().find(|p| p.a == 20) {
        if p.b == "y" {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(q) = v.iter().find(|q| q.b == "nope") {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    if let Some(w) = v.iter().find(|w| w.a > 5 && w.b == "z") {
        if w.a == 20 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut items: Vec<P> = Vec::new();
    items.push(P { a: 7, b: String::from("s") });
    items.push(P { a: 9, b: String::from("t") });
    let bag: Bag = Bag { items: items };
    if let Some(p) = bag.items.iter().find(|p| p.b == "t") {
        if p.a == 9 {
            r += bit;
        }
    }
    bit = bit * 2;

    let empty: Vec<P> = Vec::new();
    if let Some(p) = empty.iter().find(|p| p.a == 1) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    if let Some(p) = v.iter().find(|p| p.a == 10) {
        if p.b == "x" {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(p) = v.iter().find(|p| p.b == "z") {
        if p.a == 20 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut e: Vec<E> = Vec::new();
    e.push(E::A);
    e.push(E::B(5));
    if let Some(x) = e.iter().find(|x| matches!(x, E::B(5))) {
        if matches!(x, E::B(5)) {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(y) = e.iter().find(|y| matches!(y, E::A)) {
        if matches!(y, E::A) {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(z) = e.iter().find(|z| matches!(z, E::B(9))) {
        r += 1000;
    } else {
        r += bit;
    }

    r + n * 0
}

#[derive(Clone)]
enum E {
    A,
    B(i32),
}
