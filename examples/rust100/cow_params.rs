use std::borrow::Cow;

fn clen(c: Cow<str>) -> i32 {
    c.len() as i32
}

fn first(c: Cow<[i32]>) -> i32 {
    c[0]
}

fn vs(c: Cow<[i32]>) -> i32 {
    let mut s: i32 = 0;
    for x in c.iter() {
        s = s + x;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = format!("ab{}", n);
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(2);
    let a: Cow<str> = Cow::Borrowed(&s);
    let mut v2: Vec<i32> = Vec::new();
    v2.push(n + 2);
    v2.push(5);
    let b1: Cow<[i32]> = Cow::Borrowed(&v);
    let b2: Cow<[i32]> = Cow::Borrowed(&v2);
    let o: Cow<str> = Cow::Owned(format!("xyz{}", n));
    let mut w: Vec<i32> = Vec::new();
    w.push(7);
    w.push(n + 1);
    let d1: Cow<[i32]> = Cow::Owned(w);
    let mut w2: Vec<i32> = Vec::new();
    w2.push(7);
    w2.push(n + 1);
    let d2: Cow<[i32]> = Cow::Owned(w2);
    clen(a) * 100000 + first(b1) * 10000 + vs(b2) * 100 + clen(o) * 10 + vs(d1) + vs(d2) * 10
}
