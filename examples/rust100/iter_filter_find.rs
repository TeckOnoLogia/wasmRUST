#[derive(Clone, PartialEq)]
struct P {
    a: i32,
    b: String,
}

#[derive(Clone, PartialEq)]
enum E {
    A,
    B(i32),
}

#[derive(Clone, PartialEq)]
struct Bag {
    items: Vec<P>,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = vec![1, 5, 3, 4, 2];
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    if let Some(x) = v.iter().filter(|x| **x > 1).find(|x| **x == 4) {
        if *x == 4 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(_x) = v.iter().filter(|x| **x > 4).find(|x| **x == 3) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if let Some(x) = v.iter().filter(|x| **x > 1).find(|x| **x > 2) {
        if *x == 5 {
            r += bit;
        }
    }
    bit = bit * 2;

    let lim: i32 = 3 + n * 0;
    if let Some(x) = v.iter().filter(|x| **x > lim).find(|x| **x < 4) {
        if *x == 4 {
            r += bit;
        }
    }
    bit = bit * 2;

    let e: Vec<i32> = Vec::new();
    if let Some(_x) = e.iter().filter(|x| **x > 0).find(|x| **x > 0) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let mut s: Vec<String> = Vec::new();
    s.push(String::from("aa"));
    s.push(String::from("bb"));
    s.push(String::from("cc"));
    if let Some(q) = s.iter().filter(|q| **q != "aa").find(|q| q.as_str() == "bb") {
        r += q.len() as i32 * 1000;
    }
    bit = bit * 2;

    let mut w: Vec<P> = Vec::new();
    w.push(P { a: 1, b: String::from("x") });
    w.push(P { a: 9, b: String::from("t") });
    w.push(P { a: 7, b: String::from("t") });
    if let Some(p) = w.iter().filter(|p| p.a > 5).find(|p| p.b == "t") {
        r += p.a * 10000;
    }

    let mut bag: Bag = Bag { items: Vec::new() };
    bag.items.push(P { a: 2, b: String::from("k") });
    bag.items.push(P { a: 4, b: String::from("m") });
    if let Some(p) = bag.items.iter().filter(|p| p.a > 3).find(|p| p.b == "m") {
        r += p.a * 100000;
    }

    let mut ee: Vec<E> = Vec::new();
    ee.push(E::A);
    ee.push(E::B(5));
    ee.push(E::B(9));
    if let Some(z) = ee.iter().filter(|z| matches!(z, E::B(_))).find(|z| matches!(z, E::B(9))) {
        if matches!(z, E::B(9)) {
            r += 1000000;
        }
    }

    r + n * 0
}
