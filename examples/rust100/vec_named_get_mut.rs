#[derive(Clone)]
struct P { a: i32, b: String }
#[derive(Clone)]
enum E { A, B(i32) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<P> = Vec::new();
    v.push(P { a: 1, b: String::from("a") });
    v.push(P { a: 2, b: String::from("b") });
    let mut r: i32 = 0;
    if let Some(p) = v.get_mut(1) {
        p.a = p.a + 10;
        p.b = String::from("q");
    }
    if v[1].a == 12 { r += 1; }
    if let Some(t) = v.get_mut(0) {
        t.a += 5;
    }
    if v[0].a == 6 { r += 2; }
    if let Some(q) = v.get_mut(5) {
        q.a = 99;
    } else {
        r += 4;
    }
    if v.len() == 2 { r += 8; }
    let w: String = v[1].b.clone();
    if w == "q" { r += 16; }
    let mut e: Vec<E> = Vec::new();
    e.push(E::A);
    e.push(E::B(5));
    if let Some(x) = e.get_mut(1) {
        *x = E::B(7);
    }
    let e1: E = e[1].clone();
    if matches!(e1, E::B(7)) { r += 32; }
    if let Some(y) = e.get_mut(0) {
        *y = E::B(9);
    }
    let e0: E = e[0].clone();
    if matches!(e0, E::B(9)) { r += 64; }
    r + n * 0
}
