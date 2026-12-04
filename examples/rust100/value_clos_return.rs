use std::cmp::Ordering;

fn make(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(3);
    v.push(-4);
    v.push(9);
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = make(n);

    let a: i32 = v
        .iter()
        .map(|x| {
            if *x > n {
                return 100;
            }
            if *x < 0 {
                return 1;
            }
            *x
        })
        .sum();

    let mut b: i32 = -1;
    if let Some(m) = v
        .iter()
        .map(|x| {
            if *x > n {
                return *x * 10;
            }
            *x
        })
        .max()
    {
        b = m;
    }

    let mut c: i32 = -1;
    if let Some(y) = v.iter().min_by_key(|x| {
        if **x < 0 {
            return **x + 1000;
        }
        **x
    }) {
        c = *y;
    }

    let mut d: i32 = -1;
    if let Some(z) = v.iter().max_by(|p, q| {
        if **p > **q {
            return Ordering::Greater;
        }
        if **p < **q {
            return Ordering::Less;
        }
        Ordering::Equal
    }) {
        d = *z;
    }

    let e: i32 = v.iter().fold(0, |acc, x| {
        if *x < 0 {
            return acc + 500;
        }
        acc + *x
    });

    let w: Vec<i32> = v
        .iter()
        .map(|x| {
            if *x > n {
                return 7;
            }
            *x + 1
        })
        .collect();

    a * 1000000 + b * 10000 + c * 100 + d + e + w.len() as i32
}
