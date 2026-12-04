fn take<const N: usize>(a: [i32; N]) -> i32 {
    a.len() as i32 + a[0]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a2: [i32; 2] = [n, 1];
    let a5: [i32; 5] = [n, 1, 2, 3, 4];
    take::<2>(a2) * 100 + take::<5>(a5)
}
