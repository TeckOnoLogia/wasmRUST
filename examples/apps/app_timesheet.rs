// T2-App: Timesheet mit Minuten je Tag/Projekt, Rundung auf Viertelstunden,
// Ueberstunden, Projekt-Summen und Tages-Maximum.
#[derive(Clone)]
struct Entry {
    day: i32,
    project: String,
    minutes: i32,
}

fn project_name(id: i32) -> String {
    if id == 0 {
        String::from("alpha")
    } else if id == 1 {
        String::from("beta")
    } else if id == 2 {
        String::from("gamma")
    } else {
        String::from("idle")
    }
}

fn round15(m: i32) -> i32 {
    ((m + 7) / 15) * 15
}

fn make_entries(base: i32) -> Vec<Entry> {
    let count: i32 = 9 + base % 7;
    let mut rows: Vec<Entry> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let day: i32 = (i * 2 + base) % 7;
        let project: String = project_name((i + base) % 4);
        let minutes: i32 = 35 + (i * 47 + base * 13) % 200;
        rows.push(Entry {
            day: day,
            project: project,
            minutes: minutes,
        });
        i += 1;
    }
    rows
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let rows: Vec<Entry> = make_entries(base);
    let mut proj: Vec<String> = Vec::new();
    let mut raw_sum: Vec<i32> = Vec::new();
    let mut rounded_sum: Vec<i32> = Vec::new();
    let mut entry_count: Vec<i32> = Vec::new();
    let mut day_sum: Vec<i32> = Vec::new();
    let mut d: i32 = 0;
    while d < 7 {
        day_sum.push(0);
        d += 1;
    }
    let mut total_raw: i32 = 0;
    let mut total_rounded: i32 = 0;
    let mut i: i32 = 0;
    while i < rows.len() as i32 {
        let e: Entry = rows[i as usize].clone();
        let r: i32 = round15(e.minutes);
        total_raw += e.minutes;
        total_rounded += r;
        day_sum[e.day as usize] += r;
        let mut idx: i32 = -1;
        let mut p: i32 = 0;
        while p < proj.len() as i32 {
            if proj[p as usize].as_str() == e.project.as_str() {
                idx = p;
            }
            p += 1;
        }
        if idx < 0 {
            proj.push(e.project.clone());
            raw_sum.push(e.minutes);
            rounded_sum.push(r);
            entry_count.push(1);
        } else {
            raw_sum[idx as usize] += e.minutes;
            rounded_sum[idx as usize] += r;
            entry_count[idx as usize] += 1;
        }
        i += 1;
    }
    let mut overtime: i32 = 0;
    let mut max_day: i32 = 0;
    let mut busy_days: i32 = 0;
    let mut short_days: i32 = 0;
    d = 0;
    while d < 7 {
        let s: i32 = day_sum[d as usize];
        if s > 480 {
            overtime += s - 480;
        }
        if s > max_day {
            max_day = s;
        }
        if s > 0 {
            busy_days += 1;
        }
        if s > 0 && s < 240 {
            short_days += 1;
        }
        d += 1;
    }
    let mut proj_chars: i32 = 0;
    let mut proj_mix: i32 = 0;
    let mut max_proj: i32 = 0;
    let mut p: i32 = 0;
    while p < proj.len() as i32 {
        proj_chars += proj[p as usize].len() as i32 * entry_count[p as usize];
        proj_mix += rounded_sum[p as usize] * 3 + entry_count[p as usize] * 11;
        if rounded_sum[p as usize] > max_proj {
            max_proj = rounded_sum[p as usize];
        }
        p += 1;
    }
    let delta: i32 = total_rounded - total_raw;
    let avg_day: i32 = total_rounded / 7;
    let avg_entry: i32 = total_rounded / rows.len() as i32;
    let hours: i32 = total_rounded / 60;
    rows.len() as i32 * 1000000
        + total_rounded * 100
        + total_raw * 10
        + delta * 53
        + overtime * 37
        + max_day * 19
        + busy_days * 29
        + short_days * 31
        + proj.len() as i32 * 17
        + proj_chars * 13
        + proj_mix
        + max_proj * 7
        + avg_day * 41
        + avg_entry * 43
        + hours * 47
        + n
}

#[no_mangle]
pub extern "C" fn test_timesheet() -> i32 {
    if round15(7) != 0 {
        return 1;
    }
    if round15(8) != 15 {
        return 2;
    }
    if round15(22) != 15 {
        return 3;
    }
    if round15(23) != 30 {
        return 4;
    }
    if run(5) == 14238839 {
        0
    } else {
        1
    }
}
