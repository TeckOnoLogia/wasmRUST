enum E {
    A,
    B(i32),
}

fn peek(e: E) -> i32 {
    match e {
        E::A => 5,
        E::B(y) => y,
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let e: E = E::B(n + 2);
    match e {
        v @ E::A => {
            r = r + 1;
        }
        v @ E::B(x) => {
            r = r + x * 10;
            r = r + peek(v);
        }
    }
    let e2: E = E::A;
    match e2 {
        v @ E::B(x) if x > 0 => {
            r = r + x;
        }
        v @ E::A => {
            r = r + peek(v) * 100;
        }
        _ => {
            r = r + 1000;
        }
    }
    let e3: E = E::B(n + 7);
    let z: i32 = match e3 {
        v @ E::A => peek(v),
        v @ E::B(x) => peek(v) * 10 + x,
    };
    r + z * 1000
}
