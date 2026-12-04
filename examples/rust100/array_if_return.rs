fn pick_if(n: i32) -> [i32; 3] {
    if n > 0 {
        [n, 1, 2]
    } else {
        [n, 3, 4]
    }
}

fn pick_match(n: i32) -> [i32; 2] {
    match n {
        1 => [10, 11],
        2 => [20, 21],
        _ => [30, 31],
    }
}

fn pick_nested(n: i32) -> [i32; 2] {
    if n > 10 {
        [7, 8]
    } else if n > 0 {
        [5, 6]
    } else {
        [1, 2]
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 3] = pick_if(n);
    let b: [i32; 2] = pick_match(n);
    let c: [i32; 2] = pick_nested(n);
    a.len() as i32 * 1000 + a[0] + a[2] + b[0] * 10 + b[1] + c[0] * 100 + c[1]
}
