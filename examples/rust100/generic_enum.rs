enum Wrap<T> {
    Empty,
    Full(T),
}

fn full<T>(x: T) -> Wrap<T> {
    Wrap::Full(x)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let w = full(n * 2);
    let mut r: i32 = 0;
    match w {
        Wrap::Empty => {
            r = 0 - 1;
        }
        Wrap::Full(v) => {
            r = v + 5;
        }
    }
    r
}
