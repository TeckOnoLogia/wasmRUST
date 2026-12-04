struct P {
    x: i32,
    y: i32,
}

struct Acc {
    n: i32,
}

impl Acc {
    fn bump(&mut self, k: i32) -> i32 {
        for i in 0..k {
            self.n = self.n + 1;
            if i == 2 {
                return self.n + 100;
            }
        }
        self.n
    }
}

fn make_v(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 3);
    v.push(n + 7);
    v
}

fn find_first(v: Vec<i32>, n: i32) -> i32 {
    for x in v.iter() {
        if *x > n {
            return *x;
        }
    }
    -1
}

fn find_enum(v: Vec<i32>, n: i32) -> i32 {
    for (i, x) in v.iter().enumerate() {
        if *x > n {
            return (i as i32) * 10 + *x;
        }
    }
    -1
}

fn sum_until(v: Vec<i32>, n: i32) -> i32 {
    let mut s: i32 = 0;
    for x in v {
        if x > n {
            return s;
        }
        s = s + x;
    }
    s
}

fn pop_until(v: &mut Vec<i32>, n: i32) -> i32 {
    while let Some(x) = v.pop() {
        if x > n {
            return x;
        }
    }
    -1
}

fn ret_vec(n: i32) -> Vec<i32> {
    for i in 0..n {
        if i == 2 {
            let mut r: Vec<i32> = Vec::new();
            r.push(i);
            r.push(i + 1);
            return r;
        }
    }
    let mut e: Vec<i32> = Vec::new();
    e.push(-1);
    e
}

fn ret_str(n: i32) -> String {
    for i in 0..n {
        if i == 2 {
            return format!("hit{}", i);
        }
    }
    String::from("none")
}

fn ret_opt(n: i32) -> Option<i32> {
    for i in 0..n {
        if i == 2 {
            return Some(i * 10);
        }
    }
    None
}

fn ret_struct(n: i32) -> P {
    for i in 0..n {
        if i == 2 {
            return P { x: i, y: i + 1 };
        }
    }
    P { x: -1, y: -1 }
}

fn ret_tuple(n: i32) -> (i32, i32) {
    for i in 0..n {
        if i == 2 {
            return (i, i + 5);
        }
    }
    (-1, -1)
}

fn ret_result(n: i32) -> Result<i32, String> {
    for i in 0..n {
        if i == 2 {
            return Ok(i * 3);
        }
    }
    Err(String::from("no"))
}

fn addto(acc: &mut i32, k: i32) -> i32 {
    for i in 0..k {
        *acc = *acc + 1;
        if i == 1 {
            return *acc + 50;
        }
    }
    *acc
}

fn opt(k: i32) -> Option<i32> {
    if k == 2 {
        Some(k)
    } else {
        None
    }
}

async fn af(n: i32) -> i32 {
    for i in 0..n {
        yield_now().await;
        if i == 3 {
            return 100 + i;
        }
    }
    9
}

async fn ag(n: i32) -> i32 {
    for i in 0..n {
        yield_now().await;
        if let Some(x) = opt(i) {
            if x == 2 {
                return 90 + i;
            }
        }
    }
    -1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = find_first(make_v(n), n);
    let b: i32 = find_enum(make_v(n), n);
    let c: i32 = sum_until(make_v(n), n);
    let mut pv: Vec<i32> = make_v(n);
    let d: i32 = pop_until(&mut pv, n);
    let rv: Vec<i32> = ret_vec(n);
    let rs: String = ret_str(n);
    let mut ro: i32 = 0;
    if let Some(v) = ret_opt(n) {
        ro = v;
    }
    let rp: P = ret_struct(n);
    let (rt0, rt1) = ret_tuple(n);
    let mut rr: i32 = -7;
    if let Ok(v) = ret_result(n) {
        rr = v;
    }
    let mut acc: i32 = 0;
    let ra: i32 = addto(&mut acc, n);
    let mut st: Acc = Acc { n: 0 };
    let rb: i32 = Acc::bump(&mut st, n);
    let base: i32 = a + b + c + d + rv.len() as i32 + rv[0] + rs.len() as i32;
    base + ro + rp.x + rp.y + rt0 + rt1 + rr + ra + acc + rb + st.n
        + block_on(af(n)) + block_on(ag(n))
}
