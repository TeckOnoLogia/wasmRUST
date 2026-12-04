use std::borrow::Cow;

fn tail<'a>(v: &'a [i32]) -> Cow<'a, [i32]> {
    Cow::Borrowed(v)
}

fn owned(n: i32) -> Cow<'static, [i32]> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v.push(n + 2);
    Cow::Owned(v)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v.push(n + 2);
    let c: Cow<[i32]> = Cow::Borrowed(&v);
    r = r + c.len() as i32;
    r = r + c[0] * 10;
    r = r + c[2] * 100;
    let d: Vec<i32> = c.into_owned();
    r = r + d.len() as i32 * 1000;
    let mut v2: Vec<i32> = Vec::new();
    v2.push(n);
    v2.push(n + 1);
    v2.push(n + 2);
    let o: Cow<[i32]> = Cow::Owned(v2);
    r = r + o[1] * 10000;
    let t: Cow<[i32]> = tail(&o);
    r = r + t.len() as i32 * 100000;
    let u: Cow<[i32]> = owned(n);
    r = r + u[2] * 1000000;
    let mut sum: i32 = 0;
    for x in u.iter() {
        sum = sum + x;
    }
    r = r + sum * 10000000;
    let mut ss: Vec<String> = Vec::new();
    ss.push(format!("ab{}", n));
    ss.push(format!("cd{}", n));
    let sc: Cow<[String]> = Cow::Borrowed(&ss);
    r = r + sc.len() as i32 * 100;
    let e0: String = sc[1].clone();
    r = r + e0.len() as i32;
    r
}
