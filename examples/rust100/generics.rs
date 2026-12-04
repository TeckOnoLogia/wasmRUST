fn id<T>(x: T) -> T {
    x
}

fn max2<T: PartialOrd>(a: T, b: T) -> T {
    if a < b {
        b
    } else {
        a
    }
}

fn first<A, B>(a: A, b: B) -> A {
    a
}

fn pick<T>(v: T, fallback: T, take: bool) -> T {
    if take {
        v
    } else {
        fallback
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = id(n * 2);
    let b: i32 = max2(a, 7);
    let c: i64 = id(3i64) + b as i64;
    let d: i32 = pick(a, b, n > 0);
    let e: i32 = first(b, 1.5);
    let f: f64 = first(2.5, true) + first(4.5, 3i64);
    (c * 2) as i32 + d + e + f as i32
}
