use std::borrow::Cow;

fn mk<'a>(x: &'a str) -> Cow<'a, str> {
    Cow::Borrowed(x)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = "hello".to_string();
    let a: Cow<str> = mk(&s);
    let b: Cow<str> = Cow::Owned("world".to_string());
    let mut r: i32 = 0;
    if a == "hello" {
        r = r + 1;
    }
    if b.as_ref() == "world" {
        r = r + 2;
    }
    let c: String = b.into_owned();
    if c == "world" {
        r = r + 4;
    }
    r + a.len() as i32 + c.len() as i32 + n * 0
}
