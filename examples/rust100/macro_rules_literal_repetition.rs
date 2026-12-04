macro_rules! calc {
    (sum $($x:expr),*) => { 0 $(+ $x)* };
    (prod $($x:expr),*) => { 1 $(* $x)* };
}

macro_rules! semi_sum {
    (total $($x:expr);*) => { 0 $(+ $x)* };
}

macro_rules! plus_sum {
    (plus $($x:expr),+) => { 0 $(+ $x)* };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    if calc!(sum 1, 2, 3, 4) == 10 {
        r += bit;
    }
    bit = bit * 2;
    if calc!(prod 2, 3, 4) == 24 {
        r += bit;
    }
    bit = bit * 2;
    if calc!(sum) == 0 {
        r += bit;
    }
    bit = bit * 2;
    if semi_sum!(total 5; 6; 7) == 18 {
        r += bit;
    }
    bit = bit * 2;
    if plus_sum!(plus 10, 20) == 30 {
        r += bit;
    }
    bit = bit * 2;
    if calc!(sum 1, 2) + calc!(prod 3, 5) == 18 {
        r += bit;
    }
    bit = bit * 2;

    let v: i32 = calc!(sum 1, 1, 1, 1, 1);
    if v == 5 {
        r += bit;
    }

    r + n * 0
}
