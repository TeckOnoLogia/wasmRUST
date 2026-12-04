use std::fmt::Display;
use std::ops::{Deref, DerefMut, Index, IndexMut};

struct Grid {
    data: Vec<i32>,
    n: i32,
}

impl Grid {
    const SCALE: i32 = 3;

    fn new(n: i32) -> Grid {
        Grid {
            data: Vec::new(),
            n: n,
        }
    }

    fn fill(&mut self) {
        let mut i: i32 = 0;
        while i < self.n {
            self.data.push(i * 2);
            i += 1;
        }
    }

    fn total(&self) -> i32 {
        let mut s: i32 = 0;
        for v in self.data.iter() {
            s += *v;
        }
        s
    }
}

impl Index<usize> for Grid {
    type Output = i32;

    fn index(&self, i: usize) -> &i32 {
        &self.data[i]
    }
}

impl IndexMut<usize> for Grid {
    fn index_mut(&mut self, i: usize) -> &mut i32 {
        &mut self.data[i]
    }
}

struct Wrap {
    v: i32,
}

impl Deref for Wrap {
    type Target = i32;

    fn deref(&self) -> &i32 {
        &self.v
    }
}

impl DerefMut for Wrap {
    fn deref_mut(&mut self) -> &mut i32 {
        &mut self.v
    }
}

fn label(x: i32) -> impl Display {
    x * 3
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut g = Grid::new(4);
    g.fill();
    g[1] = g[1] + 5;
    let mut w = Wrap { v: 7 };
    *w += Grid::SCALE;
    let mut score: i32 = g.total() + g[2] * 2 + *w;
    let s: String = format!("{}", label(Grid::SCALE));
    if s == "9" {
        score += 100;
    }
    score + n
}
