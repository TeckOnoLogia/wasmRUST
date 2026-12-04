#[derive(Clone, PartialEq)]
struct Bag { rows: Vec<Vec<i32>>, names: Vec<Vec<String>> }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let j: i32 = 1 + n * 0;

    let mut v: Vec<Vec<i32>> = Vec::new();
    v.push(vec![1, 2, 3]);
    v.push(vec![4, 5]);
    v[0][1] = 9;
    if v[0][1] == 9 { r += 1; }
    v[1][0] = v[0][1] + 1;
    if v[1][0] == 10 { r += 2; }
    v[0][0] += 5;
    if v[0][0] == 6 { r += 4; }
    v[0][j as usize] = 90;
    if v[0][1] == 90 { r += 8; }
    v[1][j as usize] += 5;
    if v[1][1] == 10 { r += 16; }

    let mut sum: i32 = 0;
    let mut k: i32 = 0;
    while k < v[0].len() as i32 {
        sum += v[0][k as usize];
        k += 1;
    }
    r += sum * 100;

    let mut f: Vec<Vec<f64>> = Vec::new();
    f.push(vec![1.5, 2.5]);
    f[0][1] = 9.5;
    if f[0][1] > 9.0 { r += 10000; }

    let mut b: Vec<Vec<bool>> = Vec::new();
    b.push(vec![true, false]);
    b[0][1] = true;
    if b[0][1] { r += 20000; }

    let mut g: Vec<Vec<i64>> = Vec::new();
    g.push(vec![10, 20]);
    g[0][0] = 100;
    g[0][1] += g[0][0];
    r += (g[0][1] / 10) as i32 * 100000;

    let mut s: Vec<Vec<String>> = Vec::new();
    s.push(vec![String::from("aa"), String::from("bb")]);
    s.push(vec![String::from("cc")]);
    s[0][1] = String::from("xy");
    s[1][0] = s[0][1].clone();
    if s[0][1] == "xy" { r += 1000000; }
    if s[1][0] == "xy" { r += 2000000; }
    let w: String = s[0][0].clone();
    r += w.len() as i32 * 10000000;

    let mut bag: Bag = Bag { rows: Vec::new(), names: Vec::new() };
    bag.rows.push(vec![5, 6, 7]);
    bag.rows[0][2] = 70;
    if bag.rows[0][2] == 70 { r += 100000000; }
    bag.names.push(vec![String::from("p"), String::from("q")]);
    bag.names[0][0] = String::from("zz");
    if bag.names[0][0] == "zz" { r += 200000000; }

    r + n * 0
}
