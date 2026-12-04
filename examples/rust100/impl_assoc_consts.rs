struct S {
    v: i32,
}

impl S {
    const K: i32 = 7;
    const M: i64 = 5;
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    S::K + S::M as i32 + n * 0
}
