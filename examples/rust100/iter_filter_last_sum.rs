#[derive(Clone, PartialEq)]
struct P {
    a: i32,
    b: String,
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

    if let Some(x) = v.iter().filter(|x| **x > 1).last() {
        if *x == 2 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(_x) = v.iter().filter(|x| **x > 9).last() {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if let Some(x) = v.iter().filter(|x| **x < 4).last() {
        if *x == 2 {
            r += bit;
        }
    }
    bit = bit * 2;

    let lim: i32 = 1 + n * 0;
    if let Some(x) = v.iter().filter(|x| **x > lim).last() {
        if *x == 2 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut s: Vec<String> = Vec::new();
    s.push(String::from("aa"));
    s.push(String::from("bbb"));
    s.push(String::from("c"));
    if let Some(q) = s.iter().filter(|q| q.len() > 1).last() {
        r += q.len() as i32 * 1000;
    }
    bit = bit * 2;

    let mut w: Vec<P> = Vec::new();
    w.push(P { a: 1, b: String::from("x") });
    w.push(P { a: 9, b: String::from("t") });
    w.push(P { a: 7, b: String::from("t") });
    if let Some(p) = w.iter().filter(|p| p.b == "t").last() {
        r += p.a * 10000;
    }

    let mut bag: Bag = Bag { items: Vec::new() };
    bag.items.push(P { a: 2, b: String::from("k") });
    bag.items.push(P { a: 4, b: String::from("m") });
    if let Some(p) = bag.items.iter().filter(|p| p.a > 3).last() {
        r += p.a * 100000;
    }

    let s1: i32 = v.iter().filter(|x| **x > 1).sum();
    r += s1 * 10;
    let s2: i32 = v.iter().filter(|x| **x > 9).sum();
    r += s2;
    let mut g: Vec<i64> = Vec::new();
    g.push(10);
    g.push(50);
    g.push(30);
    let s4: i64 = g.iter().filter(|x| **x > 15).sum();
    r += (s4 / 10) as i32 * 1000000;

    let mut f: Vec<f64> = Vec::new();
    f.push(1.5);
    f.push(9.5);
    f.push(4.5);
    let sf: f64 = f.iter().filter(|x| **x > 2.0).sum();
    if sf > 13.9 {
        r += 10000000;
    }

    let mut u: Vec<i32> = Vec::new();
    u.push(7);
    u.push(8);
    let sc: i32 = v.iter().chain(u.iter()).filter(|x| **x > 4).sum();
    r += sc * 100000000;

    let sp: i32 = v.iter().sum();
    r += sp;

    r + n * 0
}
