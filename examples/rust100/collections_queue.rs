use std::collections::{VecDeque, LinkedList, BinaryHeap};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut d: VecDeque<i32> = VecDeque::new();
    d.push_back(n);
    d.push_back(n + 1);
    d.push_front(7);
    d.push_front(3);
    let mut r: i32 = d.len() as i32 * 10000;
    r = r + d[0] * 1000 + d[1] * 100 + d[2] * 10 + d[3];
    let f: i32 = d.iter().fold(0, |acc, x| acc * 10 + x);

    let mut l: LinkedList<i32> = LinkedList::new();
    l.push_back(1);
    l.push_back(2);
    l.push_front(9);
    let lf: i32 = l.iter().fold(0, |acc, x| acc * 10 + x);

    let mut h: BinaryHeap<i32> = BinaryHeap::new();
    h.push(n);
    h.push(n + 5);
    let mut hb: i32 = h.len() as i32 * 10;
    if h.is_empty() {
        hb = hb + 1;
    }
    r + f + l.len() as i32 * 1000 + lf + hb
}
