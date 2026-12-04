use std::ops::Index;

struct Grid {
    data: Vec<i32>,
}

impl Index<usize> for Grid {
    type Output = i32;

    fn index(&self, i: usize) -> &i32 {
        &self.data[i]
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut g = Grid { data: Vec::new() };
    g.data.push(10);
    g.data.push(20);
    g.data.push(30);
    g[0] + g[2] * 2 + n * 0
}
