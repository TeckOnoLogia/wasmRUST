fn take3(a: [i32; 3]) -> i32 {
    a[0] + a[1] + a[2]
}

fn make3(n: i32) -> [i32; 3] {
    [n, 1, 2]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 3] = make3(n);
    take3([n, 1, 2]) + take3(a)
}
