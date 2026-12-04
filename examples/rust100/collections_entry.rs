use std::collections::{VecDeque, LinkedList, HashMap};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut d: VecDeque<i32> = VecDeque::new();
    let mut r: i32 = 0;
    if let Some(x) = d.front() {
        r = r + 9000 + x;
    } else {
        r = r + 1;
    }
    d.push_back(n);
    d.push_front(7);
    if let Some(a) = d.front() {
        r = r + a * 100;
    }
    if let Some(b) = d.back() {
        r = r + b * 10;
    }

    let mut l: LinkedList<i32> = LinkedList::new();
    l.push_back(n + 1);
    if let Some(c) = l.back() {
        r = r + c * 1000;
    }

    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert("a".to_string(), 1);
    let va: i32 = *m.entry("a".to_string()).or_insert(5);
    let vb: i32 = *m.entry("b".to_string()).or_insert(7);
    let vc: i32 = *m.entry("b".to_string()).or_insert(9);
    let vd: i32 = *m.entry("c".to_string()).or_insert_with(|| n + 2);
    r + va * 10000 + vb * 1000 + vc * 100 + vd + m.len() as i32
}
