static BONUS: i32 = 5;
static SCALE: i32 = 3;
pub static LIMIT: i64 = 40;

const OFF: i32 = 2;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = n * SCALE + BONUS;
    if r > 10 {
        r = r + OFF;
    }
    if (LIMIT as i32) > 30 { r = r + 1; }
    r
}
