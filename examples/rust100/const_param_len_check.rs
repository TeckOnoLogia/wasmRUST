fn build<const N: usize>(x: i32) -> i32 {
    let a: [i32; N] = [x; N];
    a.len() as i32 + a[0]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    build::<3>(n)
}
