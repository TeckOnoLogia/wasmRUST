macro_rules! make_fn {
    ($n:ident, $body:block) => {
        fn $n() -> i32 {
            $body
        }
    };
}

macro_rules! make_pair {
    ($a:ident, $b:ident) => {
        fn $a() -> i32 {
            3 * 2
        }
        fn $b() -> i32 {
            4 * 2
        }
    };
}

macro_rules! make_struct {
    ($s:ident) => {
        struct $s {
            v: i32,
        }
    };
}

macro_rules! make_impl {
    ($s:ident) => {
        impl $s {
            fn doubled(&self) -> i32 {
                self.v * 2
            }
        }
    };
}

make_fn!(seven, { 7 });

make_pair!(twice, thrice);

make_struct!(Wrap);

make_impl!(Wrap);

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let w: Wrap = Wrap { v: n + 1 };
    seven() + twice() * 10 + thrice() * 100 + w.v * 1000 + w.doubled() * 10000 + n * 0
}
