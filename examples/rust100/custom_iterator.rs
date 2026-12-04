struct Counter {
    n: i32,
    max: i32,
}

impl Iterator for Counter {
    type Item = i32;
    fn next(&mut self) -> Option<Self::Item> {
        if self.n >= self.max {
            return None;
        }
        self.n = self.n + 1;
        Some(self.n)
    }
}

impl Counter {
    fn new(max: i32) -> Self {
        Counter { n: 0, max: max }
    }
}

struct Words {
    n: i32,
    last: i32,
}

impl Iterator for Words {
    type Item = String;
    fn next(&mut self) -> Option<Self::Item> {
        if self.n >= self.last {
            return None;
        }
        self.n = self.n + 1;
        let t: String = format!("w{}", self.n);
        Some(t)
    }
}

struct Ticks {
    n: i64,
    last: i64,
}

impl Iterator for Ticks {
    type Item = i64;
    fn next(&mut self) -> Option<Self::Item> {
        if self.n >= self.last {
            return None;
        }
        self.n = self.n + 1;
        Some(self.n)
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut c: Counter = Counter::new(n);
    let mut s: i32 = 0;
    for x in c {
        s = s + x;
    }

    let mut c2: Counter = Counter::new(10);
    let mut t: i32 = 0;
    for x in c2 {
        if x == 2 {
            continue;
        }
        if x > n {
            break;
        }
        t = t + x;
    }

    let mut w: Words = Words { n: 0, last: 3 };
    let mut u: i32 = 0;
    for x in w {
        u = u + x.len() as i32;
    }

    let last: i64 = (n % 5) as i64;
    let mut tk: Ticks = Ticks { n: 0, last: last };
    let mut v: i32 = 0;
    for x in tk {
        v = v + x as i32;
    }

    s * 1000000 + t * 10000 + u * 100 + v
}
