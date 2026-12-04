// T2-App: Leaderboard mit Spielern, Spielen, Punktebuckets und Rangliste.
// Summen und Zaehler laufen ueber BTreeMap-Entry-Ketten; die Rangfolge wird
// aus den sortierten Spielersummen abgeleitet.
use std::collections::BTreeMap;

#[derive(Clone)]
struct Score {
    player: String,
    game: String,
    points: i32,
}

fn game_name(id: i32) -> String {
    if id == 0 {
        String::from("chess")
    } else if id == 1 {
        String::from("tetris")
    } else if id == 2 {
        String::from("pong")
    } else if id == 3 {
        String::from("racer")
    } else {
        String::from("go")
    }
}

fn bucket(points: i32) -> String {
    if points >= 100 {
        String::from("high")
    } else if points >= 50 {
        String::from("mid")
    } else {
        String::from("low")
    }
}

fn make_scores(base: i32) -> Vec<Score> {
    let count: i32 = 12 + base % 9;
    let mut out: Vec<Score> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let player: String = format!("p{}", (i * 3 + base) % 7);
        let game: String = game_name((i * 2 + base) % 5);
        let points: i32 = (i * 37 + base * 23) % 130;
        out.push(Score {
            player: player,
            game: game,
            points: points,
        });
        i += 1;
    }
    out
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let scores: Vec<Score> = make_scores(base);
    let mut totals: BTreeMap<String, i32> = BTreeMap::new();
    let mut plays: BTreeMap<String, i32> = BTreeMap::new();
    let mut high_games: BTreeMap<String, i32> = BTreeMap::new();
    let mut buckets: BTreeMap<String, i32> = BTreeMap::new();
    let mut total_points: i32 = 0;
    let mut high_scores: i32 = 0;
    let mut perfect: i32 = 0;
    let mut low_scores: i32 = 0;
    let mut i: i32 = 0;
    while i < scores.len() as i32 {
        let s: Score = scores[i as usize].clone();
        let p: String = s.player.clone();
        let g: String = s.game.clone();
        totals.entry(p.clone()).and_modify(|v| { *v += s.points; }).or_insert(s.points);
        let mut play_count = plays.entry(p.clone()).or_insert(0);
        *play_count += 1;
        if s.points >= 100 {
            let mut hg = high_games.entry(p.clone()).or_insert(0);
            *hg += 1;
            high_scores += 1;
        }
        if s.points >= 120 {
            perfect += 1;
        }
        if s.points < 20 {
            low_scores += 1;
        }
        let b: String = bucket(s.points);
        let mut bucket_count = buckets.entry(b.clone()).or_insert(0);
        *bucket_count += 1;
        total_points += s.points;
        i += 1;
    }
    let players: i32 = totals.len() as i32;
    let rounds: i32 = scores.len() as i32;
    let avg_player: i32 = total_points / players;
    let mut max_total: i32 = -1;
    let mut min_total: i32 = 1000000000;
    let mut top_count: i32 = 0;
    let mut max_plays: i32 = 0;
    let mut player_chars: i32 = 0;
    let mut weighted: i32 = 0;
    let mut top_name: String = String::new();
    for (k, v) in &totals {
        if *v > max_total {
            max_total = *v;
            top_name = k.clone();
        }
        if *v < min_total {
            min_total = *v;
        }
        player_chars += k.len() as i32 * *v;
        weighted += *v * (k.len() as i32 + 1);
        if let Some(pc) = plays.get(k) {
            if *pc > max_plays {
                max_plays = *pc;
            }
        }
    }
    for (k, v) in &totals {
        if *v == max_total {
            top_count += 1;
        }
    }
    let mut second_total: i32 = -1;
    for (k, v) in &totals {
        if *v < max_total && *v > second_total {
            second_total = *v;
        }
    }
    let mut third_total: i32 = -1;
    for (k, v) in &totals {
        if *v < second_total && *v > third_total {
            third_total = *v;
        }
    }
    let leader_len: i32 = top_name.len() as i32;
    let spread: i32 = max_total - min_total;
    let mut bucket_score: i32 = 0;
    let mut bucket_chars: i32 = 0;
    for (k, v) in &buckets {
        bucket_chars += k.len() as i32 * *v;
        if k.as_str() == "high" {
            bucket_score += *v * 3;
        } else if k.as_str() == "mid" {
            bucket_score += *v * 2;
        } else {
            bucket_score += *v;
        }
    }
    let mut high_players: i32 = 0;
    let mut high_total: i32 = 0;
    for (k, v) in &high_games {
        high_players += 1;
        high_total += *v * (k.len() as i32 + 1);
    }
    rounds * 1000000
        + total_points * 1000
        + players * 10000
        + avg_player * 37
        + max_total * 29
        + min_total * 23
        + spread * 19
        + top_count * 101
        + second_total * 53
        + third_total * 47
        + max_plays * 43
        + leader_len * 41
        + player_chars * 13
        + weighted * 7
        + bucket_score * 17
        + bucket_chars * 11
        + high_scores * 61
        + perfect * 59
        + low_scores * 31
        + high_players * 5
        + high_total * 3
        + n
}

#[no_mangle]
pub extern "C" fn test_leaderboard() -> i32 {
    let a: String = game_name(1);
    if a != "tetris" {
        return 1;
    }
    let b: String = bucket(100);
    if b != "high" {
        return 2;
    }
    let c: String = bucket(49);
    if c != "low" {
        return 3;
    }
    if run(5) == 18166055 {
        0
    } else {
        1
    }
}
