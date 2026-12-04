#[derive(Clone, PartialEq)]
struct Bag {
    rows: Vec<Vec<i32>>,
    tag: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut a: Vec<Vec<i32>> = Vec::new();
    let a1: Vec<i32> = vec![1, 2];
    let a2: Vec<i32> = vec![3];
    a.push(a1);
    a.push(a2);
    let mut b: Vec<Vec<i32>> = Vec::new();
    let b1: Vec<i32> = vec![1, 2];
    let b2: Vec<i32> = vec![3];
    b.push(b1);
    b.push(b2);
    let mut c: Vec<Vec<i32>> = Vec::new();
    let c1: Vec<i32> = vec![1, 2];
    let c2: Vec<i32> = vec![4];
    c.push(c1);
    c.push(c2);
    let mut d: Vec<Vec<i32>> = Vec::new();
    let d1: Vec<i32> = vec![1, 2];
    let d2: Vec<i32> = vec![3, 9];
    d.push(d1);
    d.push(d2);
    let mut e: Vec<Vec<i32>> = Vec::new();
    let e1: Vec<i32> = vec![1, 2];
    e.push(e1);
    let mut f: Vec<Vec<i32>> = Vec::new();
    let f1: Vec<i32> = Vec::new();
    let f2: Vec<i32> = Vec::new();
    f.push(f1);
    f.push(f2);
    let mut g: Vec<Vec<i32>> = Vec::new();
    let g1: Vec<i32> = Vec::new();
    let g2: Vec<i32> = Vec::new();
    g.push(g1);
    g.push(g2);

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
    if a == e {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if f == g {
        r += bit;
    }
    bit = bit * 2;
    if a != c {
        r += bit;
    }
    bit = bit * 2;

    let mut s1: Vec<Vec<String>> = Vec::new();
    let sa: Vec<String> = vec![String::from("aa"), String::from("bb")];
    let sb: Vec<String> = vec![String::from("cc")];
    s1.push(sa);
    s1.push(sb);
    let mut s2: Vec<Vec<String>> = Vec::new();
    let sc: Vec<String> = vec![String::from("aa"), String::from("bb")];
    let sd: Vec<String> = vec![String::from("cc")];
    s2.push(sc);
    s2.push(sd);
    let mut s3: Vec<Vec<String>> = Vec::new();
    let se: Vec<String> = vec![String::from("aa"), String::from("xx")];
    let sf: Vec<String> = vec![String::from("cc")];
    s3.push(se);
    s3.push(sf);
    if s1 == s2 {
        r += bit;
    }
    bit = bit * 2;
    if s1 == s3 {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let b1: Bag = Bag { rows: a.clone(), tag: 1 };
    let b2: Bag = Bag { rows: b.clone(), tag: 1 };
    let b3: Bag = Bag { rows: c.clone(), tag: 1 };
    let b4: Bag = Bag { rows: b.clone(), tag: 2 };
    if b1.rows == b2.rows {
        r += bit;
    }
    bit = bit * 2;
    if b1.rows == b3.rows {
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

    let mut o1: Vec<Option<String>> = Vec::new();
    o1.push(Some(String::from("x")));
    o1.push(None);
    let mut o2: Vec<Option<String>> = Vec::new();
    o2.push(Some(String::from("x")));
    o2.push(None);
    let mut o3: Vec<Option<String>> = Vec::new();
    o3.push(Some(String::from("y")));
    o3.push(None);
    if o1 == o2 {
        r += bit;
    }
    bit = bit * 2;
    if o1 == o3 {
        r += 100000;
    } else {
        r += bit;
    }

    r + n * 0
}
