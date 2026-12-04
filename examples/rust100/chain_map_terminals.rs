#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    a.push(3);
    let mut b: Vec<i32> = Vec::new();
    b.push(10);
    b.push(20);
    b.push(30);

    let s1: i32 = a.iter().chain(b.iter()).map(|x| *x * 2).sum();
    let s2: i32 = a.iter().chain(b.iter()).map(|x| *x + 1).take(2).sum();
    let s3: i32 = a.iter().chain(b.iter()).map(|x| *x + 1).skip(2).sum();
    let s4: i32 = a
        .iter()
        .chain(b.iter())
        .map(|x| {
            if *x > 10 {
                return 100;
            }
            *x
        })
        .sum();
    let cnt: i32 = a.iter().chain(b.iter()).map(|x| *x * 2).count() as i32;

    let w: Vec<i32> = a.iter().chain(b.iter()).map(|x| *x * 3).collect();
    let ws: Vec<String> = a
        .iter()
        .chain(b.iter())
        .map(|x| format!("v{}", *x))
        .collect();

    let mut wsum: i32 = 0;
    for x in w.iter() {
        wsum = wsum + x;
    }
    let mut sl: i32 = 0;
    for q in ws.iter() {
        sl = sl + q.len() as i32;
    }

    cnt * 1000000 + s1 * 10000 + s2 * 1000 + s3 * 10 + s4 + wsum * 100 + sl
}
