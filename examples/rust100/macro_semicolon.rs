macro_rules! setv {
    ($v:ident, $e:expr) => {
        $v = $e;
    };
}

macro_rules! bump {
    ($v:ident) => {
        $v += 1;
    };
}

macro_rules! addto {
    ($v:ident, $e:expr) => {
        $v = $v + $e;
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: i32 = 0;
    setv!(a, n + 1);
    bump!(a);
    bump!(a);

    let mut b: i32 = 0;
    for i in 0..3 {
        addto!(b, i);
        bump!(b);
    }

    let mut c: i32 = 0;
    if n > 0 {
        setv!(c, n);
        bump!(c);
    } else {
        setv!(c, 7);
    }

    match n {
        1 => {
            bump!(c);
        }
        _ => {
            setv!(c, c + 100);
        }
    }
    ;;
    a * 10000 + b * 100 + c
}
