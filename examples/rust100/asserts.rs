fn checked(n: i32) -> i32 {
    assert!(n >= 0, "n muss positiv sein");
    assert_ne!(n, 7);
    assert_eq!(n + 1, n + 1);
    n * 2
}

fn limited(n: i32) -> i32 {
    if n > 100 {
        panic!("zu groß: {}", n);
    }
    checked(n)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    limited(n) + 1
}
