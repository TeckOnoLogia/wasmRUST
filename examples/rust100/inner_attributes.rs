#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(unused_variables)]

fn helper(x: i32) -> i32 {
    x + 1
}

fn inner_block() -> i32 {
    #![allow(unused_mut)]
    let mut v: i32 = 4;
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    helper(n) + inner_block()
}
