// T2-App: Checkliste mit Status-Automat (Todo/Doing/Done/Blocked),
// gewichtetem Fortschritt, Prioritaeten, Wiedereroeffnungen und Zaehlern.
#[derive(Clone, Copy, PartialEq)]
enum Status {
    Todo,
    Doing,
    Done,
    Blocked,
}

#[derive(Clone)]
struct Task {
    name: String,
    status: Status,
    prio: i32,
}

fn status_weight(s: Status) -> i32 {
    match s {
        Status::Todo => 0,
        Status::Doing => 50,
        Status::Done => 100,
        Status::Blocked => 10,
    }
}

fn make_tasks(base: i32) -> Vec<Task> {
    let count: i32 = 8 + base % 6;
    let mut tasks: Vec<Task> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let tag: i32 = (i * 5 + base) % 4;
        let mut status: Status = Status::Todo;
        if tag == 1 {
            status = Status::Doing;
        } else if tag == 2 {
            status = Status::Done;
        } else if tag == 3 {
            status = Status::Blocked;
        }
        tasks.push(Task {
            name: format!("task-{}", i),
            status: status,
            prio: 1 + (i * 7 + base) % 5,
        });
        i += 1;
    }
    tasks
}

fn advance(s: Status) -> Status {
    match s {
        Status::Todo => Status::Doing,
        Status::Doing => Status::Done,
        Status::Done => Status::Todo,
        Status::Blocked => Status::Todo,
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let mut tasks: Vec<Task> = make_tasks(base);
    let rounds: i32 = 6 + base % 5;
    let mut transitions: i32 = 0;
    let mut reopen: i32 = 0;
    let mut blocked_hits: i32 = 0;
    let mut r: i32 = 0;
    while r < rounds {
        let idx: i32 = (r * 3 + base) % tasks.len() as i32;
        let mut t: Task = tasks[idx as usize].clone();
        if t.status == Status::Blocked {
            blocked_hits += 1;
        }
        if t.status == Status::Done {
            reopen += 1;
        }
        let ns: Status = advance(t.status);
        t.status = ns;
        tasks[idx as usize] = t;
        transitions += 1;
        r += 1;
    }
    let mut todo: i32 = 0;
    let mut doing: i32 = 0;
    let mut done: i32 = 0;
    let mut blocked: i32 = 0;
    let mut weighted: i32 = 0;
    let mut open_high: i32 = 0;
    let mut name_chars: i32 = 0;
    let mut prio_sum: i32 = 0;
    let mut longest: i32 = 0;
    let mut i: i32 = 0;
    while i < tasks.len() as i32 {
        let t: Task = tasks[i as usize].clone();
        if t.status == Status::Todo {
            todo += 1;
        } else if t.status == Status::Doing {
            doing += 1;
        } else if t.status == Status::Done {
            done += 1;
        } else {
            blocked += 1;
        }
        weighted += status_weight(t.status);
        prio_sum += t.prio;
        if t.prio >= 4 && t.status != Status::Done {
            open_high += 1;
        }
        name_chars += t.name.len() as i32;
        if t.name.len() as i32 > longest {
            longest = t.name.len() as i32;
        }
        i += 1;
    }
    let count: i32 = tasks.len() as i32;
    let progress: i32 = weighted / count;
    let done_permille: i32 = done * 1000 / count;
    let blocked_share: i32 = blocked * 1000 / count;
    tasks.len() as i32 * 1000000
        + progress * 1000
        + done * 101
        + doing * 53
        + todo * 37
        + blocked * 19
        + open_high * 29
        + transitions * 31
        + reopen * 41
        + blocked_hits * 43
        + name_chars * 13
        + prio_sum * 7
        + longest * 47
        + done_permille * 3
        + blocked_share * 11
        + n
}

#[no_mangle]
pub extern "C" fn test_checklist() -> i32 {
    if status_weight(Status::Todo) != 0 {
        return 1;
    }
    if status_weight(Status::Doing) != 50 {
        return 2;
    }
    if status_weight(Status::Done) != 100 {
        return 3;
    }
    if status_weight(Status::Blocked) != 10 {
        return 4;
    }
    if advance(Status::Done) != Status::Todo {
        return 5;
    }
    if run(5) == 13045918 {
        0
    } else {
        1
    }
}
