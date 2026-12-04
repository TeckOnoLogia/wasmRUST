#[derive(Clone, PartialEq)]
struct Bag { rows: Vec<Vec<i32>> }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let j: i32 = 1 + n * 0;

    let mut v: Vec<Vec<i32>> = Vec::new();
    v.push(vec![1, 2, 3]);
    v.push(vec![4, 5]);
    v.push(vec![]);
    if v[0][1] == 2 { r += 1; }
    if v[1][0] == 4 { r += 2; }
    if v[0][j as usize] == 2 { r += 4; }
    let x: i32 = v[0][2];
    r += x * 10;
    if v[2].is_empty() { r += 100; }

    let mut sum: i32 = 0;
    let mut k: i32 = 0;
    while k < v[1].len() as i32 {
        sum += v[1][k as usize];
        k += 1;
    }
    r += sum * 1000;

    let mut f: Vec<Vec<f64>> = Vec::new();
    f.push(vec![1.5, 2.5]);
    if f[0][1] > 2.0 { r += 10000; }

    let mut b: Vec<Vec<bool>> = Vec::new();
    b.push(vec![true, false]);
    if b[0][0] { r += 20000; }
    if !b[0][1] { r += 40000; }

    let mut g: Vec<Vec<i64>> = Vec::new();
    g.push(vec![10, 20]);
    let y: i64 = g[0][1];
    r += (y / 2) as i32 * 100000;

    let mut s: Vec<Vec<String>> = Vec::new();
    s.push(vec![String::from("aa"), String::from("bb")]);
    let t: String = s[0][1].clone();
    if t == "bb" { r += 1000000; }
    if s[0][0] == "aa" { r += 2000000; }
    r += t.len() as i32 * 10000000;

    let mut bag: Bag = Bag { rows: Vec::new() };
    bag.rows.push(vec![5, 6, 7]);
    bag.rows.push(vec![8]);
    if bag.rows[0][2] == 7 { r += 100000000; }
    if bag.rows[1][0] == 8 { r += 200000000; }
    let z: i32 = bag.rows[0][1];
    r += z * 10;

    r + n * 0
}
