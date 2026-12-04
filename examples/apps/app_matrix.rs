// T2-App: Matrixmultiplikation/Transpose/Spur, row-major als Vec<i32>.
fn make(rows: i32, cols: i32, seed: i32) -> Vec<i32> {
    let mut m: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < rows {
        let mut j: i32 = 0;
        while j < cols {
            m.push((i * cols + j + seed) % 17 - 8);
            j += 1;
        }
        i += 1;
    }
    m
}

fn mul(a: &Vec<i32>, b: &Vec<i32>, n: i32, k: i32, m: i32) -> Vec<i32> {
    let mut c: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < n {
        let mut j: i32 = 0;
        while j < m {
            let mut s: i32 = 0;
            let mut t: i32 = 0;
            while t < k {
                s += a[(i * k + t) as usize] * b[(t * m + j) as usize];
                t += 1;
            }
            c.push(s);
            j += 1;
        }
        i += 1;
    }
    c
}

fn transpose(a: &Vec<i32>, rows: i32, cols: i32) -> Vec<i32> {
    let mut t: Vec<i32> = Vec::new();
    let mut j: i32 = 0;
    while j < cols {
        let mut i: i32 = 0;
        while i < rows {
            t.push(a[(i * cols + j) as usize]);
            i += 1;
        }
        j += 1;
    }
    t
}

fn trace(a: &Vec<i32>, n: i32) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    while i < n {
        s += a[(i * n + i) as usize];
        i += 1;
    }
    s
}

fn total(a: &Vec<i32>) -> i32 {
    let mut s: i32 = 0;
    for v in a.iter() {
        s += *v;
    }
    s
}

fn max_entry(a: &Vec<i32>) -> i32 {
    let mut best: i32 = a[0];
    for v in a.iter() {
        if *v > best {
            best = *v;
        }
    }
    best
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let size: i32 = if n < 0 {
        2
    } else if n < 3 {
        2
    } else if n < 10 {
        3
    } else {
        4
    };
    let a: Vec<i32> = make(size, size, 1);
    let b: Vec<i32> = make(size, size, 5);
    let c: Vec<i32> = mul(&a, &b, size, size, size);
    let t: Vec<i32> = transpose(&a, size, size);
    let sum: i32 = total(&c);
    let sum_t: i32 = total(&t);
    let tr: i32 = trace(&c, size);
    let mx: i32 = max_entry(&c);
    let corner: i32 = c[0] + c[(size * size - 1) as usize];
    let mut score: i32 = sum % 100000;
    score = score * 1000 + sum_t % 10000;
    score = score + tr * 100 + mx * 10 + corner + size * 3 + n;
    score
}
