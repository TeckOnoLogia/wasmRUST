// T2-App: Personal-Roster mit Rollen, Stunden, Score und Schichtzuweisung.
// BTreeMap aggregiert Rollen; die Mitarbeiter werden nach Score sortiert.
use std::collections::BTreeMap;

#[derive(Clone)]
struct Employee {
    name: String,
    role: String,
    hours: i32,
    score: i32,
    shifts: i32,
}

fn make_employee(id: i32, base: i32) -> Employee {
    let name: String = format!("e{}", id);
    let role: String = if id % 3 == 0 {
        String::from("dev")
    } else if id % 3 == 1 {
        String::from("ops")
    } else {
        String::from("qa")
    };
    Employee {
        name: name,
        role: role,
        hours: 4 + (id * 7 + base) % 9,
        score: 10 + (id * 13 + base) % 40,
        shifts: 0,
    }
}

fn build_roster(n: i32) -> Vec<Employee> {
    let base: i32 = if n < 0 { -n } else { n };
    let count: i32 = 5 + base % 4;
    let mut out: Vec<Employee> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let e: Employee = make_employee(i, base);
        out.push(e);
        i += 1;
    }
    out
}

fn sort_roster(rows: &mut Vec<Employee>) {
    let mut i: i32 = 1;
    while i < rows.len() as i32 {
        let mut j: i32 = i;
        while j > 0 {
            let a: Employee = rows[(j - 1) as usize].clone();
            let b: Employee = rows[j as usize].clone();
            let an: String = a.name.clone();
            let bn: String = b.name.clone();
            let swap: bool = if a.score != b.score {
                a.score < b.score
            } else if an.len() != bn.len() {
                an.len() < bn.len()
            } else {
                false
            };
            if swap {
                rows[(j - 1) as usize] = b;
                rows[j as usize] = a;
                j -= 1;
            } else {
                break;
            }
        }
        i += 1;
    }
}

fn add_role(map: &mut BTreeMap<String, i32>, role: &String, hours: i32) {
    let mut old: i32 = 0;
    let mut found: bool = false;
    for (k, v) in &*map {
        if k.as_str() == role.as_str() {
            old = *v;
            found = true;
        }
    }
    if found {
        map.insert(role.clone(), old + hours);
    } else {
        map.insert(role.clone(), hours);
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut rows: Vec<Employee> = build_roster(n);
    sort_roster(&mut rows);
    let mut roles: BTreeMap<String, i32> = BTreeMap::new();
    let mut assigned: i32 = 0;
    let mut unassigned: i32 = 0;
    let mut total_hours: i32 = 0;
    let mut name_chars: i32 = 0;
    let mut top_score: i32 = 0;
    let mut top_name_len: i32 = 0;
    for item in rows.iter() {
        let mut e: Employee = item.clone();
        name_chars += e.name.len() as i32;
        total_hours += e.hours;
        add_role(&mut roles, &e.role, e.hours);
        if e.hours >= 6 && e.score >= 20 {
            e.shifts = 1 + (e.hours / 4);
            assigned += e.shifts;
        } else {
            unassigned += 1;
        }
        if e.score > top_score {
            top_score = e.score;
            top_name_len = e.name.len() as i32;
        }
    }
    let mut role_sum: i32 = 0;
    let mut role_chars: i32 = 0;
    for (k, v) in &roles {
        role_sum += *v;
        role_chars += k.len() as i32 * *v;
    }
    let avg: i32 = if rows.len() > 0 { total_hours / rows.len() as i32 } else { 0 };
    rows.len() as i32 * 100000
        + assigned * 10000
        + unassigned * 5000
        + total_hours * 100
        + role_sum * 37
        + role_chars * 11
        + name_chars * 7
        + top_score * 13
        + top_name_len * 17
        + avg * 19
        + roles.len() as i32 * 23
        + n
}

#[no_mangle]
pub extern "C" fn test_roster() -> i32 {
    if run(5) == 704404 { 0 } else { 1 }
}
