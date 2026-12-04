struct Fixed<const N: usize> {
    data: [i32; N],
    count: i32,
}

impl Fixed<4> {
    fn total(&self) -> i32 {
        let mut s: i32 = 0;
        for x in self.data.iter() {
            s = s + *x;
        }
        s + self.count
    }
}

impl Fixed<8> {
    fn total(&self) -> i32 {
        let mut s: i32 = 0;
        for x in self.data.iter() {
            s = s + *x;
        }
        s * 2 + self.count
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: Fixed<4> = Fixed {
        data: [n, 1, 2, 3],
        count: 4,
    };
    let b: Fixed<8> = Fixed {
        data: [n, 1, 2, 3, 4, 5, 6, 7],
        count: 8,
    };
    a.total() + b.total() * 1000
}
