#[derive(Clone, PartialEq)]
struct B {
    x: Box<i32>,
    y: i32,
}

#[derive(Clone, PartialEq)]
struct Big {
    l: Box<i64>,
    f: Box<f64>,
    s: Box<String>,
    b: Box<bool>,
    k: i32,
}

#[derive(Clone, PartialEq)]
struct Bag {
    items: Vec<B>,
    tag: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let a: B = B { x: Box::new(n + 1), y: 3 };
    let b: B = B { x: Box::new(n + 1), y: 3 };
    let c: B = B { x: Box::new(n + 2), y: 3 };
    let d: B = B { x: Box::new(n + 1), y: 4 };

    if a == b {
        r += bit;
    }
    bit = bit * 2;
    if a == c {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if a == d {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if a != c {
        r += bit;
    }
    bit = bit * 2;

    let sa: String = String::from("aa");
    let sb: String = String::from("aa");
    let sc: String = String::from("ab");
    let f1: Big = Big {
        l: Box::new(9),
        f: Box::new(1.5),
        s: Box::new(sa),
        b: Box::new(true),
        k: 1,
    };
    let f2: Big = Big {
        l: Box::new(9),
        f: Box::new(1.5),
        s: Box::new(sb),
        b: Box::new(true),
        k: 1,
    };
    let f3: Big = Big {
        l: Box::new(9),
        f: Box::new(1.5),
        s: Box::new(sc),
        b: Box::new(true),
        k: 1,
    };

    if f1 == f2 {
        r += bit;
    }
    bit = bit * 2;
    if f1 == f3 {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut v1: Vec<B> = Vec::new();
    v1.push(B { x: Box::new(7), y: 2 });
    v1.push(B { x: Box::new(8), y: 5 });
    let mut v2: Vec<B> = Vec::new();
    v2.push(B { x: Box::new(7), y: 2 });
    v2.push(B { x: Box::new(8), y: 5 });
    let mut v3: Vec<B> = Vec::new();
    v3.push(B { x: Box::new(7), y: 2 });
    v3.push(B { x: Box::new(9), y: 5 });
    if v1 == v2 {
        r += bit;
    }
    bit = bit * 2;
    if v1 == v3 {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let e1: Vec<B> = Vec::new();
    let e2: Vec<B> = Vec::new();
    if e1 == e2 {
        r += bit;
    }
    bit = bit * 2;

    let g1: Bag = Bag { items: v1.clone(), tag: 1 };
    let g2: Bag = Bag { items: v2.clone(), tag: 1 };
    let g3: Bag = Bag { items: v2.clone(), tag: 2 };
    if g1 == g2 {
        r += bit;
    }
    bit = bit * 2;
    if g1 == g3 {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if g1.items == g2.items {
        r += bit;
    }

    r + n * 0
}
