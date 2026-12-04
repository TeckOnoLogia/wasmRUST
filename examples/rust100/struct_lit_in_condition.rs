#[derive(PartialEq)]
struct P {
    x: i32,
    s: String,
}

#[derive(PartialEq)]
enum E {
    A,
    O(Option<P>),
}

fn is_pos(p: P) -> bool {
    p.x > 0
}

fn wrap(p: P) -> E {
    let o: Option<P> = Some(p);
    E::O(o)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if E::O(Some(P { x: n, s: format!("a") })) == E::O(Some(P { x: n, s: format!("a") })) {
        r = r + 1;
    }
    if E::O(Some(P { x: n, s: format!("a") })) == E::O(Some(P { x: n + 1, s: format!("a") })) {
        r = r + 10;
    }
    let w1: E = wrap(P { x: n, s: format!("w") });
    let w2: E = wrap(P { x: n, s: format!("w") });
    if w1 == w2 {
        r = r + 100;
    }
    let mut k: i32 = 0;
    while k < 2 && is_pos(P { x: n, s: format!("q") }) {
        r = r + 1000;
        k = k + 1;
    }
    for j in 0..1 {
        if is_pos(P { x: n + 1, s: format!("z") }) {
            r = r + 10000;
        }
    }
    r
}
