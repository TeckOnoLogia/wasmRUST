#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = format!("ab{}", n);
    let len0: i32 = s.len() as i32;
    drop(s);
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    let k: i32 = v[0];
    std::mem::drop(v);
    let mut w: Vec<i32> = Vec::new();
    w.push(1);
    let first: i32 = w[0];
    let u: Vec<i32> = w;
    std::mem::drop(u);
    drop(5);
    len0 + k + first
}
