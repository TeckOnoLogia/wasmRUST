struct Wide {
    v: i64,
}

impl From<i32> for Wide {
    fn from(x: i32) -> Wide {
        Wide { v: (x as i64) * 3i64 }
    }
}

struct Pair {
    a: i32,
    b: i32,
}

impl From<Wide> for Pair {
    fn from(w: Wide) -> Pair {
        Pair { a: (w.v / 3i64) as i32, b: 7 }
    }
}

fn mk(n: i32) -> Wide {
    n.into()
}

fn ret_into(n: i32) -> Pair {
    let w: Wide = Wide { v: (n as i64) * 3i64 };
    return w.into();
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let w: Wide = n.into();
    if w.v == (n as i64) * 3i64 { r = r + bit; } bit = bit * 2;
    let p: Pair = w.into();
    if p.a == n && p.b == 7 { r = r + bit; } bit = bit * 2;
    let m: Wide = mk(n);
    if m.v == (n as i64) * 3i64 { r = r + bit; } bit = bit * 2;
    let q: Pair = ret_into(n);
    if q.a == n && q.b == 7 { r = r + bit; } bit = bit * 2;
    let y: i64 = n.into();
    if y == n as i64 { r = r + bit; } bit = bit * 2;
    let f: f64 = n.into();
    if f == n as f64 { r = r + bit; } bit = bit * 2;
    let s: String = "ab".into();
    if s == "ab" { r = r + bit; } bit = bit * 2;
    let t: String = s.clone().into();
    if t == "ab" { r = r + bit; } bit = bit * 2;
    let same: i32 = n.into();
    if same == n { r = r + bit; } bit = bit * 2;
    r + n * 0
}
