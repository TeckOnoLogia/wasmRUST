// T2-App: Ticketsystem mit Queues, Prioritaeten, Status-Automat und SLA.
// Queue-/Prioritaets-Zaehler und Lastsummen laufen ueber BTreeMap-Entry-Ketten;
// String-Zuweisungen (Queue -> Bearbeiter) nutzen Entry mit String-Werten.
use std::collections::BTreeMap;

#[derive(Clone, Copy, PartialEq)]
enum Status {
    Open,
    InProgress,
    Resolved,
    Closed,
}

#[derive(Clone)]
struct Ticket {
    id: String,
    queue: String,
    priority: i32,
    status: Status,
    age: i32,
}

fn queue_name(id: i32) -> String {
    if id == 0 {
        String::from("billing")
    } else if id == 1 {
        String::from("tech")
    } else if id == 2 {
        String::from("sales")
    } else {
        String::from("ops")
    }
}

fn assignee(id: i32) -> String {
    if id == 0 {
        String::from("anna")
    } else if id == 1 {
        String::from("bert")
    } else if id == 2 {
        String::from("clara")
    } else {
        String::from("dino")
    }
}

fn make_tickets(base: i32) -> Vec<Ticket> {
    let count: i32 = 10 + base % 8;
    let mut out: Vec<Ticket> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let id: String = format!("T-{}", 100 + i);
        let queue: String = queue_name((i * 3 + base) % 4);
        let priority: i32 = 1 + (i * 5 + base) % 4;
        let tag: i32 = (i * 2 + base) % 4;
        let mut status: Status = Status::Open;
        if tag == 1 {
            status = Status::InProgress;
        } else if tag == 2 {
            status = Status::Resolved;
        } else if tag == 3 {
            status = Status::Closed;
        }
        let age: i32 = (i * 7 + base * 3) % 48;
        out.push(Ticket {
            id: id,
            queue: queue,
            priority: priority,
            status: status,
            age: age,
        });
        i += 1;
    }
    out
}

fn is_open(s: Status) -> bool {
    if s == Status::Open || s == Status::InProgress {
        true
    } else {
        false
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let tickets: Vec<Ticket> = make_tickets(base);
    let mut queue_total: BTreeMap<String, i32> = BTreeMap::new();
    let mut queue_open: BTreeMap<String, i32> = BTreeMap::new();
    let mut queue_load: BTreeMap<String, i32> = BTreeMap::new();
    let mut priorities: BTreeMap<String, i32> = BTreeMap::new();
    let mut owners: BTreeMap<String, String> = BTreeMap::new();
    let mut open: i32 = 0;
    let mut progress: i32 = 0;
    let mut resolved: i32 = 0;
    let mut closed: i32 = 0;
    let mut sla_breach: i32 = 0;
    let mut urgent: i32 = 0;
    let mut age_sum: i32 = 0;
    let mut max_age: i32 = 0;
    let mut log: String = String::new();
    let mut i: i32 = 0;
    while i < tickets.len() as i32 {
        let t: Ticket = tickets[i as usize].clone();
        let q: String = t.queue.clone();
        let pkey: String = format!("p{}", t.priority);
        queue_total.entry(q.clone()).and_modify(|v| { *v += 1; }).or_insert(1);
        let load: i32 = (5 - t.priority) * 2 + t.age / 12;
        queue_load.entry(q.clone()).and_modify(|v| { *v += load; }).or_insert(load);
        priorities.entry(pkey.clone()).and_modify(|v| { *v += 1; }).or_insert(1);
        owners.entry(q.clone()).or_insert(assignee((i + base) % 4));
        if is_open(t.status) {
            open += 1;
            queue_open.entry(q.clone()).and_modify(|v| { *v += 1; }).or_insert(1);
            if t.age > 24 {
                sla_breach += 1;
            }
        }
        if t.status == Status::InProgress {
            progress += 1;
        } else if t.status == Status::Resolved {
            resolved += 1;
        } else if t.status == Status::Closed {
            closed += 1;
        }
        if t.priority == 1 {
            urgent += 1;
        }
        age_sum += t.age;
        if t.age > max_age {
            max_age = t.age;
        }
        if is_open(t.status) {
            log.push_str("O");
        } else {
            log.push_str(".");
        }
        i += 1;
    }
    let count: i32 = tickets.len() as i32;
    let done: i32 = resolved + closed;
    let done_permille: i32 = done * 1000 / count;
    let avg_age: i32 = age_sum / count;
    let mut queue_chars: i32 = 0;
    let mut queue_weighted: i32 = 0;
    let mut top_load: i32 = 0;
    let mut top_queue_len: i32 = 0;
    let mut top_queue_open: i32 = 0;
    for (k, v) in &queue_total {
        queue_chars += k.len() as i32 * *v;
        let mut l: i32 = 0;
        if let Some(lv) = queue_load.get(k) {
            l = *lv;
        }
        queue_weighted += *v * (k.len() as i32 + 1) + l;
        if l > top_load {
            top_load = l;
            top_queue_len = k.len() as i32;
            let mut qo: i32 = 0;
            if let Some(ov) = queue_open.get(k) {
                qo = *ov;
            }
            top_queue_open = qo;
        }
    }
    let mut priority_score: i32 = 0;
    let mut priority_count: i32 = 0;
    for (k, v) in &priorities {
        if k.as_str() == "p1" {
            priority_score += *v * 8;
        } else if k.as_str() == "p2" {
            priority_score += *v * 4;
        } else if k.as_str() == "p3" {
            priority_score += *v * 2;
        } else {
            priority_score += *v;
        }
        priority_count += *v;
    }
    let mut owner_chars: i32 = 0;
    for (k, v) in &owners {
        owner_chars += k.len() as i32 + v.len() as i32;
    }
    count * 1000000
        + open * 10000
        + done * 1000
        + done_permille * 100
        + resolved * 37
        + closed * 29
        + progress * 23
        + sla_breach * 101
        + urgent * 53
        + avg_age * 19
        + max_age * 17
        + queue_total.len() as i32 * 13
        + queue_chars * 11
        + queue_weighted * 7
        + top_load * 41
        + top_queue_len * 43
        + top_queue_open * 47
        + priority_score * 59
        + priority_count * 61
        + owner_chars * 31
        + log.len() as i32 * 3
        + n
}

#[no_mangle]
pub extern "C" fn test_ticket() -> i32 {
    let q: String = queue_name(1);
    if q != "tech" {
        return 1;
    }
    let a: String = assignee(2);
    if a != "clara" {
        return 2;
    }
    if is_open(Status::Resolved) {
        return 3;
    }
    if !is_open(Status::InProgress) {
        return 4;
    }
    if run(5) == 15144336 {
        0
    } else {
        1
    }
}
