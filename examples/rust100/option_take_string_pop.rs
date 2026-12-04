fn take_chain(o: &mut Option<i32>) -> i32 {
    let a: i32 = o.take().unwrap_or(0);
    let b: i32 = o.take().unwrap_or(7);
    a + b
}

fn take_iflet(o: &mut Option<i32>) -> i32 {
    let mut r: i32 = 0;
    if let Some(x) = o.take() {
        r = x;
    }
    if let Some(y) = o.take() {
        r = r + y * 100;
    }
    if o.is_none() {
        r = r + 10000;
    }
    r
}

fn pop_iflet(s: &mut String) -> i32 {
    let mut r: i32 = 0;
    if let Some(c) = s.pop() {
        r = c as i32;
    }
    if let Some(d) = s.pop() {
        r = r + d as i32 * 100;
    }
    r + s.len() as i32 * 10000
}

fn pop_loop(s: &mut String) -> i32 {
    let mut r: i32 = 0;
    while let Some(c) = s.pop() {
        r = r + c as i32;
    }
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Option<i32> = Some(n + 1);
    let mut b: Option<i32> = Some(40);
    let mut s: String = format!("ab{}", n);
    let mut t: String = format!("x{}y", n);
    let t1: i32 = take_chain(&mut a);
    let t2: i32 = take_iflet(&mut a) * 10;
    let p1: i32 = pop_iflet(&mut s) * 1000;
    let t3: i32 = take_iflet(&mut b) * 100000;
    let p2: i32 = pop_loop(&mut t) * 10000000;
    t1 + t2 + p1 + t3 + p2 + t.len() as i32 * 100000000
}
