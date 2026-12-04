#[derive(Default)]
enum Flag {
    #[default]
    A,
    B,
}

#[derive(Default)]
struct Rich {
    name: String,
    items: Vec<i32>,
    first: Option<i32>,
    f: Flag,
}

fn maxo<T: Ord>(a: T, b: T) -> T {
    if a < b {
        b
    } else {
        a
    }
}

fn maxp<T: PartialOrd>(a: T, b: T) -> T {
    if a < b {
        b
    } else {
        a
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: Rich = Rich::default();
    let mut acc: i32 = 1000 + r.name.len() as i32 + r.items.len() as i32;
    match r.first {
        Some(_) => {
            acc = acc + 500;
        }
        None => {
            acc = acc + 50;
        }
    }
    match r.f {
        Flag::A => {
            acc = acc + 7;
        }
        Flag::B => {
            acc = acc + 900;
        }
    }
    acc + maxo(n, 7) * 10 + maxp(n + 1, 3)
}
