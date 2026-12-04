// T2-App: Scheduler mit Prioritaeten, Fristen, Laufzeiten und Status.
// Sortiert Aufgaben stabil, simuliert die Ausfuehrung und zaehlt Verzoegerungen.
#[derive(Clone, Copy, PartialEq)]
enum Status {
    Ready,
    Running,
    Done,
}

#[derive(Clone)]
struct Task {
    id: i32,
    name: String,
    prio: i32,
    deadline: i32,
    cost: i32,
    status: Status,
}

fn status_tag(s: Status) -> i32 {
    match s {
        Status::Ready => 1,
        Status::Running => 2,
        Status::Done => 3,
    }
}

fn make_task(id: i32, prio: i32, deadline: i32, cost: i32) -> Task {
    let name: String = format!("task{}", id);
    Task {
        id: id,
        name: name,
        prio: prio,
        deadline: deadline,
        cost: cost,
        status: Status::Ready,
    }
}

fn before(a: &Task, b: &Task) -> bool {
    if a.prio != b.prio {
        return a.prio > b.prio;
    }
    if a.deadline != b.deadline {
        return a.deadline < b.deadline;
    }
    a.id < b.id
}

fn sort_tasks(tasks: &mut Vec<Task>) {
    let mut i: i32 = 1;
    while i < tasks.len() as i32 {
        let mut j: i32 = i;
        while j > 0 {
            let a: Task = tasks[(j - 1) as usize].clone();
            let b: Task = tasks[j as usize].clone();
            if before(&b, &a) {
                tasks[(j - 1) as usize] = b;
                tasks[j as usize] = a;
                j -= 1;
            } else {
                break;
            }
        }
        i += 1;
    }
}

fn build_tasks(n: i32) -> Vec<Task> {
    let base: i32 = if n < 0 { -n } else { n };
    let count: i32 = 7 + base % 6;
    let mut tasks: Vec<Task> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let prio: i32 = (i * 5 + base) % 4;
        let deadline: i32 = 4 + (i * 7 + base) % 20;
        let cost: i32 = 1 + (i * 3 + base) % 6;
        let task: Task = make_task(i, prio, deadline, cost);
        tasks.push(task);
        i += 1;
    }
    if n < 0 {
        let bad: Task = make_task(99, 0, 0, 1);
        tasks.push(bad);
    }
    tasks
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut tasks: Vec<Task> = build_tasks(n);
    sort_tasks(&mut tasks);
    let mut time: i32 = 0;
    let mut done: i32 = 0;
    let mut late: i32 = 0;
    let mut skipped: i32 = 0;
    let mut journal: String = String::new();
    let mut name_chars: i32 = 0;
    let mut prio_sum: i32 = 0;
    let mut done_cost: i32 = 0;
    for item in tasks.iter() {
        let mut task: Task = item.clone();
        name_chars += task.name.len() as i32;
        prio_sum += task.prio * (task.id + 1);
        if task.deadline <= 0 {
            skipped += 1;
            journal.push_str("S");
        } else if time + task.cost <= task.deadline {
            task.status = Status::Done;
            time += task.cost;
            done += 1;
            done_cost += task.cost;
            journal.push_str("D");
        } else {
            task.status = Status::Running;
            late += 1;
            time += 1;
            journal.push_str("L");
        }
    }
    let mut tag_sum: i32 = 0;
    for item in tasks.iter() {
        tag_sum += status_tag(item.status) + item.id;
    }
    done * 100000
        + late * 10000
        + skipped * 5000
        + time * 37
        + done_cost * 19
        + name_chars * 7
        + prio_sum * 3
        + tag_sum
        + journal.len() as i32 * 11
        + n
}
