struct Bag {
    v: Vec<i32>,
}

impl Bag {
    fn calc(&self) -> i32 {
        let mut r: i32 = 0;
        if let [h, t @ ..] = self.v.as_slice() {
            r = r + h + t.len() as i32 * 10;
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
    v.push(n + 2);
    v.push(n + 3);
    if let [a, rest @ ..] = v.as_slice() {
        r = r + a;
        r = r + rest.len() as i32 * 10;
        r = r + rest[0] * 100;
        r = r + rest[1] * 1000;
        if rest.is_empty() {
            r = r + 7;
        }
    }
    let mut w: Vec<i32> = Vec::new();
    w.push(n + 4);
    w.push(n + 5);
    w.push(n + 6);
    if let [rest2 @ .., z] = w.as_slice() {
        r = r + z * 10000;
        r = r + rest2.len() as i32 * 100000;
    }
    let mut u: Vec<i32> = Vec::new();
    u.push(n);
    u.push(n + 1);
    u.push(n + 2);
    u.push(n + 3);
    if let [f, mid @ .., g] = u.as_slice() {
        r = r + f * 1000000 + g * 10000000;
        r = r + mid.len() as i32 * 100000000;
    }
    let mut q: Vec<i32> = Vec::new();
    q.push(n);
    if let [all @ ..] = q.as_slice() {
        r = r + all.len() as i32 * 1000000;
        r = r + all[0] * 10;
    }
    let mut m: Vec<i32> = Vec::new();
    m.push(n);
    m.push(n + 1);
    m.push(n + 2);
    if let [h, tail @ ..] = m.as_slice() {
        r = r + tail.len() as i32 * 1000000 + h * 10;
    }
    let mut b: Bag = Bag { v: Vec::new() };
    b.v.push(n + 7);
    b.v.push(n + 8);
    b.v.push(n + 9);
    if let [first, tail2 @ ..] = b.v.as_slice() {
        r = r + first + tail2.len() as i32 * 10000 + tail2[0] * 1000000;
    }
    r = r + b.calc();
    let y: i32 = if let [x3, r3 @ ..] = v.as_slice() {
        x3 * 100000000 + r3.len() as i32 * 1000000000
    } else {
        1
    };
    r = r + y;
    r
}
