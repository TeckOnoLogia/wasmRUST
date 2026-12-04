// T2-App: Sudoku-Gitter erzeugen, validieren und Kandidaten zaehlen.
// Das Gitter ist flach als Vec<i32> (81 Zellen, 0 = leer) gespeichert.
fn cell(r: i32, c: i32) -> i32 {
    r * 9 + c
}

fn make_grid(base: i32) -> Vec<i32> {
    let mut grid: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < 81 {
        grid.push(0);
        i += 1;
    }
    let mut r: i32 = 0;
    while r < 9 {
        let mut c: i32 = 0;
        while c < 9 {
            let digit: i32 = (r * 3 + r / 3 + c + base) % 9 + 1;
            grid[cell(r, c) as usize] = digit;
            c += 1;
        }
        r += 1;
    }
    let mut k: i32 = 0;
    while k < 81 {
        if (k * 7 + base) % 13 == 0 {
            grid[k as usize] = 0;
        }
        k += 1;
    }
    grid
}

fn digits_ok(vals: &Vec<i32>) -> bool {
    let mut seen: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < 10 {
        seen.push(0);
        i += 1;
    }
    for v in vals.iter() {
        let d: i32 = *v;
        if d > 0 {
            if d < 1 || d > 9 {
                return false;
            }
            seen[d as usize] += 1;
            if seen[d as usize] > 1 {
                return false;
            }
        }
    }
    true
}

fn row_ok(grid: &Vec<i32>, r: i32) -> bool {
    let mut vals: Vec<i32> = Vec::new();
    let mut c: i32 = 0;
    while c < 9 {
        vals.push(grid[cell(r, c) as usize]);
        c += 1;
    }
    digits_ok(&vals)
}

fn col_ok(grid: &Vec<i32>, c: i32) -> bool {
    let mut vals: Vec<i32> = Vec::new();
    let mut r: i32 = 0;
    while r < 9 {
        vals.push(grid[cell(r, c) as usize]);
        r += 1;
    }
    digits_ok(&vals)
}

fn box_ok(grid: &Vec<i32>, b: i32) -> bool {
    let mut vals: Vec<i32> = Vec::new();
    let br: i32 = (b / 3) * 3;
    let bc: i32 = (b % 3) * 3;
    let mut r: i32 = 0;
    while r < 3 {
        let mut c: i32 = 0;
        while c < 3 {
            vals.push(grid[cell(br + r, bc + c) as usize]);
            c += 1;
        }
        r += 1;
    }
    digits_ok(&vals)
}

fn row_has(grid: &Vec<i32>, r: i32, d: i32) -> bool {
    let mut c: i32 = 0;
    while c < 9 {
        if grid[cell(r, c) as usize] == d {
            return true;
        }
        c += 1;
    }
    false
}

fn col_has(grid: &Vec<i32>, c: i32, d: i32) -> bool {
    let mut r: i32 = 0;
    while r < 9 {
        if grid[cell(r, c) as usize] == d {
            return true;
        }
        r += 1;
    }
    false
}

fn box_has(grid: &Vec<i32>, r: i32, c: i32, d: i32) -> bool {
    let br: i32 = (r / 3) * 3;
    let bc: i32 = (c / 3) * 3;
    let mut rr: i32 = 0;
    while rr < 3 {
        let mut cc: i32 = 0;
        while cc < 3 {
            if grid[cell(br + rr, bc + cc) as usize] == d {
                return true;
            }
            cc += 1;
        }
        rr += 1;
    }
    false
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let grid: Vec<i32> = make_grid(base % 9);
    let mut filled: i32 = 0;
    let mut empty: i32 = 0;
    let mut digit_sum: i32 = 0;
    let mut candidates: i32 = 0;
    let mut i: i32 = 0;
    while i < 81 {
        let d: i32 = grid[i as usize];
        if d == 0 {
            empty += 1;
            let r: i32 = i / 9;
            let c: i32 = i % 9;
            let mut cand: i32 = 0;
            let mut v: i32 = 1;
            while v <= 9 {
                if !row_has(&grid, r, v) && !col_has(&grid, c, v) && !box_has(&grid, r, c, v) {
                    cand += 1;
                }
                v += 1;
            }
            candidates += cand;
        } else {
            filled += 1;
            digit_sum += d;
        }
        i += 1;
    }
    let mut row_good: i32 = 0;
    let mut col_good: i32 = 0;
    let mut box_good: i32 = 0;
    let mut row_sum: i32 = 0;
    let mut box_sum: i32 = 0;
    let mut r: i32 = 0;
    while r < 9 {
        let mut rs: i32 = 0;
        let mut c: i32 = 0;
        while c < 9 {
            rs += grid[cell(r, c) as usize];
            c += 1;
        }
        row_sum += rs;
        if row_ok(&grid, r) {
            row_good += 1;
        }
        r += 1;
    }
    let mut c: i32 = 0;
    while c < 9 {
        if col_ok(&grid, c) {
            col_good += 1;
        }
        c += 1;
    }
    let mut b: i32 = 0;
    while b < 9 {
        if box_ok(&grid, b) {
            box_good += 1;
        }
        let br: i32 = (b / 3) * 3;
        let bc: i32 = (b % 3) * 3;
        let mut rr: i32 = 0;
        while rr < 3 {
            let mut cc: i32 = 0;
            while cc < 3 {
                box_sum += grid[cell(br + rr, bc + cc) as usize];
                cc += 1;
            }
            rr += 1;
        }
        b += 1;
    }
    let mut sig: String = String::new();
    let mut sc: i32 = 0;
    while sc < 9 {
        let d: i32 = grid[sc as usize];
        if d == 0 {
            sig.push_str(".");
        } else {
            sig.push_str(&format!("{}", d));
        }
        sc += 1;
    }
    let valid: i32 = if row_good == 9 && col_good == 9 && box_good == 9 { 1 } else { 0 };
    filled * 1000000
        + empty * 100000
        + valid * 10000
        + candidates * 100
        + digit_sum * 7
        + row_sum * 3
        + box_sum * 5
        + row_good * 31
        + col_good * 37
        + box_good * 41
        + sig.len() as i32 * 11
        + n
}

#[no_mangle]
pub extern "C" fn test_sudoku() -> i32 {
    if run(5) == 75617040 { 0 } else { 1 }
}
