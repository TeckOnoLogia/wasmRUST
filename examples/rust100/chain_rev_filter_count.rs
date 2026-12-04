#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    a.push(3);
    let mut b: Vec<i32> = Vec::new();
    b.push(10);
    b.push(20);
    b.push(30);
    let c1: i32 = a.iter().chain(b.iter()).rev().filter(|x| **x > 5).count() as i32;
    let c2: i32 = a.iter().chain(b.iter()).rev().filter(|x| **x > n).count() as i32;
    let c3: i32 = a.iter().rev().filter(|x| **x > 0).count() as i32;
    let c4: i32 = a
        .clone()
        .into_iter()
        .chain(b.clone().into_iter())
        .rev()
        .filter(|x| *x % 2 == 0)
        .count() as i32;
    let mut s1: Vec<String> = Vec::new();
    s1.push(format!("aa{}", n));
    let mut s2: Vec<String> = Vec::new();
    s2.push(format!("bb"));
    let c5: i32 = s1
        .clone()
        .into_iter()
        .chain(s2.clone().into_iter())
        .rev()
        .filter(|q| q.len() > 2)
        .count() as i32;
    c1 * 10000 + c2 * 1000 + c3 * 100 + c4 * 10 + c5
}
