fn make(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 3);
    v.push(-2);
    v.push(7);
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = make(n);
    let c: i32 = v
        .iter()
        .filter(|x| {
            if **x > n {
                return true;
            }
            **x > 0
        })
        .count() as i32;
    let anyv: bool = v.iter().any(|x| {
        if *x == n + 3 {
            return true;
        }
        false
    });
    let allv: bool = v.iter().all(|x| {
        if *x < -10 {
            return false;
        }
        true
    });
    let mut pos: i32 = -1;
    if let Some(i) = v.iter().position(|x| {
        if *x > n {
            return true;
        }
        false
    }) {
        pos = i as i32;
    }
    let mut r: i32 = c * 100 + pos * 10;
    if anyv {
        r = r + 1;
    }
    if allv {
        r = r + 2;
    }
    r
}
