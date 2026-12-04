#[derive(Clone)]
enum E {
    A,
    B(i32),
    C(i64),
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: E = E::B(5);
    let y: E = E::B(9);
    let z: E = E::A;
    let c: E = E::C(7000000000);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    if matches!(x, E::B(5)) {
        r += bit;
    }
    bit = bit * 2;

    if matches!(x, E::B(9)) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    if matches!(y, E::B(9)) {
        r += bit;
    }
    bit = bit * 2;

    if matches!(y, E::B(5)) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    if matches!(x, E::B(_)) {
        r += bit;
    }
    bit = bit * 2;

    if matches!(z, E::A | E::B(5)) {
        r += bit;
    }
    bit = bit * 2;

    if matches!(x, E::A | E::B(9)) {
        r += 1000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    if matches!(c, E::C(7000000000)) {
        r += bit;
    }
    bit = bit * 2;

    if matches!(c, E::C(1)) {
        r += 1000;
    } else {
        r += bit;
    }

    r + n * 0
}
