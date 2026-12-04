macro_rules! square {
    ($x:expr) => {
        ($x) * ($x)
    };
}

macro_rules! five {
    () => {
        5
    };
}

macro_rules! addmul {
    ($a:expr, $b:expr) => {
        $a * $b + $a
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = square!(n + 1);
    let b: i32 = five!();
    let c: i32 = addmul!(n, 3);
    a + b + c
}
