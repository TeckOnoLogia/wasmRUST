include!("data/inc_code.rs");

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e: i32 = include!("data/inc_expr.rs");
    inc_add(n, 2) * 100 + INC_K * 10 + e
}
