mod math {
    pub fn double(x: i32) -> i32 {
        x * 2
    }
    pub fn triple(x: i32) -> i32 {
        x * 3
    }
}

mod util {
    pub mod deep {
        pub fn bump(x: i32) -> i32 {
            x + 1
        }
    }
    pub fn helper(x: i32) -> i32 {
        deep::bump(x) + 10
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    math::double(n) + math::triple(2) + util::helper(3) + util::deep::bump(4)
}
