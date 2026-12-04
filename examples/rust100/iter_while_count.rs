#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let v: Vec<i32> = vec![1, 2, 3, 4, 0];

    if v.iter().take_while(|x| **x < 3).count() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().skip_while(|x| **x < 3).count() == 3 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().take_while(|x| **x < 100).count() == 5 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().take_while(|x| **x < 0).count() == 0 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().skip_while(|x| **x < 100).count() == 0 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().skip_while(|x| **x < 0).count() == 5 {
        r += bit;
    }
    bit = bit * 2;

    let e: Vec<i32> = Vec::new();
    if e.iter().take_while(|x| **x < 3).count() == 0 {
        r += bit;
    }
    bit = bit * 2;
    if e.iter().skip_while(|x| **x < 3).count() == 0 {
        r += bit;
    }
    bit = bit * 2;

    let lim: i32 = 2 + n * 0;
    if v.iter().take_while(|x| **x < lim).count() == 1 {
        r += bit;
    }
    bit = bit * 2;

    let s: Vec<String> = vec![
        String::from("aa"),
        String::from("bb"),
        String::from("stop"),
        String::from("cc"),
    ];
    if s.iter().take_while(|q| q.as_str() != "stop").count() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if s.iter().skip_while(|q| q.as_str() != "stop").count() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if s.iter().take_while(|q| q.len() == 2).count() == 2 {
        r += bit;
    }
    bit = bit * 2;
    if s.iter().skip_while(|q| q.len() == 2).count() == 2 {
        r += bit;
    }
    bit = bit * 2;

    let first: Vec<String> = vec![String::from("stop"), String::from("aa")];
    if first.iter().take_while(|q| q.as_str() != "stop").count() == 0 {
        r += bit;
    }
    bit = bit * 2;
    if first.iter().skip_while(|q| q.as_str() != "stop").count() == 2 {
        r += bit;
    }

    let c: i32 = v.iter().take_while(|x| **x < 3).count() as i32;
    r += c * 100000;
    let d: i32 = v.iter().skip_while(|x| **x < 3).count() as i32;
    r += d * 1000000;

    r + n * 0
}
