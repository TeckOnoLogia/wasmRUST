// T2-App: Verkaufsreport mit Gruppierung, Sortierung, Top-N und Prozenten.
// Regionen werden aggregiert; Anteile in Basispunkten und ein Textreport
// bilden die Checksumme.
#[derive(Clone)]
struct Sale {
    region: String,
    rep: String,
    amount: i32,
    units: i32,
}

#[derive(Clone)]
struct Group {
    region: String,
    amount: i32,
    units: i32,
    count: i32,
    share: i32,
}

fn build_sales(n: i32) -> Vec<Sale> {
    let base: i32 = if n < 0 { -n } else { n };
    let count: i32 = 6 + base % 6;
    let mut sales: Vec<Sale> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let region: String = format!("r{}", (i * 3 + base) % 4);
        let rep: String = format!("p{}", (i + base) % 3);
        let amount: i32 = 10 + (i * 17 + base * 7) % 90;
        let units: i32 = 1 + (i * 5 + base) % 9;
        sales.push(Sale {
            region: region,
            rep: rep,
            amount: amount,
            units: units,
        });
        i += 1;
    }
    sales
}

fn group_idx(groups: &Vec<Group>, region: &String) -> i32 {
    let mut i: i32 = 0;
    while i < groups.len() as i32 {
        let row: Group = groups[i as usize].clone();
        let name: String = row.region;
        if name.as_str() == region.as_str() {
            return i;
        }
        i += 1;
    }
    -1
}

fn sort_groups(groups: &mut Vec<Group>) {
    let mut i: i32 = 1;
    while i < groups.len() as i32 {
        let mut j: i32 = i;
        while j > 0 {
            let a: Group = groups[(j - 1) as usize].clone();
            let b: Group = groups[j as usize].clone();
            let an: String = a.region.clone();
            let bn: String = b.region.clone();
            let swap: bool = if a.amount != b.amount {
                a.amount < b.amount
            } else {
                an.len() < bn.len()
            };
            if swap {
                groups[(j - 1) as usize] = b;
                groups[j as usize] = a;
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
    let sales: Vec<Sale> = build_sales(n);
    let mut groups: Vec<Group> = Vec::new();
    let mut rep_chars: i32 = 0;
    let mut unit_sum: i32 = 0;
    for sale in sales.iter() {
        rep_chars += sale.rep.len() as i32;
        unit_sum += sale.units;
        let idx: i32 = group_idx(&groups, &sale.region);
        if idx < 0 {
            let g: Group = Group {
                region: sale.region.clone(),
                amount: sale.amount,
                units: sale.units,
                count: 1,
                share: 0,
            };
            groups.push(g);
        } else {
            let mut g: Group = groups[idx as usize].clone();
            g.amount += sale.amount;
            g.units += sale.units;
            g.count += 1;
            groups[idx as usize] = g;
        }
    }
    let mut total: i32 = 0;
    for g in groups.iter() {
        total += g.amount;
    }
    let mut i: i32 = 0;
    while i < groups.len() as i32 {
        let mut g: Group = groups[i as usize].clone();
        g.share = if total > 0 { g.amount * 10000 / total } else { 0 };
        groups[i as usize] = g;
        i += 1;
    }
    sort_groups(&mut groups);
    let mut report: String = String::new();
    let mut top_sum: i32 = 0;
    let mut share_sum: i32 = 0;
    let mut top_chars: i32 = 0;
    let mut t: i32 = 0;
    while t < groups.len() as i32 {
        let g: Group = groups[t as usize].clone();
        share_sum += g.share;
        if t < 3 {
            top_sum += g.amount;
            let line: String = format!("{}:{};", g.region, g.share);
            top_chars += line.len() as i32;
            report.push_str(line.as_str());
        }
        t += 1;
    }
    let avg: i32 = if groups.len() > 0 { total / groups.len() as i32 } else { 0 };
    groups.len() as i32 * 1000000
        + total * 100
        + top_sum * 10
        + share_sum * 7
        + avg * 13
        + rep_chars * 5
        + unit_sum * 11
        + top_chars * 17
        + report.len() as i32 * 19
        + sales.len() as i32 * 3
        + n
}

#[no_mangle]
pub extern "C" fn test_report() -> i32 {
    if run(5) == 4140596 { 0 } else { 1 }
}
