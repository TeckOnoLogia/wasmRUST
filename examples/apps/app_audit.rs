// T2-App: Audit-/Regel-Engine ueber einem Event-Log. Ereignisse werden
// klassifiziert, Regelverletzungen gezaehlt und pro Benutzer aggregiert.
use std::collections::BTreeMap;

#[derive(Clone)]
struct Event {
    ts: i32,
    kind: i32,
    user: String,
    detail: i32,
}

fn event_text(kind: i32) -> String {
    if kind == 0 {
        String::from("login")
    } else if kind == 1 {
        String::from("logout")
    } else if kind == 2 {
        String::from("role")
    } else if kind == 3 {
        String::from("config")
    } else {
        String::from("delete")
    }
}

fn build_events(n: i32) -> Vec<Event> {
    let base: i32 = if n < 0 { -n } else { n };
    let count: i32 = 7 + base % 6;
    let mut out: Vec<Event> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let ts: i32 = (base + i * 3) % 24;
        let kind: i32 = (i * 2 + base) % 5;
        let user: String = format!("u{}", (i + base) % 4);
        let detail: i32 = (i * 7 + base) % 5 - 1;
        out.push(Event {
            ts: ts,
            kind: kind,
            user: user,
            detail: detail,
        });
        i += 1;
    }
    out
}

fn add_count(map: &mut BTreeMap<String, i32>, key: &String) {
    let mut old: i32 = 0;
    let mut found: bool = false;
    for (k, v) in &*map {
        if k.as_str() == key.as_str() {
            old = *v;
            found = true;
        }
    }
    map.insert(key.clone(), if found { old + 1 } else { 1 });
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let events: Vec<Event> = build_events(n);
    let mut rules: Vec<i32> = Vec::new();
    let mut r: i32 = 0;
    while r < 5 {
        rules.push(0);
        r += 1;
    }
    let mut users: BTreeMap<String, i32> = BTreeMap::new();
    let mut actions: BTreeMap<String, i32> = BTreeMap::new();
    let mut journal: String = String::new();
    let mut violations: i32 = 0;
    let mut username_chars: i32 = 0;
    for event in events.iter() {
        let e: Event = event.clone();
        let action: String = event_text(e.kind);
        add_count(&mut users, &e.user);
        add_count(&mut actions, &action);
        username_chars += e.user.len() as i32;
        let mut rule: i32 = -1;
        if e.kind == 0 && e.detail < 0 {
            rule = 0;
        } else if e.kind == 2 {
            rule = 1;
            if e.detail >= 2 {
                rule = 2;
            }
        } else if e.ts < 6 {
            rule = 3;
        } else if e.kind == 4 && e.detail <= 0 {
            rule = 4;
        }
        if rule >= 0 {
            rules[rule as usize] += 1;
            violations += 1;
            journal.push_str("!");
        } else {
            journal.push('.');
        }
    }
    let mut user_sum: i32 = 0;
    let mut user_len: i32 = 0;
    for (k, v) in &users {
        user_sum += *v;
        user_len += k.len() as i32 * *v;
    }
    let mut action_sum: i32 = 0;
    let mut action_chars: i32 = 0;
    for (k, v) in &actions {
        action_sum += *v;
        action_chars += k.len() as i32 * *v;
    }
    let mut rule_sum: i32 = 0;
    let mut i: i32 = 0;
    while i < rules.len() as i32 {
        rule_sum += rules[i as usize] * (i + 1);
        i += 1;
    }
    events.len() as i32 * 100000
        + violations * 10000
        + rule_sum * 100
        + rules[0] * 37
        + rules[1] * 31
        + rules[2] * 23
        + rules[3] * 17
        + rules[4] * 13
        + username_chars * 7
        + user_len * 3
        + action_sum * 5
        + action_chars * 11
        + journal.len() as i32 * 19
        + users.len() as i32 * 29
        + n
}

#[no_mangle]
pub extern "C" fn test_audit() -> i32 {
    if run(5) == 1283280 { 0 } else { 1 }
}
