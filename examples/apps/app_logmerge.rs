// T2-App: Zwei sortierte Log-Streams mischen, Level filtern und auswerten.
// Zeitstempel, Level, Textlaengen, Luecken und Level-Histogramm als Checksumme.
#[derive(Clone)]
struct LogEntry {
    ts: i32,
    level: i32,
    text: String,
}

fn make_entry(ts: i32, level: i32, tag: &str, id: i32) -> LogEntry {
    let text: String = format!("{}{}", tag, id);
    LogEntry {
        ts: ts,
        level: level,
        text: text,
    }
}

fn build_a(n: i32) -> Vec<LogEntry> {
    let base: i32 = if n < 0 { -n } else { n };
    let count: i32 = 4 + base % 4;
    let mut out: Vec<LogEntry> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let ts: i32 = i * 2 + base % 3;
        let level: i32 = (i + base) % 4;
        let entry: LogEntry = make_entry(ts, level, "a", i);
        out.push(entry);
        i += 1;
    }
    out
}

fn build_b(n: i32) -> Vec<LogEntry> {
    let base: i32 = if n < 0 { -n } else { n };
    let count: i32 = 3 + base % 5;
    let mut out: Vec<LogEntry> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let ts: i32 = i * 2 + 1 + base % 2;
        let level: i32 = (i * 3 + base) % 4;
        let entry: LogEntry = make_entry(ts, level, "b", i);
        out.push(entry);
        i += 1;
    }
    out
}

fn merge(a: &Vec<LogEntry>, b: &Vec<LogEntry>) -> Vec<LogEntry> {
    let mut out: Vec<LogEntry> = Vec::new();
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    while i < a.len() as i32 && j < b.len() as i32 {
        let x: LogEntry = a[i as usize].clone();
        let y: LogEntry = b[j as usize].clone();
        if x.ts <= y.ts {
            out.push(x);
            i += 1;
        } else {
            out.push(y);
            j += 1;
        }
    }
    while i < a.len() as i32 {
        out.push(a[i as usize].clone());
        i += 1;
    }
    while j < b.len() as i32 {
        out.push(b[j as usize].clone());
        j += 1;
    }
    out
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: Vec<LogEntry> = build_a(n);
    let b: Vec<LogEntry> = build_b(n);
    let merged: Vec<LogEntry> = merge(&a, &b);
    let threshold: i32 = 1 + (if n < 0 { -n } else { n }) % 3;
    let mut selected: i32 = 0;
    let mut filtered_chars: i32 = 0;
    let mut level0: i32 = 0;
    let mut level1: i32 = 0;
    let mut level2: i32 = 0;
    let mut level3: i32 = 0;
    let mut gaps: i32 = 0;
    let mut prev_ts: i32 = -1;
    let mut first_ts: i32 = -1;
    let mut last_ts: i32 = -1;
    for entry in merged.iter() {
        if first_ts < 0 {
            first_ts = entry.ts;
        }
        last_ts = entry.ts;
        if prev_ts >= 0 && entry.ts > prev_ts + 1 {
            gaps += entry.ts - prev_ts - 1;
        }
        prev_ts = entry.ts;
        let level: i32 = entry.level;
        if level == 0 {
            level0 += 1;
        } else if level == 1 {
            level1 += 1;
        } else if level == 2 {
            level2 += 1;
        } else {
            level3 += 1;
        }
        if level >= threshold {
            selected += 1;
            filtered_chars += entry.text.len() as i32;
        }
    }
    let span: i32 = if last_ts >= first_ts { last_ts - first_ts } else { 0 };
    merged.len() as i32 * 100000
        + selected * 10000
        + filtered_chars * 100
        + level0 * 37
        + level1 * 31
        + level2 * 23
        + level3 * 17
        + gaps * 11
        + span * 7
        + a.len() as i32 * 3
        + b.len() as i32
        + n
}

#[no_mangle]
pub extern "C" fn test_logmerge() -> i32 {
    if run(5) == 820747 { 0 } else { 1 }
}
