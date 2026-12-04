use std::collections::{VecDeque, LinkedList, BinaryHeap};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut d: VecDeque<i32> = VecDeque::new();
    d.push_back(n);
    d.push_back(n + 1);
    d.push_front(7);
    let mut r: i32 = 0;
    if let Some(a) = d.pop_front() {
        r = r * 10 + a;
    }
    if let Some(b) = d.pop_back() {
        r = r * 10 + b;
    }
    if let Some(c) = d.pop_front() {
        r = r * 10 + c;
    }

    let mut l: LinkedList<i32> = LinkedList::new();
    l.push_back(1);
    l.push_front(9);
    if let Some(x) = l.pop_front() {
        r = r * 10 + x;
    }

    let mut h: BinaryHeap<i32> = BinaryHeap::new();
    h.push(n);
    h.push(n + 5);
    h.push(3);
    if let Some(p) = h.peek() {
        r = r + p * 1000;
    }
    if let Some(a) = h.pop() {
        r = r + a * 100;
    }
    if let Some(b) = h.pop() {
        r = r + b * 10;
    }
    r + h.len() as i32
}
