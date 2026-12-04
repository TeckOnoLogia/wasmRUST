fn bump(v: i32) -> i32 {
    v + 1
}

#[macro_export]
macro_rules! inc_exported {
    ($v:ident, $x:expr) => {
        $v = $crate::bump($x)
    };
}

macro_rules! catch_hygiene {
    ($v:ident, $o:expr, $e:expr) => {
        match $o {
            Some(w) => {
                $v = w + $e;
            }
            other => {
                if other.is_none() {
                    $v = 900 + $e;
                }
            }
        }
    };
}

macro_rules! for_hygiene {
    ($v:ident, $n:expr, $e:expr) => {
        let mut acc: i32 = 0;
        for i in 0..$n {
            acc = acc + i + $e;
        }
        $v = acc
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let other: i32 = 40;
    let i: i32 = 7;
    let mut r: i32 = 0;
    inc_exported!(r, n);
    let o: Option<i32> = Some(n);
    catch_hygiene!(r, o, other);
    let o2: Option<i32> = None;
    catch_hygiene!(r, o2, other);
    for_hygiene!(r, 4, i);
    r = r + n;
    r
}
