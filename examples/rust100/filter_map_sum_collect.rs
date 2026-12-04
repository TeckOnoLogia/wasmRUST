struct P {
    x: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let v: Vec<i32> = vec![1, 2, 3, 4];
    let t1: i32 = v.iter().filter(|x| **x > 1).map(|x| *x * 2).sum();
    if t1 == 18 {
        r += bit;
    }
    bit = bit * 2;
    let t2: i32 = v.iter().filter(|x| **x > 9).map(|x| *x * 2).sum();
    if t2 == 0 {
        r += bit;
    }
    bit = bit * 2;
    let t3: i32 = v.iter().filter(|x| **x > 0).map(|x| *x + 1).sum();
    if t3 == 14 {
        r += bit;
    }
    bit = bit * 2;
    let t4: i64 = v.iter().filter(|x| **x > 2).map(|x| *x as i64 * 3).sum();
    if t4 == 21 {
        r += bit;
    }
    bit = bit * 2;
    let t5: f64 = v.iter().filter(|x| **x > 1).map(|x| *x as f64 * 1.5).sum();
    if t5 == 13.5 {
        r += bit;
    }
    bit = bit * 2;
    let w6: Vec<i32> = v.iter().filter(|x| **x > 1).map(|x| *x * 2).collect();
    if w6.len() == 3 && w6[0] == 4 && w6[1] == 6 && w6[2] == 8 {
        r += bit;
    }
    bit = bit * 2;
    let w7: Vec<i32> = v.iter().filter(|x| **x > 9).map(|x| *x * 2).collect();
    if w7.len() == 0 {
        r += bit;
    }
    bit = bit * 2;
    let mut ws: Vec<String> = Vec::new();
    ws.push(String::from("a"));
    ws.push(String::from("bb"));
    ws.push(String::from("ccc"));
    let w8: Vec<String> = ws.iter().filter(|q| q.len() > 1).map(|q| q.to_string()).collect();
    if w8.len() == 2 && w8[0] == "bb" && w8[1] == "ccc" {
        r += bit;
    }
    bit = bit * 2;
    let t9: i32 = ws.iter().filter(|q| q.len() > 1).map(|q| q.len() as i32).sum();
    if t9 == 5 {
        r += bit;
    }
    bit = bit * 2;
    let w10: Vec<bool> = v.iter().filter(|x| **x > 1).map(|x| *x % 2 == 0).collect();
    if w10.len() == 3 && w10[0] && !w10[1] && w10[2] {
        r += bit;
    }
    bit = bit * 2;
    let mut ps: Vec<P> = Vec::new();
    ps.push(P { x: 1 });
    ps.push(P { x: 2 });
    ps.push(P { x: 3 });
    let t11: i32 = ps.iter().filter(|p| p.x > 1).map(|p| p.x * 10).sum();
    if t11 == 50 {
        r += bit;
    }
    bit = bit * 2;
    let w12: Vec<i32> = ps.iter().filter(|p| p.x > 1).map(|p| p.x * 10).collect();
    if w12.len() == 2 && w12[0] == 20 && w12[1] == 30 {
        r += bit;
    }
    bit = bit * 2;
    let e: Vec<i32> = Vec::new();
    let t13: i32 = e.iter().filter(|x| **x > 0).map(|x| *x * 2).sum();
    if t13 == 0 {
        r += bit;
    }
    r + n * 0
}
