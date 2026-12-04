struct Counter {
    i: i32,
}

impl Iterator for Counter {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        if self.i < 3 {
            self.i += 1;
            Some(self.i)
        } else {
            None
        }
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut c = Counter { i: 0 };
    let mut s: i32 = 0;
    if let Some(v) = c.next() {
        s += v;
    }
    let mut c2 = Counter { i: 0 };
    for v in c2 {
        s += v * 10;
    }
    s + n * 0
}
