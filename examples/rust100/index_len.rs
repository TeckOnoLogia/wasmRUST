#[derive(Clone, PartialEq)]
struct Bag { rows: Vec<Vec<i32>>, names: Vec<String> }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let v: Vec<String> = vec![String::from("ab"), String::from("cde"), String::from("")];
    let i: i32 = 1 + n * 0;
    if v[0].len() == 2 { r += 1; }
    if v[i as usize].len() == 3 { r += 2; }
    if v[2].is_empty() { r += 4; }
    r += (v[1].len() as i32) * 10;

    let mut w: Vec<Vec<i32>> = Vec::new();
    w.push(vec![1, 2, 3]);
    w.push(vec![4]);
    w.push(vec![]);
    if w[0].len() == 3 { r += 100; }
    if w[1].len() == 1 { r += 200; }
    if w[2].is_empty() { r += 400; }
    if !w[1].is_empty() && w[0].len() > 1 { r += 800; }
    r += (w[0].len() as i32) * 1000;

    let mut s: Vec<Vec<String>> = Vec::new();
    s.push(vec![String::from("aa"), String::from("bb")]);
    s.push(vec![]);
    if s[0].len() == 2 { r += 10000; }
    if s[1].is_empty() { r += 20000; }

    let mut b: Bag = Bag { rows: Vec::new(), names: Vec::new() };
    b.rows.push(vec![7, 8]);
    b.rows.push(vec![]);
    b.names.push(String::from("xy"));
    b.names.push(String::from(""));
    if b.rows[0].len() == 2 { r += 100000; }
    if b.rows[1].is_empty() { r += 200000; }
    if b.names[0].len() == 2 { r += 400000; }
    if b.names[1].is_empty() { r += 800000; }

    r + n * 0
}
