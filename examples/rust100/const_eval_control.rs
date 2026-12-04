const fn two(x: i32) -> i32 {
    let y: i32 = x + 1;
    y * 2
}

const fn clamp8(x: i32) -> i32 {
    if x < 0 {
        0
    } else if x > 8 {
        8
    } else {
        x
    }
}

const fn sign(x: i32) -> i32 {
    if x > 0 {
        1
    } else if x < 0 {
        -1
    } else {
        0
    }
}

const fn notb(x: bool) -> bool {
    !x
}

const fn pick(flag: bool, a: i32, b: i32) -> i32 {
    if flag {
        a
    } else {
        b
    }
}

const A: i32 = two(3);
const B: i32 = clamp8(12);
const C: i32 = clamp8(-4);
const D: i32 = sign(-7);
const E: i32 = sign(9);
const F: bool = notb(true);
const G: bool = notb(false);
const H: i32 = pick(G, 5, 6);
const I2: i32 = pick(F, 5, 6);

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = A + B + C + D + E + H + I2;
    if F {
        r = r + 1000;
    }
    if G {
        r = r + 2000;
    }
    r + n
}
