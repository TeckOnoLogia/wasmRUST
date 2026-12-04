// T2-App: Tic-Tac-Toe-Simulation plus begrenztes Minimax.
// Bretter sind flach als Vec<i32> (9 Zellen, 0 = frei, 1 = X, 2 = O).
fn line_win(b: &Vec<i32>, a: i32, c: i32, d: i32) -> i32 {
    if b[a as usize] != 0 && b[a as usize] == b[c as usize] && b[a as usize] == b[d as usize] {
        b[a as usize]
    } else {
        0
    }
}

fn winner(b: &Vec<i32>) -> i32 {
    let mut w: i32 = line_win(b, 0, 1, 2);
    if w == 0 {
        w = line_win(b, 3, 4, 5);
    }
    if w == 0 {
        w = line_win(b, 6, 7, 8);
    }
    if w == 0 {
        w = line_win(b, 0, 3, 6);
    }
    if w == 0 {
        w = line_win(b, 1, 4, 7);
    }
    if w == 0 {
        w = line_win(b, 2, 5, 8);
    }
    if w == 0 {
        w = line_win(b, 0, 4, 8);
    }
    if w == 0 {
        w = line_win(b, 2, 4, 6);
    }
    w
}

fn full(b: &Vec<i32>) -> bool {
    let mut i: i32 = 0;
    while i < 9 {
        if b[i as usize] == 0 {
            return false;
        }
        i += 1;
    }
    true
}

fn threat_line(b: &Vec<i32>, a: i32, c: i32, d: i32, player: i32) -> i32 {
    let mut own: i32 = 0;
    let mut empty: i32 = 0;
    let mut vals: Vec<i32> = Vec::new();
    vals.push(b[a as usize]);
    vals.push(b[c as usize]);
    vals.push(b[d as usize]);
    let mut i: i32 = 0;
    while i < 3 {
        if vals[i as usize] == player {
            own += 1;
        }
        if vals[i as usize] == 0 {
            empty += 1;
        }
        i += 1;
    }
    if own == 2 && empty == 1 {
        1
    } else {
        0
    }
}

fn threats(b: &Vec<i32>, player: i32) -> i32 {
    threat_line(b, 0, 1, 2, player)
        + threat_line(b, 3, 4, 5, player)
        + threat_line(b, 6, 7, 8, player)
        + threat_line(b, 0, 3, 6, player)
        + threat_line(b, 1, 4, 7, player)
        + threat_line(b, 2, 5, 8, player)
        + threat_line(b, 0, 4, 8, player)
        + threat_line(b, 2, 4, 6, player)
}

fn minimax(b: &mut Vec<i32>, player: i32, depth: i32, nodes: &mut i32) -> i32 {
    *nodes += 1;
    let w: i32 = winner(b);
    if w == 1 {
        return 10 - depth;
    }
    if w == 2 {
        return depth - 10;
    }
    if full(b) {
        return 0;
    }
    if depth == 0 {
        return threats(b, 1) - threats(b, 2);
    }
    let mut best: i32 = if player == 1 { -1000 } else { 1000 };
    let mut i: i32 = 0;
    while i < 9 {
        if b[i as usize] == 0 {
            b[i as usize] = player;
            let v: i32 = minimax(b, 3 - player, depth - 1, nodes);
            b[i as usize] = 0;
            if player == 1 {
                if v > best {
                    best = v;
                }
            } else {
                if v < best {
                    best = v;
                }
            }
        }
        i += 1;
    }
    best
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let games: i32 = 5;
    let mut x_wins: i32 = 0;
    let mut o_wins: i32 = 0;
    let mut draws: i32 = 0;
    let mut moves_total: i32 = 0;
    let mut fork_sum: i32 = 0;
    let mut g: i32 = 0;
    while g < games {
        let mut board: Vec<i32> = Vec::new();
        let mut z: i32 = 0;
        while z < 9 {
            board.push(0);
            z += 1;
        }
        let mut player: i32 = 1;
        let mut moves: i32 = 0;
        let start: i32 = (g * 5 + base * 3) % 9;
        while moves < 9 {
            let mut pos: i32 = -1;
            let mut k: i32 = 0;
            while k < 9 {
                let cand: i32 = (start + k * 4 + moves * 2) % 9;
                if board[cand as usize] == 0 {
                    pos = cand;
                    break;
                }
                k += 1;
            }
            if pos < 0 {
                break;
            }
            board[pos as usize] = player;
            moves += 1;
            let w: i32 = winner(&board);
            if w == 1 {
                x_wins += 1;
                break;
            }
            if w == 2 {
                o_wins += 1;
                break;
            }
            player = 3 - player;
        }
        if winner(&board) == 0 {
            draws += 1;
        }
        moves_total += moves;
        fork_sum += threats(&board, 1) * 3 + threats(&board, 2);
        g += 1;
    }
    let mut mb: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < 9 {
        mb.push(0);
        i += 1;
    }
    mb[0] = 1;
    mb[4] = 2;
    mb[8] = 1;
    mb[2] = 2;
    let mut nodes: i32 = 0;
    let score: i32 = minimax(&mut mb, 1, 4, &mut nodes);
    let mut occupied: i32 = 0;
    i = 0;
    while i < 9 {
        if mb[i as usize] != 0 {
            occupied += 1;
        }
        i += 1;
    }
    x_wins * 1000000
        + o_wins * 100000
        + draws * 10000
        + moves_total * 100
        + fork_sum * 7
        + (score + 20) * 3
        + nodes
        + occupied * 11
        + base % 5
        + n
}

#[no_mangle]
pub extern "C" fn test_game() -> i32 {
    if run(5) == 2214382 { 0 } else { 1 }
}
