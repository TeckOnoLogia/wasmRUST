#[derive(Clone, PartialEq)]
struct Bag { names: Vec<Vec<String>> }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut v: Vec<Vec<String>> = Vec::new();
    v.push(vec![String::from("ab"), String::from("cde")]);
    v.push(vec![String::from("")]);
    v.push(vec![String::from("xyz")]);

    if v[0][1].len() == 3 { r += 1; }
    if v[1][0].is_empty() { r += 2; }
    if !v[0][0].is_empty() { r += 4; }
    let k: i32 = v[0][0].len() as i32;
    r += k * 10;
    let j: i32 = 1 + n * 0;
    r += v[0][j as usize].len() as i32 * 100;
    if v[2][0].len() != 2 { r += 1000; }

    let mut s: Vec<Vec<String>> = Vec::new();
    s.push(vec![String::from("a")]);
    s.push(vec![String::from("bbb")]);
    let mut i: i32 = 0;
    let mut sum: i32 = 0;
    while i < s[1][0].len() as i32 {
        sum += 1;
        i += 1;
    }
    r += sum * 10000;
    r += s[0][0].len() as i32 * 100000;

    let mut b: Bag = Bag { names: Vec::new() };
    b.names.push(vec![String::from("xx"), String::from("")]);
    if b.names[0][0].len() == 2 { r += 1000000; }
    if b.names[0][1].is_empty() { r += 2000000; }

    r + n * 0
}
