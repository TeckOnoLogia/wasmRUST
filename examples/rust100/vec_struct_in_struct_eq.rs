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
struct In {
    x: i32,
    s: String,
    e: E,
}

#[derive(Clone, PartialEq)]
struct Out {
    a: In,
    b: i32,
}

#[derive(Clone, PartialEq)]
struct Bag {
    items: Vec<Out>,
    tag: i32,
}

#[derive(Clone, PartialEq)]
struct In2 {
    x: i32,
    vs: Vec<i32>,
}

#[derive(Clone, PartialEq)]
struct Out2 {
    a: In2,
    b: i32,
}

#[derive(Clone, PartialEq)]
struct Bag2 {
    items: Vec<Out2>,
    tag: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut p: Vec<Out> = Vec::new();
    p.push(Out { a: In { x: 1, s: String::from("aa"), e: E::V(Inner::M(5)) }, b: 3 });
    p.push(Out { a: In { x: 2, s: String::from("bb"), e: E::N }, b: 4 });
    p.push(Out { a: In { x: 7, s: String::from("cc"), e: E::V(Inner::U) }, b: 8 });
    let mut q: Vec<Out> = Vec::new();
    q.push(Out { a: In { x: 1, s: String::from("aa"), e: E::V(Inner::M(5)) }, b: 3 });
    q.push(Out { a: In { x: 2, s: String::from("bb"), e: E::N }, b: 4 });
    q.push(Out { a: In { x: 7, s: String::from("cc"), e: E::V(Inner::U) }, b: 8 });
    let mut s1: Vec<Out> = Vec::new();
    s1.push(Out { a: In { x: 1, s: String::from("aa"), e: E::V(Inner::M(5)) }, b: 3 });
    s1.push(Out { a: In { x: 2, s: String::from("bb"), e: E::N }, b: 4 });
    s1.push(Out { a: In { x: 7, s: String::from("XX"), e: E::V(Inner::U) }, b: 8 });
    let mut s2: Vec<Out> = Vec::new();
    s2.push(Out { a: In { x: 1, s: String::from("aa"), e: E::V(Inner::M(5)) }, b: 3 });
    s2.push(Out { a: In { x: 2, s: String::from("bb"), e: E::N }, b: 4 });
    s2.push(Out { a: In { x: 7, s: String::from("cc"), e: E::V(Inner::M(9)) }, b: 8 });
    let mut s3: Vec<Out> = Vec::new();
    s3.push(Out { a: In { x: 1, s: String::from("aa"), e: E::V(Inner::M(5)) }, b: 3 });
    s3.push(Out { a: In { x: 2, s: String::from("bb"), e: E::N }, b: 4 });
    s3.push(Out { a: In { x: 7, s: String::from("cc"), e: E::V(Inner::U) }, b: 99 });
    let mut s4: Vec<Out> = Vec::new();
    s4.push(Out { a: In { x: 1, s: String::from("aa"), e: E::V(Inner::M(5)) }, b: 3 });
    s4.push(Out { a: In { x: 2, s: String::from("bb"), e: E::N }, b: 4 });

    if p == q {
        r += bit;
    }
    bit = bit * 2;
    if p == s1 {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if p == s2 {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if p == s3 {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if p == s4 {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if p != s1 {
        r += bit;
    }
    bit = bit * 2;

    let b1: Bag = Bag { items: p.clone(), tag: 1 };
    let b2: Bag = Bag { items: q.clone(), tag: 1 };
    let b3: Bag = Bag { items: s2.clone(), tag: 1 };
    let b4: Bag = Bag { items: q.clone(), tag: 2 };
    if b1.items == b2.items {
        r += bit;
    }
    bit = bit * 2;
    if b1.items == b3.items {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if b1 == b2 {
        r += bit;
    }
    bit = bit * 2;
    if b1 == b4 {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut v1: Vec<Out2> = Vec::new();
    v1.push(Out2 { a: In2 { x: 1, vs: vec![7, 8] }, b: 3 });
    v1.push(Out2 { a: In2 { x: 2, vs: vec![9] }, b: 4 });
    let mut v2: Vec<Out2> = Vec::new();
    v2.push(Out2 { a: In2 { x: 1, vs: vec![7, 8] }, b: 3 });
    v2.push(Out2 { a: In2 { x: 2, vs: vec![9] }, b: 4 });
    let mut v3: Vec<Out2> = Vec::new();
    v3.push(Out2 { a: In2 { x: 1, vs: vec![7, 9] }, b: 3 });
    v3.push(Out2 { a: In2 { x: 2, vs: vec![9] }, b: 4 });
    let mut v4: Vec<Out2> = Vec::new();
    v4.push(Out2 { a: In2 { x: 1, vs: vec![7, 8] }, b: 3 });
    v4.push(Out2 { a: In2 { x: 2, vs: vec![9, 9] }, b: 4 });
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
    if v1 == v4 {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let g1: Bag2 = Bag2 { items: v1.clone(), tag: 1 };
    let g2: Bag2 = Bag2 { items: v2.clone(), tag: 1 };
    let g3: Bag2 = Bag2 { items: v3.clone(), tag: 1 };
    if g1 == g2 {
        r += bit;
    }
    bit = bit * 2;
    if g1 == g3 {
        r += 100000;
    } else {
        r += bit;
    }

    r + n * 0
}
