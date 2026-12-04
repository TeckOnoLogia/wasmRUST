// ziel: INT_MIN/-1, INT_MIN % -1 und Division durch Null trappen wie rustc
// args: 7,8,9
fn div_min(m: i32) -> i32 { m / -1 }
fn rem_min(m: i32) -> i32 { m % -1 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    if n == 7 {
        return div_min(i32::MIN);
    }
    if n == 8 {
        return rem_min(i32::MIN);
    }
    if n == 9 {
        let z: i32 = n - 9;
        return 10 / z;
    }
    n / 2
}
