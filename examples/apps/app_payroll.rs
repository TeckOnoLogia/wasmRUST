// T2-App: Payroll mit Ueberstunden, Steuerstufen, Abteilungsbonus und
// Sortierung nach Nettolohn. Alle Betraege sind ganzzahlig (Cent-frei).
#[derive(Clone)]
struct Employee {
    name: String,
    dept: String,
    hours: i32,
    rate: i32,
    gross: i32,
    tax: i32,
    net: i32,
}

fn dept_name(id: i32) -> String {
    if id % 3 == 0 {
        String::from("eng")
    } else if id % 3 == 1 {
        String::from("ops")
    } else {
        String::from("sales")
    }
}

fn dept_idx(dept: &String) -> i32 {
    if dept.as_str() == "eng" {
        0
    } else if dept.as_str() == "ops" {
        1
    } else {
        2
    }
}

fn make_employee(id: i32, base: i32) -> Employee {
    let hours: i32 = 30 + (id * 7 + base) % 26;
    let rate: i32 = 10 + (id * 5 + base) % 21;
    let mut pay: i32 = hours * rate;
    if hours > 40 {
        pay += (hours - 40) * rate * 3 / 2;
    }
    let mut tax: i32 = 0;
    if pay >= 1200 {
        tax = pay * 30 / 100;
    } else if pay >= 800 {
        tax = pay * 22 / 100;
    } else if pay >= 400 {
        tax = pay * 10 / 100;
    }
    let dept: String = dept_name(id);
    let mut net: i32 = pay - tax;
    if dept.as_str() == "eng" {
        net += 50;
    } else if dept.as_str() == "ops" {
        net += 20;
    } else {
        net += 30;
    }
    Employee {
        name: format!("e{}", id),
        dept: dept,
        hours: hours,
        rate: rate,
        gross: pay,
        tax: tax,
        net: net,
    }
}

fn sort_payroll(rows: &mut Vec<Employee>) {
    let mut i: i32 = 1;
    while i < rows.len() as i32 {
        let mut j: i32 = i;
        while j > 0 {
            let a: Employee = rows[(j - 1) as usize].clone();
            let b: Employee = rows[j as usize].clone();
            let swap: bool = if a.net != b.net {
                a.net < b.net
            } else if a.name.len() != b.name.len() {
                a.name.len() < b.name.len()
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

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let count: i32 = 6 + base % 5;
    let mut rows: Vec<Employee> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let e: Employee = make_employee(i, base);
        rows.push(e);
        i += 1;
    }
    sort_payroll(&mut rows);
    let mut dept_sum: Vec<i32> = Vec::new();
    let mut dept_count: Vec<i32> = Vec::new();
    let mut d: i32 = 0;
    while d < 3 {
        dept_sum.push(0);
        dept_count.push(0);
        d += 1;
    }
    let mut total_gross: i32 = 0;
    let mut total_tax: i32 = 0;
    let mut total_net: i32 = 0;
    let mut overtime: i32 = 0;
    let mut bonus_jobs: i32 = 0;
    let mut name_chars: i32 = 0;
    i = 0;
    while i < rows.len() as i32 {
        let e: Employee = rows[i as usize].clone();
        total_gross += e.gross;
        total_tax += e.tax;
        total_net += e.net;
        if e.hours > 40 {
            overtime += e.hours - 40;
        }
        if e.net >= 900 {
            bonus_jobs += 1;
        }
        name_chars += e.name.len() as i32;
        let di: i32 = dept_idx(&e.dept);
        dept_sum[di as usize] += e.net;
        dept_count[di as usize] += 1;
        i += 1;
    }
    let top: Employee = rows[(rows.len() - 1) as usize].clone();
    let avg: i32 = total_net / rows.len() as i32;
    let mut dept_mix: i32 = 0;
    d = 0;
    while d < 3 {
        dept_mix += dept_sum[d as usize] * (d + 1) + dept_count[d as usize] * (d + 7);
        d += 1;
    }
    rows.len() as i32 * 1000000
        + total_net * 100
        + total_tax * 37
        + total_gross * 3
        + overtime * 19
        + bonus_jobs * 23
        + top.net * 7
        + top.name.len() as i32 * 11
        + avg * 13
        + dept_mix * 17
        + name_chars * 29
        + n
}

#[no_mangle]
pub extern "C" fn test_payroll() -> i32 {
    if run(5) == 6671288 { 0 } else { 1 }
}
