struct Item {
    id: i32,
    qty: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<Item> = Vec::new();
    v.push(Item { id: 2, qty: 5 });
    v.push(Item { id: 1, qty: 3 });
    v.push(Item { id: 3, qty: 4 });
    let mut total: i32 = 0;
    for it in v.iter() {
        if it.qty > 3 {
            total = total + it.id * it.qty;
        }
    }
    let mut ids: Vec<i32> = Vec::new();
    for it in v.iter() {
        ids.push(it.id);
    }
    ids.sort_by(|a, b| a.cmp(b));
    ids.dedup();
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if total == 22 { r = r + bit; } bit = bit * 2;
    if ids.len() == 3 && ids[0] == 1 && ids[2] == 3 { r = r + bit; } bit = bit * 2;
    let mut counts: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < n {
        counts.push(i * i);
        i = i + 1;
    }
    counts.retain(|x| *x % 2 == 0);
    let mut sq: i32 = 0;
    for c in counts.iter().take(2) {
        sq = sq + c;
    }
    if sq == 20 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
