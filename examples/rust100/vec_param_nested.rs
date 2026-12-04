fn make(rows: i32, cols: i32, seed: i32) -> Vec<Vec<i32>> {
    let mut m: Vec<Vec<i32>> = Vec::new();
    let mut i: i32 = 0;
    while i < rows {
        let mut row: Vec<i32> = Vec::new();
        let mut j: i32 = 0;
        while j < cols {
            row.push((i * cols + j + seed) % 7 - 3);
            j += 1;
        }
        m.push(row);
        i += 1;
    }
    m
}

fn total(a: &Vec<Vec<i32>>) -> i32 {
    let mut s: i32 = 0;
    for row in a.iter() {
        for v in row.iter() {
            s += *v;
        }
    }
    s
}

fn push_row(m: &mut Vec<Vec<i32>>, v: i32) {
    let mut row: Vec<i32> = Vec::new();
    row.push(v);
    row.push(v + 1);
    m.push(row);
}

fn mul(a: &Vec<Vec<i32>>, b: &Vec<Vec<i32>>, n: i32) -> Vec<Vec<i32>> {
    let mut c: Vec<Vec<i32>> = Vec::new();
    let mut i: i32 = 0;
    while i < n {
        let mut row: Vec<i32> = Vec::new();
        let mut j: i32 = 0;
        while j < n {
            let mut s: i32 = 0;
            let mut t: i32 = 0;
            while t < n {
                s += a[i as usize][t as usize] * b[t as usize][j as usize];
                t += 1;
            }
            row.push(s);
            j += 1;
        }
        c.push(row);
        i += 1;
    }
    c
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let size: i32 = if n < 0 { 2 } else if n < 10 { 3 } else { 4 };
    let a: Vec<Vec<i32>> = make(size, size, 1);
    let b: Vec<Vec<i32>> = make(size, size, 5);
    let c: Vec<Vec<i32>> = mul(&a, &b, size);
    let mut r: i32 = total(&c) % 100000;
    let mut m: Vec<Vec<i32>> = Vec::new();
    push_row(&mut m, n);
    push_row(&mut m, 10);
    r += total(&m) * 1000;
    r += m.len() as i32;
    r + n * 0
}
