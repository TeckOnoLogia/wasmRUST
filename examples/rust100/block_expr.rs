struct P {
    x: i32,
}

fn plus1(n: i32) -> i32 {
    { n + 1 }
}

fn add1(v: i32) -> i32 {
    v + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: i32 = 10;
    let a: i32 = {
        let k: i32 = 3;
        k + n
    };
    let b = { n * 2 };
    let c: i32 = add1({ n + 1 });
    let d: i32 = if { n > 0 } {
        { a + 1 }
    } else {
        0
    };
    let s: String = {
        let t: String = format!("ab{}", n);
        t
    };
    let p: P = { P { x: n + 2 } };
    let mut sum: i32 = 0;
    for i in 0..3 {
        sum = sum + {
            if i == 1 {
                continue;
            }
            i
        };
    }
    let q: i32 = {
        let mut k: i32 = 0;
        loop {
            k = k + 1;
            if k == 3 {
                break;
            }
        }
        k
    };
    (plus1(n) % 100) * 1000000
        + (a % 100) * 10000
        + (b % 100) * 1000
        + (c % 100) * 100
        + (d % 100) * 10
        + (s.len() as i32 % 100)
        + (p.x % 10) * 100000
        + (sum % 10) * 10
        + (q % 10)
}
