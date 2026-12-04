#[derive(Clone)]
struct P {
    a: i32,
    b: String,
}

struct Bag {
    xs: Vec<i32>,
    ps: Vec<P>,
    names: Vec<String>,
    fs: Vec<f64>,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let mut xs: Vec<i32> = Vec::new();
    xs.push(1);
    xs.push(2);
    let mut ps: Vec<P> = Vec::new();
    ps.push(P { a: 1, b: String::from("a") });
    ps.push(P { a: 2, b: String::from("b") });
    let mut names: Vec<String> = Vec::new();
    names.push(String::from("aa"));
    let mut fs: Vec<f64> = Vec::new();
    fs.push(1.5);
    fs.push(2.5);
    let mut bag: Bag = Bag { xs: xs, ps: ps, names: names, fs: fs };

    if let Some(x) = bag.xs.get_mut(0) {
        *x = 5;
        *x += 1;
    }
    if bag.xs[0] == 6 {
        r += bit;
    }
    bit = bit * 2;

    if let Some(p) = bag.ps.get_mut(1) {
        p.a = 9;
        p.b = String::from("z");
    }
    if bag.ps[1].a == 9 {
        r += bit;
    }
    bit = bit * 2;

    let w: String = bag.ps[1].b.clone();
    if w == "z" {
        r += bit;
    }
    bit = bit * 2;

    if let Some(y) = bag.ps.get_mut(5) {
        y.a = 1;
    } else {
        r += bit;
    }
    bit = bit * 2;

    if bag.xs.len() == 2 {
        r += bit;
    }
    bit = bit * 2;

    if let Some(s) = bag.names.get_mut(0) {
        *s = String::from("qq");
    }
    let n0: String = bag.names[0].clone();
    if n0 == "qq" {
        r += bit;
    }
    bit = bit * 2;

    if let Some(f) = bag.fs.get_mut(1) {
        *f = 9.5;
    }
    if bag.fs[1] == 9.5 {
        r += bit;
    }
    bit = bit * 2;

    if let Some(z) = bag.names.get_mut(9) {
        *z = String::from("x");
    } else {
        r += bit;
    }

    r + n * 0
}
