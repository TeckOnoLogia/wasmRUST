struct Acc {
    bal: i32,
    ops: i32,
}

enum Op {
    Add(i32),
    Sub(i32),
    Noop,
}

fn apply(a: &mut Acc, o: Op) -> bool {
    match o {
        Op::Add(v) => {
            a.bal += v;
        }
        Op::Sub(v) => {
            if a.bal < v {
                return false;
            }
            a.bal -= v;
        }
        Op::Noop => {}
    }
    a.ops += 1;
    true
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Acc = Acc { bal: 0, ops: 0 };
    let mut i: i32 = 0;
    while i < n {
        let mut op: Op = Op::Noop;
        if i % 3 == 0 {
            op = Op::Add(i + 5);
        }
        if i % 5 == 0 {
            op = Op::Sub(i + 1);
        }
        if !apply(&mut a, op) {
            return a.bal * 100 + i;
        }
        i += 1;
    }
    a.bal * 1000 + a.ops
}
