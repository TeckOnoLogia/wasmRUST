struct Bag<T> {
    items: Vec<T>,
    first: Option<T>,
}

fn mk<T>(items: Vec<T>, x: T) -> Bag<T> {
    Bag { items: items, first: Some(x) }
}

impl<T: Copy> Bag<T> {
    fn first_of(self) -> T {
        self.items[0]
    }
}

impl<T> Bag<T> {
    fn has(self) -> bool {
        match self.first {
            Some(_) => true,
            None => false,
        }
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v1: Vec<i32> = Vec::new();
    v1.push(n * 2);
    v1.push(n + 1);
    let mut v2: Vec<i32> = Vec::new();
    v2.push(n * 2);
    v2.push(n + 1);
    let b1 = mk(v1, n * 10);
    let b2 = mk(v2, n * 10);
    let mut r: i32 = b1.first_of();
    if b2.has() {
        r = r + 100;
    }
    r
}
