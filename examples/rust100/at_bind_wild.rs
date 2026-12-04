#[derive(PartialEq)]
enum E {
    A,
    B(i32),
    C(String),
}

fn peek(e: E) -> i32 {
    match e {
        E::A => 0,
        x @ _ => {
            let mut t: i32 = -100;
            match x {
                E::B(v) => {
                    t = v;
                }
                E::C(s) => {
                    t = s.len() as i32 * 10;
                }
                _ => {}
            }
            t
        }
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    r = r + peek(E::B(n)) * 1000;
    r = r + peek(E::C(format!("ab"))) * 10;
    r = r + peek(E::A);
    let e: E = E::C(format!("q{}", n));
    match e {
        E::A => {
            r = r + 1000000;
        }
        s @ _ if s != E::A => {
            r = r + 5;
        }
        _ => {
            r = r + 7;
        }
    }
    r
}
