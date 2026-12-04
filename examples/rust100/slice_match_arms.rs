struct Bag {
    v: Vec<i32>,
    names: Vec<String>,
}

fn classify(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v.push(n + 2);
    let r: i32 = match v.as_slice() {
        [a, b] => {
            a + b * 10
        }
        [x] => {
            x * 100
        }
        [f, .., g] => {
            f * 1000 + g * 10000
        }
        _ => {
            7
        }
    };
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    r = r + classify(n);
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v.push(n + 2);
    match v.as_slice() {
        [a, b, c] => {
            r = r + a + b * 10 + c * 100;
        }
        [x] => {
            r = r + x * 1000;
        }
        _ => {
            r = r + 5;
        }
    }
    let mut u: Vec<i32> = Vec::new();
    u.push(n);
    let y: i32 = match u.as_slice() {
        [q] => {
            q * 3
        }
        _ => {
            1
        }
    };
    r = r + y;
    let mut s: Vec<String> = Vec::new();
    s.push(format!("ab{}", n));
    match s.as_slice() {
        [t] => {
            r = r + t.len() as i32 * 100000;
        }
        _ => {}
    }
    let mut b: Bag = Bag { v: Vec::new(), names: Vec::new() };
    b.v.push(n);
    b.v.push(n + 1);
    b.names.push(format!("q{}", n));
    b.names.push(format!("z"));
    match b.v.as_slice() {
        [p, ..] => {
            r = r + p * 1000000;
        }
        _ => {}
    }
    match b.names.as_slice() {
        [.., last] => {
            r = r + last.len() as i32 * 10000000;
        }
        _ => {}
    }
    let mut e: Vec<i32> = Vec::new();
    match e.as_slice() {
        [] => {
            r = r + 13;
        }
        _ => {
            r = r + 17;
        }
    }
    r
}
