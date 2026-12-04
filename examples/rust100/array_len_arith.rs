const K: usize = 6;
const M: usize = 2;

fn make3(n: i32) -> [i32; K / 2] {
    [n, 1, 2]
}

fn sum3(a: [i32; K / 2]) -> i32 {
    a.len() as i32 + a[0] + a[2]
}

fn pass3(a: [i32; 3]) -> i32 {
    let b: [i32; 3] = a;
    b[1] + b[2]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; K * M - 4] = [n, 1, 2, 3, 4, 5, 6, 7];
    let b: [i32; (K + M) / 2] = [n, 1, 2, 3];
    let c: [i32; K / 2] = make3(n);
    let d: [i32; 3] = c;
    a[7] + b[3] + sum3(c) + pass3(d)
}
