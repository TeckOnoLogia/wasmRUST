#[cfg(test)]
fn only_test() -> i32 {
    let x: i32 = "nope";
    x
}

#[cfg(unix)]
fn only_unix() -> i32 {
    77
}

#[cfg(not(target_arch = "wasm32"))]
fn not_wasm() -> i32 {
    88
}

#[cfg(feature = "extra")]
fn only_feature() -> i32 {
    99
}

#[cfg(target_arch = "wasm32")]
fn on_wasm() -> i32 {
    5
}

#[cfg(not(unix))]
fn not_unix() -> i32 {
    2
}

fn kept() -> i32 {
    3
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = kept() + on_wasm() + not_unix();
    if cfg!(target_arch = "wasm32") {
        r = r + 4;
    }
    r + n * 0
}
