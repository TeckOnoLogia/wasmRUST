struct Pair {
    x: i32,
    tag: i32,
}

struct Bag {
    a: Vec<i32>,
    b: Vec<i32>,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    a.push(3);
    let mut b: Vec<i32> = Vec::new();
    b.push(10);
    b.push(20);
    b.push(30);

    let mut s: i32 = 0;
    for x in a.iter().chain(b.iter()) {
        s = s + x;
    }

    let mut c: i32 = 0;
    for x in a.iter().chain(b.iter()).chain(a.iter()) {
        c = c + x;
    }

    let mut t: i32 = 0;
    for x in a.iter().chain(b.iter()).take(3) {
        t = t * 10 + x;
    }

    let mut u: i32 = 0;
    for x in a.iter().chain(b.iter()).map(|y| *y * 2) {
        u = u + x;
    }

    let mut f: i32 = 0;
    for x in a.iter().chain(b.iter()).filter(|y| **y > 3) {
        f = f + *x;
    }

    let mut h: i32 = 0;
    for x in a.iter().chain(b.iter()) {
        if *x == 20 {
            break;
        }
        if *x == 3 {
            continue;
        }
        h = h + *x;
    }

    let mut names: Vec<String> = Vec::new();
    names.push(format!("aa{}", n));
    names.push(format!("b"));
    let mut more: Vec<String> = Vec::new();
    more.push(format!("cc"));
    let mut sl: i32 = 0;
    for q in names.iter().chain(more.iter()) {
        sl = sl + q.len() as i32;
    }

    let mut ps: Vec<Pair> = Vec::new();
    ps.push(Pair { x: n, tag: 1 });
    let mut qs: Vec<Pair> = Vec::new();
    qs.push(Pair { x: 7, tag: 2 });
    qs.push(Pair { x: 9, tag: 3 });
    let mut px: i32 = 0;
    for p in ps.iter().chain(qs.iter()) {
        px = px + p.x * 10 + p.tag;
    }

    let mut g: Bag = Bag { a: Vec::new(), b: Vec::new() };
    g.a.push(n + 1);
    g.b.push(4);
    let mut gs: i32 = 0;
    for x in g.a.iter().chain(g.b.iter()) {
        gs = gs + x;
    }

    s * 10000000
        + c * 100000
        + t * 1000
        + u * 10
        + f
        + h * 0
        + sl * 0
        + px * 0
        + gs * 0
}
