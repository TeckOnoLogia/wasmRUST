macro_rules! set_from {
    ($v:ident, $e:expr) => {
        let q: i32 = 3;
        $v = $e + q
    };
}

macro_rules! sum_up {
    ($v:ident, $n:expr) => {
        let mut acc: i32 = 0;
        for k in 0..$n {
            acc = acc + k;
        }
        $v = acc
    };
}

macro_rules! add_lit {
    ($a:literal, $b:literal) => {
        $a + $b
    };
}

macro_rules! mk_ty {
    ($v:ident, $t:ty) => {
        let z: $t = 3;
        $v = z
    };
}

macro_rules! with_ident {
    ($v:ident) => {
        $v * 2
    };
}

macro_rules! sum_exprs {
    ($($x:expr),*) => {
        0 $( + $x )*
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let q: i32 = n + 2;
    let mut a: i32 = 0;
    set_from!(a, q);
    let k: i32 = 4;
    let mut b: i32 = 0;
    sum_up!(b, k);
    let mut t: i32 = 0;
    mk_ty!(t, i32);
    let l: i32 = add_lit!(4, 5);
    let w: i32 = with_ident!(q);
    let sm: i32 = sum_exprs!(1, n, 2);
    a * 1000000 + b * 10000 + t * 1000 + l * 100 + w * 10 + sm
}
