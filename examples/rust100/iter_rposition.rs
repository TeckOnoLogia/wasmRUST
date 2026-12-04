#[derive(Clone, PartialEq)]
struct P {
    x: i32,
    y: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;

    let v: Vec<i32> = vec![1, 2, 3, 2, 4];
    if let Some(i) = v.iter().rposition(|x| *x == 2) {
        if i == 3 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(i) = v.iter().rposition(|x| *x == 1) {
        if i == 0 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(_i) = v.iter().rposition(|x| *x == 9) {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;

    let o: Option<usize> = v.iter().rposition(|x| *x == 3);
    if let Some(i) = o {
        if i == 2 {
            r += bit;
        }
    }
    bit = bit * 2;
    let o2 = v.iter().rposition(|x| *x == 4);
    if let Some(i) = o2 {
        if i == 4 {
            r += bit;
        }
    }
    bit = bit * 2;

    if v.iter().rposition(|x| *x == 4).unwrap_or(0) == 4 {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().rposition(|x| *x == 9).is_none() {
        r += bit;
    }
    bit = bit * 2;
    if v.iter().rposition(|x| *x == 4).is_some() {
        r += bit;
    }
    bit = bit * 2;

    let e: Vec<i32> = Vec::new();
    if let Some(_i) = e.iter().rposition(|x| *x == 1) {
        r += 100000;
    } else {
        r += bit;
    }
    bit = bit * 2;
    if e.iter().rposition(|x| *x == 1).unwrap_or(9) == 9 {
        r += bit;
    }
    bit = bit * 2;

    let s: Vec<String> = vec![
        String::from("aa"),
        String::from("bb"),
        String::from("aa"),
    ];
    if let Some(i) = s.iter().rposition(|q| q.as_str() == "aa") {
        if i == 2 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(i) = s.iter().rposition(|q| q.len() == 2) {
        if i == 2 {
            r += bit;
        }
    }
    bit = bit * 2;

    let mut p: Vec<P> = Vec::new();
    p.push(P { x: 1, y: 5 });
    p.push(P { x: 2, y: 6 });
    p.push(P { x: 1, y: 7 });
    p.push(P { x: 1, y: 8 });
    if let Some(i) = p.iter().rposition(|q| q.x == 1) {
        if i == 3 {
            r += bit;
        }
    }
    bit = bit * 2;
    if let Some(i) = p.iter().rposition(|q| q.y == 6) {
        if i == 1 {
            r += bit;
        }
    }
    bit = bit * 2;

    if let Some(i) = v.iter().position(|x| *x == 2) {
        if i == 1 {
            r += bit;
        }
    }

    r + n * 0
}
