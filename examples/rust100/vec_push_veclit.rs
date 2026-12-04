#[derive(Clone, PartialEq)]
struct Bag { rows: Vec<Vec<i32>>, tag: i32 }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut v: Vec<Vec<i32>> = Vec::new();
    v.push(vec![n + 1, 2]);
    v.push(vec![3]);
    v.push(vec![]);
    let mut w: Vec<Vec<i32>> = Vec::new();
    w.push(vec![n + 1, 2]);
    w.push(vec![3]);
    w.push(vec![]);
    let mut x: Vec<Vec<i32>> = Vec::new();
    x.push(vec![n + 1, 9]);
    x.push(vec![3]);
    x.push(vec![]);
    if v == w { r += 1; }
    if v == x { r += 1000; } else { r += 2; }

    let mut s: Vec<Vec<String>> = Vec::new();
    s.push(vec![String::from("aa"), String::from("bb")]);
    s.push(vec![String::from("cc")]);
    let mut t: Vec<Vec<String>> = Vec::new();
    t.push(vec![String::from("aa"), String::from("bb")]);
    t.push(vec![String::from("cc")]);
    if s == t { r += 4; }

    let mut b1: Bag = Bag { rows: Vec::new(), tag: 1 };
    b1.rows.push(vec![7, 8]);
    b1.rows.push(vec![9]);
    let mut b2: Bag = Bag { rows: Vec::new(), tag: 1 };
    b2.rows.push(vec![7, 8]);
    b2.rows.push(vec![9]);
    if b1 == b2 { r += 8; }
    r + n * 0
}
