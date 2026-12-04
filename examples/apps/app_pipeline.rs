// T2-App: Event-Pipeline mit Parsing, Validierung, Filter, Scoring und
// Aggregation je Aktion. Fehlerzeilen werden gezaehlt, nicht verworfen stumm.
#[derive(Clone)]
struct Event {
    ts: i32,
    level: String,
    user: String,
    action: String,
    value: i32,
}

fn parse_i32(s: &String, def: i32) -> i32 {
    if s.len() == 0 {
        return def;
    }
    let mut v: i32 = 0;
    let mut neg: bool = false;
    let mut first: bool = true;
    let mut ok: bool = true;
    for ch in s.chars() {
        let c: i32 = ch as i32;
        if first && c == 45 {
            neg = true;
            first = false;
        } else if c >= 48 && c <= 57 {
            v = v * 10 + (c - 48);
            first = false;
        } else {
            ok = false;
        }
    }
    if ok {
        if neg {
            -v
        } else {
            v
        }
    } else {
        def
    }
}

fn level_weight(level: &String) -> i32 {
    if level.as_str() == "info" {
        1
    } else if level.as_str() == "warn" {
        2
    } else if level.as_str() == "error" {
        3
    } else {
        0
    }
}

fn make_raw(base: i32) -> String {
    let mut raw: String = String::new();
    raw.push_str("100|info|alice|login|3\n");
    raw.push_str("101|warn|bob|retry|7\n");
    raw.push_str("102|error|carol|fail|11\n");
    raw.push_str("103|debug|dave|trace|5\n");
    raw.push_str("104|info|erin|search|9\n");
    raw.push_str("105|warn|frank|retry|4\n");
    if base % 2 == 0 {
        raw.push_str("106|error|grace|fail|13\n");
    }
    if base % 3 == 0 {
        raw.push_str("107|info|heidi|login|2\n");
    }
    if base % 4 == 0 {
        raw.push_str("bad-line\n");
    }
    if base % 5 == 0 {
        raw.push_str("108|info|ivan|pay|xx\n");
    }
    if base % 7 == 0 {
        raw.push_str("109|fatal|judy|crash|6\n");
    }
    raw
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let raw: String = make_raw(base);
    let threshold: i32 = 2 + base % 6;
    let mut events: Vec<Event> = Vec::new();
    let mut malformed: i32 = 0;
    let mut bad_value: i32 = 0;
    let mut bad_level: i32 = 0;
    for line in raw.lines() {
        let t: String = line.trim().to_string();
        if t.len() > 0 {
            let mut parts: Vec<String> = Vec::new();
            for p in t.split('|') {
                parts.push(p.trim().to_string());
            }
            if parts.len() == 5 {
                let ts: i32 = parse_i32(&parts[0], -1);
                let level: String = parts[1].clone();
                let user: String = parts[2].clone();
                let action: String = parts[3].clone();
                let value: i32 = parse_i32(&parts[4], -1);
                if ts < 0 || value < 0 {
                    bad_value += 1;
                } else if level_weight(&level) == 0 {
                    bad_level += 1;
                } else {
                    events.push(Event {
                        ts: ts,
                        level: level,
                        user: user,
                        action: action,
                        value: value,
                    });
                }
            } else {
                malformed += 1;
            }
        }
    }
    let parsed: i32 = events.len() as i32;
    let mut accepted: i32 = 0;
    let mut skipped_debug: i32 = 0;
    let mut skipped_low: i32 = 0;
    let mut score_sum: i32 = 0;
    let mut max_score: i32 = 0;
    let mut user_chars: i32 = 0;
    let mut actions: Vec<String> = Vec::new();
    let mut counts: Vec<i32> = Vec::new();
    let mut action_scores: Vec<i32> = Vec::new();
    let mut i: i32 = 0;
    while i < events.len() as i32 {
        let e: Event = events[i as usize].clone();
        user_chars += e.user.len() as i32;
        if e.level.as_str() == "debug" {
            skipped_debug += 1;
        } else if e.value < threshold {
            skipped_low += 1;
        } else {
            accepted += 1;
            let score: i32 = e.value * level_weight(&e.level) + e.user.len() as i32 + e.action.len() as i32;
            score_sum += score;
            if score > max_score {
                max_score = score;
            }
            let mut idx: i32 = -1;
            let mut a: i32 = 0;
            while a < actions.len() as i32 {
                if actions[a as usize].as_str() == e.action.as_str() {
                    idx = a;
                }
                a += 1;
            }
            if idx < 0 {
                actions.push(e.action.clone());
                counts.push(1);
                action_scores.push(score);
            } else {
                counts[idx as usize] += 1;
                action_scores[idx as usize] += score;
            }
        }
        i += 1;
    }
    let mut action_chars: i32 = 0;
    let mut top_count: i32 = 0;
    let mut a: i32 = 0;
    while a < actions.len() as i32 {
        action_chars += actions[a as usize].len() as i32 * counts[a as usize];
        if counts[a as usize] > top_count {
            top_count = counts[a as usize];
        }
        a += 1;
    }
    let avg_score: i32 = if accepted > 0 { score_sum / accepted } else { 0 };
    parsed * 1000000
        + accepted * 100000
        + skipped_low * 10000
        + malformed * 1000
        + bad_value * 100
        + bad_level * 37
        + score_sum * 3
        + max_score * 7
        + avg_score * 11
        + actions.len() as i32 * 13
        + action_chars * 17
        + top_count * 19
        + user_chars * 23
        + skipped_debug * 29
        + threshold * 31
        + n
}

#[no_mangle]
pub extern "C" fn test_pipeline() -> i32 {
    if run(5) == 5322018 { 0 } else { 1 }
}
