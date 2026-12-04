fn addn<const N: usize>(x: i32) -> i32 {
    x + N as i32
}

fn scaled<const N: usize>(a: [i32; N]) -> i32 {
    a.len() as i32 * N as i32
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    addn::<3>(n) + scaled::<2>([n, 1]) * 100
}
