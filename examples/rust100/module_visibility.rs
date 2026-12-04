mod util {
    pub(in crate::util) fn helper(x: i32) -> i32 {
        x + 5
    }

    pub fn outer(x: i32) -> i32 {
        helper(x) * 2
    }

    pub struct P {
        pub(crate) x: i32,
        y: i32,
    }

    pub fn make(v: i32) -> P {
        P { x: v, y: v + 1 }
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = util::make(n);
    util::outer(p.x) + p.x
}
