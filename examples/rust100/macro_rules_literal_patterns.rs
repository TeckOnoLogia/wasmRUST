macro_rules! calc {
    (add $a:expr, $b:expr) => { $a + $b };
    (sub $a:expr, $b:expr) => { $a - $b };
    (mul $a:expr, $b:expr) => { $a * $b };
}

macro_rules! setv {
    (set $n:ident = $v:expr) => { let $n = $v; };
}

macro_rules! arrow_pair {
    ($a:expr => $b:expr) => { $a * 10 + $b };
}

macro_rules! branch {
    (zero) => { 0 };
    (one $x:expr) => { $x };
    (two $x:expr, $y:expr) => { $x + $y };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    if calc!(add 2, 3) == 5 {
        r += bit;
    }
    bit = bit * 2;
    if calc!(sub 9, 4) == 5 {
        r += bit;
    }
    bit = bit * 2;
    if calc!(mul 4, 5) == 20 {
        r += bit;
    }
    bit = bit * 2;

    setv!(set q = 7);
    if q == 7 {
        r += bit;
    }
    bit = bit * 2;
    setv!(set w = 2 + 3);
    if w == 5 {
        r += bit;
    }
    bit = bit * 2;

    if arrow_pair!(4 => 2) == 42 {
        r += bit;
    }
    bit = bit * 2;

    if branch!(zero) == 0 {
        r += bit;
    }
    bit = bit * 2;
    if branch!(one 9) == 9 {
        r += bit;
    }
    bit = bit * 2;
    if branch!(two 3, 4) == 7 {
        r += bit;
    }
    bit = bit * 2;

    if calc!(add branch!(one 1), 2) == 3 {
        r += bit;
    }
    bit = bit * 2;

    if calc!(mul calc!(add 1, 1), branch!(one 3)) == 6 {
        r += bit;
    }
    bit = bit * 2;

    let mut v: Vec<i32> = Vec::new();
    v.push(calc!(add 10, 20));
    v.push(calc!(mul 2, 3));
    if v.len() == 2 && v[0] == 30 && v[1] == 6 {
        r += bit;
    }
    bit = bit * 2;

    let s: String = format!("{}", calc!(sub 100, 1));
    if s == "99" {
        r += bit;
    }

    r + n * 0
}
