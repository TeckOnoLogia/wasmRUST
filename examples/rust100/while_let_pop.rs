use std::collections::VecDeque;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    let mut r: i32 = 0;
    while let Some(x) = v.pop() {
        r = r + x;
    }
    let mut w: VecDeque<i32> = VecDeque::new();
    w.push_back(10);
    w.push_back(20);
    while let Some(x) = w.pop_back() {
        r = r + x * 2;
    }
    let mut u: VecDeque<i32> = VecDeque::new();
    u.push_back(5);
    u.push_back(7);
    while let Some(x) = u.pop_front() {
        r = r + x * 100;
    }
    if v.len() == 0 {
        r = r + 100000;
    }
    r + n * 0
}
