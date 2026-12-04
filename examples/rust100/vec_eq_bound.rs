#[derive(Clone, PartialEq)]
struct Bag {
    x: i32,
    v: Vec<i32>,
    s: Vec<String>,
    o: Option<i32>,
}

fn same<T: PartialEq>(a: T, b: T) -> bool {
    a == b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Bag = Bag { x: n, v: Vec::new(), s: Vec::new(), o: Some(1) };
    a.v.push(n);
    a.v.push(2);
    a.s.push(format!("ab{}", n));
    let mut b: Bag = Bag { x: n, v: Vec::new(), s: Vec::new(), o: Some(1) };
    b.v.push(n);
    b.v.push(2);
    b.s.push(format!("ab{}", n));
    let mut c: Bag = Bag { x: n, v: Vec::new(), s: Vec::new(), o: Some(9) };
    c.v.push(n);
    c.v.push(2);
    c.s.push(format!("ab{}", n));
    let mut d: Bag = Bag { x: n, v: Vec::new(), s: Vec::new(), o: Some(1) };
    d.v.push(n);
    d.v.push(3);
    d.s.push(format!("ab{}", n));
    let mut r: i32 = 0;
    if same(a.clone(), b) {
        r = r + 1;
    }
    if same(a.clone(), c) {
        r = r + 10;
    }
    if same(a.clone(), d) {
        r = r + 100;
    }
    r
}
