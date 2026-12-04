use std::ops::{Deref, DerefMut};

struct Wrap {
    v: i32,
}

impl Deref for Wrap {
    type Target = i32;

    fn deref(&self) -> &i32 {
        &self.v
    }
}

impl DerefMut for Wrap {
    fn deref_mut(&mut self) -> &mut i32 {
        &mut self.v
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut w = Wrap { v: 5 };
    *w += 3;
    let a: i32 = *w;
    *w = a * 2;
    a + w.v + n * 0
}
