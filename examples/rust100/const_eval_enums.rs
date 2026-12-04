enum Color {
    R,
    G,
    B(i32),
}

const fn score(c: Color) -> i32 {
    match c {
        Color::R => 1,
        Color::G => 2,
        Color::B(x) => x + 3,
    }
}

const fn mk(x: i32) -> Color {
    Color::B(x)
}

const fn pick(c: Color, extra: i32) -> i32 {
    match c {
        Color::B(x) if x > 10 => x * 2,
        Color::B(x) => x + extra,
        _ => extra,
    }
}

const fn classify(c: Color) -> i32 {
    let mut r: i32 = 0;
    match c {
        Color::R => {
            r = 10;
        }
        Color::G => {
            r = 20;
        }
        Color::B(x) => {
            r = x + 30;
        }
    }
    r
}

const A: i32 = score(Color::R);
const B: i32 = score(Color::B(7));
const C: i32 = score(mk(4));
const D: i32 = pick(Color::B(20), 10);
const E2: i32 = pick(Color::B(2), 10);
const F: i32 = pick(Color::G, 10);
const G2: i32 = classify(Color::B(5));

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    A * 1000000 + B * 100000 + C * 10000 + D * 1000 + E2 * 100 + F * 10 + G2 + n
}
