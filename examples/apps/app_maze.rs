// T2-App: Gitter-Maze mit Waenden, BFS-Distanzen und kuerzestem Pfad.
// Das Gitter ist flach als Vec<i32> gespeichert (1 = Wand, 0 = frei).
fn idx(x: i32, y: i32, size: i32) -> i32 {
    y * size + x
}

fn build_grid(n: i32, size: i32) -> Vec<i32> {
    let base: i32 = if n < 0 { -n } else { n };
    let mut grid: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < size * size {
        grid.push(0);
        i += 1;
    }
    let mut y: i32 = 0;
    while y < size {
        let mut x: i32 = 0;
        while x < size {
            let pos: i32 = idx(x, y, size);
            let wall: i32 = (x * 3 + y * 5 + base) % 7;
            if pos != 0 && pos != size * size - 1 && wall == 0 {
                grid[pos as usize] = 1;
            }
            x += 1;
        }
        y += 1;
    }
    grid
}

fn bfs(grid: &Vec<i32>, size: i32) -> Vec<i32> {
    let mut dist: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < size * size {
        dist.push(-1);
        i += 1;
    }
    let mut queue: Vec<i32> = Vec::new();
    let mut head: i32 = 0;
    dist[0] = 0;
    queue.push(0);
    while head < queue.len() as i32 {
        let pos: i32 = queue[head as usize];
        head += 1;
        let x: i32 = pos % size;
        let y: i32 = pos / size;
        let d: i32 = dist[pos as usize];
        let mut k: i32 = 0;
        while k < 4 {
            let mut nx: i32 = x;
            let mut ny: i32 = y;
            if k == 0 {
                nx = x + 1;
            } else if k == 1 {
                nx = x - 1;
            } else if k == 2 {
                ny = y + 1;
            } else {
                ny = y - 1;
            }
            if nx >= 0 && nx < size && ny >= 0 && ny < size {
                let np: i32 = idx(nx, ny, size);
                if grid[np as usize] == 0 && dist[np as usize] < 0 {
                    dist[np as usize] = d + 1;
                    queue.push(np);
                }
            }
            k += 1;
        }
    }
    dist
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let size: i32 = 4 + base % 3;
    let grid: Vec<i32> = build_grid(n, size);
    let dist: Vec<i32> = bfs(&grid, size);
    let mut walls: i32 = 0;
    let mut reachable: i32 = 0;
    let mut dist_sum: i32 = 0;
    let mut max_dist: i32 = 0;
    let mut i: i32 = 0;
    while i < size * size {
        if grid[i as usize] == 1 {
            walls += 1;
        }
        let d: i32 = dist[i as usize];
        if d >= 0 {
            reachable += 1;
            dist_sum += d;
            if d > max_dist {
                max_dist = d;
            }
        }
        i += 1;
    }
    let exit: i32 = dist[(size * size - 1) as usize];
    let shortest: i32 = if exit < 0 { -1 } else { exit };
    let mut frontier: i32 = 0;
    let mut y: i32 = 0;
    while y < size {
        let mut x: i32 = 0;
        while x < size {
            let p: i32 = idx(x, y, size);
            let d: i32 = dist[p as usize];
            if d == max_dist && d > 0 {
                frontier += 1;
            }
            x += 1;
        }
        y += 1;
    }
    size * 100000
        + reachable * 1000
        + walls * 100
        + dist_sum * 7
        + max_dist * 11
        + shortest * 13
        + frontier * 17
        + base % 5
        + n
}

#[no_mangle]
pub extern "C" fn test_maze() -> i32 {
    if run(5) == 632847 { 0 } else { 1 }
}
