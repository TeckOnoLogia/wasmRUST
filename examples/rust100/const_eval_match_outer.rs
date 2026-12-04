const fn pick(n: i32) -> i32 {
    let mut r: i32 = 100;
    let x: i32 = match n {
        0 => {
            r = r + 1;
            7
        }
        _ => {
            r = r + n;
            9
        }
    };
    r * 10 + x
}

const fn block_assign(n: i32) -> i32 {
    let mut acc: i32 = 1;
    let v: i32 = {
        acc = acc + n;
        acc * 2
    };
    acc * 100 + v
}

const A: i32 = pick(0);
const B: i32 = pick(5);
const C: i32 = pick(-3);
const D: i32 = block_assign(4);

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    A * 10000 + B * 100 + C + D * 1000000 + n * 0
}
