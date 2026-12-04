static mut A: i32 = 10;
static mut B: i64 = 3;
static mut C: f64 = 1.5;
static mut D: bool = false;
static mut F: f32 = 2.5;
const BASE: i32 = 7;
static mut E: i32 = BASE * 2;

fn bump(k: i32) -> i32 {
    unsafe {
        A = A + k;
    }
    unsafe { A }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe {
        A = 10;
        B = 3;
        C = 1.5;
        D = false;
        F = 2.5;
    }
    let mut r: i32 = 0;
    let a1: i32 = bump(n);
    if a1 == 10 + n {
        r = r + 1;
    }
    unsafe {
        B = B + 2;
        C = C * 2.0;
        D = !D;
        F = F * 2.0;
    }
    unsafe {
        if B == 5 {
            r = r + 2;
        }
        if C == 3.0 {
            r = r + 4;
        }
        if D {
            r = r + 8;
        }
        if F == 5.0 {
            r = r + 16;
        }
        if E == 14 {
            r = r + 32;
        }
        if A == 10 + n {
            r = r + 64;
        }
    }
    unsafe { r + (B as i32) * 100 + (C * 10.0) as i32 + A * 1000 + (F * 100.0) as i32 + n * 0 }
}
