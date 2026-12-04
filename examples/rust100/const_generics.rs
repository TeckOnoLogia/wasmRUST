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

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut f: Fixed<4> = Fixed {
        data: [n, n + 1, n + 2, n + 3],
        count: 4,
    };
    let t: i32 = f.total();
    f.data[0] = n * 10;
    t + f.data[0] + f.data.len() as i32
}
