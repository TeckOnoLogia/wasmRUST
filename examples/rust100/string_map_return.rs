fn make(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(3);
    v
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = make(n);
    let w: Vec<String> = v
        .iter()
        .map(|x| {
            if *x > n {
                return format!("big{}", *x);
            }
            format!("v{}", *x)
        })
        .collect();
    let mut l: i32 = 0;
    for s in w.iter() {
        l = l * 10 + s.len() as i32;
    }
    let s2: String = if n > 0 {
        let t: String = format!("a{}", n);
        t
    } else {
        String::from("b")
    };
    l * 1000 + w.len() as i32 * 100 + s2.len() as i32
}
