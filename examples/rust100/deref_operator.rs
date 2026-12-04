use std::ops::Deref;

struct Wrap {
    v: i32,
}

impl Deref for Wrap {
    type Target = i32;

    fn deref(&self) -> &i32 {
        &self.v
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let w = Wrap { v: 7 };
    let a: i32 = *w;
    let b: i32 = *w + 5;
    a + b + n * 0
}
