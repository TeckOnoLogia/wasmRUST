enum Op {
    Add(i32),
    Mul(i32),
    Reset,
}

fn apply(acc: i32, o: Op) -> i32 {
    let mut r: i32 = acc;
    match o {
        Op::Add(x) if x > 0 => {
            r = acc + x;
        }
        Op::Add(_) => {
            r = acc;
        }
        Op::Mul(x) => {
            r = acc * x;
        }
        Op::Reset => {
            r = 0;
        }
    }
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut acc: i32 = 3;
    acc = apply(acc, Op::Add(5));
    acc = apply(acc, Op::Mul(2));
    acc = apply(acc, Op::Add(0 - 3));
    acc = apply(acc, Op::Reset);
    acc = apply(acc, Op::Add(7));
    let mut vals: Vec<i32> = Vec::new();
    vals.push(acc);
    vals.push(acc * 2);
    let mut last: i32 = 0;
    while let Some(x) = vals.pop() {
        last = last + x;
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if acc == 7 { r = r + bit; } bit = bit * 2;
    if last == 21 { r = r + bit; } bit = bit * 2;
    if vals.len() == 0 { r = r + bit; } bit = bit * 2;
    let some: Option<i32> = Some(n);
    if let Some(y) = some {
        if y > 0 { r = r + bit; }
    }
    bit = bit * 2;
    r + n * 0
}
