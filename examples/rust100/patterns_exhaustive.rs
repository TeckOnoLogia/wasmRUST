enum E {
    A,
    B,
    C,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: E = E::A;
    let b: E = E::B;
    let c: E = E::C;
    let ra: i32 = match a {
        E::A => 10,
        E::B => 20,
        E::C => 30,
    };
    let rb: i32 = match b {
        E::A => 1,
        E::B if n > 0 => 2,
        E::B => 3,
        E::C => 4,
    };
    let rc: i32 = match c {
        E::A => 0,
        _ => 5,
    };
    ra * 100 + rb * 10 + rc
}
