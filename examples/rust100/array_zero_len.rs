struct Empty {
    data: [i32; 0],
    v: i32,
}

fn zero() -> [i32; 0] {
    []
}

fn count(a: [i32; 0]) -> i32 {
    a.len() as i32
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 0] = [];
    let b: [i32; 0] = zero();
    let e: Empty = Empty { data: [], v: n };
    count(a) + count(b) + e.data.len() as i32 + e.v
}
