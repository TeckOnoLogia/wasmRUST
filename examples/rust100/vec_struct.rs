struct Item {
    id: i32,
    qty: i32,
}

fn total(items: Vec<Item>) -> i32 {
    let mut s: i32 = 0;
    let mut i: usize = 0;
    while i < items.len() {
        s += items[i].id * items[i].qty;
        i += 1;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<Item> = Vec::new();
    let mut i: i32 = 0;
    while i < n {
        v.push(Item { id: i + 1, qty: (i % 3) + 1 });
        i += 1;
    }
    total(v)
}
