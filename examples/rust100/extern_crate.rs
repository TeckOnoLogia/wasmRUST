pub extern crate core;
extern crate std as mystd;
extern crate self as krate;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    n + 3
}
