enum Kind {
    KA,
    KB,
}

struct Named<T> {
    name: String,
    kind: Kind,
    v: T,
}

fn mk<T>(v: T) -> Named<T> {
    Named { name: "abcd".to_string(), kind: Kind::KB, v: v }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a = mk(n * 2);
    let mut r: i32 = a.name.len() as i32 + a.v;
    match a.kind {
        Kind::KA => {}
        Kind::KB => {
            r = r + 100;
        }
    }
    r
}
