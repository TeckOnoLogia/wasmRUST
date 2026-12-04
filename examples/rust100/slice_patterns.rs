struct Bag {
    v: Vec<i32>,
    names: Vec<String>,
}

impl Bag {
    fn calc(&self) -> i32 {
        let mut r: i32 = 0;
        if let [a, b, ..] = self.v.as_slice() {
            r = r + a + b * 10;
        }
        if let [.., z] = self.names.as_slice() {
            r = r + z.len() as i32 * 100;
        }
        r
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    if let [a, b] = v.as_slice() {
        r = r + a + b * 10;
    } else {
        r = r + 7;
    }
    let mut u: Vec<i32> = Vec::new();
    u.push(n);
    if let [x] = u.as_slice() {
        r = r + x * 100;
    }
    let mut e: Vec<i32> = Vec::new();
    if let [] = e.as_slice() {
        r = r + 1000;
    }
    let mut w: Vec<i32> = Vec::new();
    w.push(n);
    w.push(n + 1);
    w.push(n + 2);
    if let [p, ..] = w.as_slice() {
        r = r + p * 10000;
    }
    if let [.., z] = w.as_slice() {
        r = r + z * 100000;
    }
    if let [f, .., g] = w.as_slice() {
        r = r + f * 1000000 + g * 10000000;
    }
    if let [_, _] = w.as_slice() {
        r = r + 3;
    } else {
        r = r + 5;
    }
    let mut s: Vec<String> = Vec::new();
    s.push(format!("ab{}", n));
    if let [q] = s.as_slice() {
        r = r + q.len() as i32 * 100000000;
    }
    let y: i32 = if let [m, _] = v.as_slice() {
        m * 3
    } else {
        1
    };
    r = r + y;
    let mut b: Bag = Bag { v: Vec::new(), names: Vec::new() };
    b.v.push(n);
    b.v.push(n + 1);
    b.v.push(n + 2);
    b.names.push(format!("ab{}", n));
    r = r + b.calc();
    if let [first, ..] = b.v.as_slice() {
        r = r + first * 1000;
    }
    if let [.., last] = b.v.as_slice() {
        r = r + last * 10000;
    }
    if let [q1, q2] = b.names.as_slice() {
        r = r + q1.len() as i32 + q2.len() as i32;
    } else {
        r = r + 11;
    }
    r
}
