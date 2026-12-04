macro_rules! is_kind {
    ($v:expr, $p:pat) => {
        match $v {
            $p => true,
            _ => false,
        }
    };
}

macro_rules! run_block {
    ($b:block) => {
        $b
    };
}

macro_rules! do_stmt {
    ($s:stmt) => {
        $s
    };
}

macro_rules! pat_val {
    ($p:pat_param) => {
        11
    };
}

enum K {
    A,
    B(i32),
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let k: K = K::B(n);
    if is_kind!(k, K::B(_)) {
        r = r + 1;
    }
    let k2: K = K::A;
    if is_kind!(k2, K::A) {
        r = r + 2;
    }
    let x: i32 = run_block!({ n + 1 });
    r = r + x * 3;
    do_stmt!(r = r + 7);
    r + pat_val!(Some(3))
}
