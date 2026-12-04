macro_rules! sum_plus {
    ($($x:expr),+) => {
        0 $( + $x )+
    };
}

macro_rules! sum_semi {
    ($($x:expr);+) => {
        0 $( + $x )+
    };
}

macro_rules! count_semi {
    ($($x:expr);*) => {{
        let mut c: i32 = 0;
        $(
            c = c + $x;
        )*
        c
    }};
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = sum_plus!(n, 2);
    let b: i32 = sum_semi!(n; 3; 4);
    let c: i32 = count_semi!(1; 2; 3);
    let d: i32 = count_semi!();
    a * 1000 + b * 10 + c + d * 7 + n * 0
}
