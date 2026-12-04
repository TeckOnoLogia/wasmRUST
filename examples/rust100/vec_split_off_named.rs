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

#[derive(Clone)]
struct M {
    n: i32,
    xs: Vec<i32>,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut v1: Vec<P> = Vec::new();
    v1.push(P { a: 1, b: String::from("x") });
    v1.push(P { a: 2, b: String::from("y") });
    v1.push(P { a: 3, b: String::from("z") });
    let b1: Vec<P> = v1.split_off(1);
    if v1.len() == 1 && b1.len() == 2 {
        r += bit;
    }
    bit = bit * 2;
    let p0: P = v1[0].clone();
    if p0.a == 1 && p0.b == "x" {
        r += bit;
    }
    bit = bit * 2;
    let q0: P = b1[0].clone();
    let q1: P = b1[1].clone();
    if q0.a == 2 && q0.b == "y" && q1.a == 3 && q1.b == "z" {
        r += bit;
    }
    bit = bit * 2;

    let mut v2: Vec<P> = Vec::new();
    v2.push(P { a: 4, b: String::from("p") });
    v2.push(P { a: 5, b: String::from("q") });
    let b2: Vec<P> = v2.split_off(0);
    let w0: P = b2[0].clone();
    if v2.len() == 0 && b2.len() == 2 && w0.a == 4 {
        r += bit;
    }
    bit = bit * 2;

    let mut v3: Vec<P> = Vec::new();
    v3.push(P { a: 6, b: String::from("s") });
    let b3: Vec<P> = v3.split_off(1);
    if v3.len() == 1 && b3.len() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let mut v4: Vec<P> = Vec::new();
    let b4: Vec<P> = v4.split_off(0);
    if v4.len() == 0 && b4.len() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let mut e1: Vec<E> = Vec::new();
    e1.push(E::A);
    e1.push(E::B(7));
    e1.push(E::B(9));
    let eb1: Vec<E> = e1.split_off(1);
    let x1: E = eb1[0].clone();
    let x2: E = eb1[1].clone();
    if e1.len() == 1 && eb1.len() == 2 && matches!(x1, E::B(7)) && matches!(x2, E::B(9)) {
        r += bit;
    }
    bit = bit * 2;

    let mut e2: Vec<E> = Vec::new();
    e2.push(E::A);
    e2.push(E::B(1));
    e2.push(E::B(2));
    let eb2: Vec<E> = e2.split_off(0);
    e2.push(E::B(5));
    if e2.len() == 1 && eb2.len() == 3 {
        r += bit;
    }
    bit = bit * 2;

    let mut ml: Vec<M> = Vec::new();
    let mut xs1: Vec<i32> = Vec::new();
    xs1.push(10);
    xs1.push(11);
    ml.push(M { n: 1, xs: xs1 });
    let mut xs2: Vec<i32> = Vec::new();
    xs2.push(20);
    ml.push(M { n: 2, xs: xs2 });
    let mb: Vec<M> = ml.split_off(1);
    let m0: M = ml[0].clone();
    let m1: M = mb[0].clone();
    if m0.n == 1 && m0.xs.len() == 2 && m0.xs[0] == 10 && m0.xs[1] == 11 {
        r += bit;
    }
    bit = bit * 2;
    if m1.n == 2 && m1.xs.len() == 1 && m1.xs[0] == 20 {
        r += bit;
    }
    bit = bit * 2;

    let mut v5: Vec<P> = Vec::new();
    v5.push(P { a: 8, b: String::from("m") });
    v5.push(P { a: 9, b: String::from("n") });
    v5.split_off(0);
    if v5.len() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let mut v6: Vec<P> = Vec::new();
    v6.push(P { a: 1, b: String::from("a") });
    v6.push(P { a: 2, b: String::from("b") });
    v6.push(P { a: 3, b: String::from("c") });
    let b6: Vec<P> = v6.split_off(1);
    v6.push(P { a: 10, b: String::from("d") });
    let v6b: P = v6[1].clone();
    if v6.len() == 2 && v6b.a == 10 && v6b.b == "d" {
        r += bit;
    }
    bit = bit * 2;

    let mut b6m: Vec<P> = b6;
    b6m.push(P { a: 11, b: String::from("e") });
    let b6c: P = b6m[2].clone();
    if b6m.len() == 3 && b6c.a == 11 && b6c.b == "e" {
        r += bit;
    }
    bit = bit * 2;

    let mut v7: Vec<P> = Vec::new();
    v7.push(P { a: 1, b: String::from("a") });
    v7.push(P { a: 2, b: String::from("b") });
    v7.push(P { a: 3, b: String::from("c") });
    v7.push(P { a: 4, b: String::from("d") });
    let b7: Vec<P> = v7.split_off(2);
    let mut sum: i32 = 0;
    let mut i: i32 = 0;
    while i < b7.len() as i32 {
        let pi: P = b7[i as usize].clone();
        sum += pi.a;
        i += 1;
    }
    if sum == 7 {
        r += bit;
    }

    r + n * 0
}
