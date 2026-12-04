use std::mem::MaybeUninit;

fn make(n: i32) -> i32 {
    let t: MaybeUninit<i32> = MaybeUninit::new(n + 1);
    let v = unsafe { t.assume_init() };
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: MaybeUninit<i32> = MaybeUninit::new(n + 2);
    let v = unsafe { x.assume_init() };
    let mut y: MaybeUninit<i32> = MaybeUninit::uninit();
    y.write(n + 3);
    let w = unsafe { y.assume_init() };
    let z: MaybeUninit<i32> = MaybeUninit::zeroed();
    let q = unsafe { z.assume_init() };
    let m: MaybeUninit<i64> = MaybeUninit::new((n as i64) + 4);
    let r = unsafe { m.assume_init() };
    let mut f: MaybeUninit<f64> = MaybeUninit::uninit();
    f.write(0.5);
    let g = unsafe { f.assume_init() };
    let b: MaybeUninit<bool> = MaybeUninit::new(n > 0);
    let t = unsafe { b.assume_init() };
    let mut u: MaybeUninit<i32> = MaybeUninit::uninit();
    u.write(1);
    u.write(n + 5);
    let s = unsafe { u.assume_init() };
    let mut r2: i32 = v + w + q + make(n) + (r as i32) + (g * 2.0) as i32 + s;
    if t {
        r2 = r2 + 100;
    }
    r2
}
