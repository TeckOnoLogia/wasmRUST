const K: usize = 2;

fn sum6(a: [i32; (K + 1) * 2]) -> i32 {
    a.len() as i32 + a[0]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; (K + 1) * 2] = [n, 1, 2, 3, 4, 5];
    sum6(a)
}
