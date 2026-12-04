use std::collections::BinaryHeap;
use std::collections::VecDeque;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut q: VecDeque<i32> = VecDeque::new();
    q.push_back(1);
    q.push_back(2);
    q.push_front(0);
    let mut s: i32 = 0;
    for x in q.iter() {
        s = s + x;
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if s == 3 { r = r + bit; } bit = bit * 2;
    if let Some(a) = q.pop_front() {
        if a == 0 { r = r + bit; }
    }
    bit = bit * 2;
    let mut h: BinaryHeap<i32> = BinaryHeap::new();
    h.push(3);
    h.push(7);
    h.push(5);
    let mut best: i32 = 0;
    if let Some(m) = h.pop() {
        best = m;
    }
    if best == 7 { r = r + bit; } bit = bit * 2;
    if h.len() == 2 { r = r + bit; } bit = bit * 2;
    let mut h2: BinaryHeap<i32> = BinaryHeap::new();
    let mut k: i32 = 0;
    while k < 4 {
        h2.push(k);
        k = k + 1;
    }
    let mut sum: i32 = 0;
    while let Some(m) = h2.pop() {
        sum = sum + m * 10 + sum / 1000;
    }
    if sum == 60 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
