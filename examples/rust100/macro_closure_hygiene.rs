macro_rules! sum_plus {
    ($out:ident, $vec:ident, $e:expr) => {
        $out = $vec.iter().map(|q| *q + $e).sum()
    };
}

macro_rules! sum_block {
    ($out:ident, $vec:ident, $e:expr) => {
        $out = $vec
            .iter()
            .map(|q| {
                if *q > 1 {
                    return *q * 10 + $e;
                }
                *q
            })
            .sum()
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let q: i32 = n + 10;
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    let mut s: i32 = 0;
    sum_plus!(s, v, q);
    let mut t: i32 = 0;
    sum_block!(t, v, q);
    let mut c: i32 = 0;
    for i in 0..2 {
        let mut z: i32 = 0;
        sum_plus!(z, v, q + i);
        c = c + z;
    }
    s * 1000000 + t * 1000 + c % 1000
}
