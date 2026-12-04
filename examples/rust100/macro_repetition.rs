macro_rules! mkvec {
    ($($x:expr),*) => {
        vec![$($x),*]
    };
}

macro_rules! add_all {
    ($dst:ident, $($x:expr),*) => {
        $(
            $dst = $dst + $x
        );*
    };
}

macro_rules! adds {
    ($($x:expr),*) => {
        0 $( + $x )*
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = mkvec!(n, 3, 5);
    let sum: i32 = v.iter().sum();
    let mut s: i32 = 0;
    add_all!(s, n, 3);
    let a: i32 = adds!(n, 1, 2);
    let e: Vec<i32> = mkvec!();
    sum * 1000 + s * 100 + a * 10 + e.len() as i32
}
