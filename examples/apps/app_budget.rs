// T2-App: Budget je Kategorie mit Plan/Ist, Abweichungen, Ueberschreitungen
// und konsolidierter Kassenlage. Alle Betraege sind ganzzahlig (Euro).
#[derive(Clone)]
struct Line {
    cat: String,
    planned: i32,
    actual: i32,
}

fn cat_name(id: i32) -> String {
    if id == 0 {
        String::from("rent")
    } else if id == 1 {
        String::from("food")
    } else if id == 2 {
        String::from("misc")
    } else if id == 3 {
        String::from("fun")
    } else {
        String::from("travel")
    }
}

fn make_lines(base: i32) -> Vec<Line> {
    let count: i32 = 7 + base % 5;
    let mut lines: Vec<Line> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let cat: String = cat_name((i * 3 + base) % 5);
        let planned: i32 = 90 + (i * 37 + base * 11) % 160;
        let mut actual: i32 = planned + (i * 53 + base * 7) % 121 - 50;
        if actual < 0 {
            actual = 0;
        }
        lines.push(Line {
            cat: cat,
            planned: planned,
            actual: actual,
        });
        i += 1;
    }
    lines
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let lines: Vec<Line> = make_lines(base);
    let mut cats: Vec<String> = Vec::new();
    let mut plan_sum: Vec<i32> = Vec::new();
    let mut act_sum: Vec<i32> = Vec::new();
    let mut counts: Vec<i32> = Vec::new();
    let mut total_planned: i32 = 0;
    let mut total_actual: i32 = 0;
    let mut overs: i32 = 0;
    let mut unders: i32 = 0;
    let mut balanced: i32 = 0;
    let mut max_over: i32 = 0;
    let mut i: i32 = 0;
    while i < lines.len() as i32 {
        let l: Line = lines[i as usize].clone();
        total_planned += l.planned;
        total_actual += l.actual;
        let diff: i32 = l.actual - l.planned;
        if diff > 0 {
            overs += 1;
            if diff > max_over {
                max_over = diff;
            }
        } else if diff < 0 {
            unders += 1;
        } else {
            balanced += 1;
        }
        let mut idx: i32 = -1;
        let mut c: i32 = 0;
        while c < cats.len() as i32 {
            if cats[c as usize].as_str() == l.cat.as_str() {
                idx = c;
            }
            c += 1;
        }
        if idx < 0 {
            cats.push(l.cat.clone());
            plan_sum.push(l.planned);
            act_sum.push(l.actual);
            counts.push(1);
        } else {
            plan_sum[idx as usize] += l.planned;
            act_sum[idx as usize] += l.actual;
            counts[idx as usize] += 1;
        }
        i += 1;
    }
    let mut top_over: i32 = 0;
    let mut top_idx: i32 = -1;
    let mut cat_chars: i32 = 0;
    let mut plan_act_mix: i32 = 0;
    let mut c: i32 = 0;
    while c < cats.len() as i32 {
        let d: i32 = act_sum[c as usize] - plan_sum[c as usize];
        if d > top_over {
            top_over = d;
            top_idx = c;
        }
        cat_chars += cats[c as usize].len() as i32 * counts[c as usize];
        plan_act_mix += plan_sum[c as usize] * 3 + act_sum[c as usize] * 5 + counts[c as usize] * 7;
        c += 1;
    }
    let usage: i32 = if total_planned > 0 {
        total_actual * 100 / total_planned
    } else {
        0
    };
    let saving: i32 = total_planned - total_actual;
    let avg_line: i32 = total_actual / lines.len() as i32;
    let mut top_chars: i32 = 0;
    if top_idx >= 0 {
        top_chars = cats[top_idx as usize].len() as i32;
    }
    lines.len() as i32 * 1000000
        + total_actual * 1000
        + total_planned * 10
        + usage * 37
        + saving * 19
        + overs * 100
        + unders * 53
        + balanced * 29
        + max_over * 23
        + top_over * 31
        + cats.len() as i32 * 17
        + cat_chars * 13
        + plan_act_mix
        + avg_line * 41
        + top_chars * 43
        + n
}

#[no_mangle]
pub extern "C" fn test_budget() -> i32 {
    let a: String = cat_name(0);
    if a.len() != 4 {
        return 1;
    }
    let b: String = cat_name(4);
    if b != "travel" {
        return 2;
    }
    if run(5) == 8228620 {
        0
    } else {
        1
    }
}
