fn some_of(k: i32) -> Option<i32> {
    Some(k)
}

macro_rules! iflet_plus {
    ($o:expr, $e:expr) => {
        if let Some(v) = $o {
            $e + v
        } else {
            0
        }
    };
}

macro_rules! match_plus {
    ($x:expr, $e:expr) => {
        match $x {
            Some(v) => $e + v,
            None => 0,
        }
    };
}

macro_rules! guard_pick {
    ($x:expr, $e:expr) => {
        match $x {
            Some(w) if w < $e => $e + w,
            _ => 0,
        }
    };
}

macro_rules! whilev_sum {
    ($out:ident, $q:ident, $e:expr) => {
        let mut acc: i32 = 0;
        while let Some(v) = $q.pop() {
            acc = acc + v + $e;
        }
        $out = acc
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: i32 = n + 5;
    let a: i32 = iflet_plus!(some_of(1), v);
    let b: i32 = match_plus!(some_of(2), v);
    let g: i32 = guard_pick!(some_of(3), v);
    let mut q: Vec<i32> = Vec::new();
    q.push(10);
    q.push(20);
    let mut c: i32 = 0;
    whilev_sum!(c, q, v);
    a * 1000000 + b * 10000 + g * 100 + c % 100
}
