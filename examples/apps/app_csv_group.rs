// T2-App: CSV-Gruppierung. Liest cat,amount-Zeilen, gruppiert per Kategorie,
// sortiert die Gruppen und berechnet Summen/Maxima/Filterwerte.
#[derive(Clone)]
struct Group {
    cat: String,
    order: i32,
    sum: i32,
    count: i32,
    max: i32,
}

fn cat_rank(cat: &String) -> i32 {
    if cat.as_str() == "book" {
        1
    } else if cat.as_str() == "food" {
        2
    } else if cat.as_str() == "tool" {
        3
    } else {
        4
    }
}

fn parse_i32(s: &String, def: i32) -> i32 {
    if s.len() == 0 {
        return def;
    }
    let mut v: i32 = 0;
    let mut neg: bool = false;
    let mut first: bool = true;
    let mut ok: bool = true;
    for ch in s.chars() {
        let c: i32 = ch as i32;
        if first && c == 45 {
            neg = true;
            first = false;
        } else if c >= 48 && c <= 57 {
            v = v * 10 + (c - 48);
            first = false;
        } else {
            ok = false;
        }
    }
    if ok { if neg { -v } else { v } } else { def }
}

fn group_idx(groups: &Vec<Group>, cat: &String) -> i32 {
    let mut i: i32 = 0;
    for g in groups.iter() {
        if g.cat.as_str() == cat.as_str() {
            return i;
        }
        i += 1;
    }
    -1
}

fn build_csv(n: i32) -> String {
    if n < 0 {
        String::from("cat,amount\ntool,10\nfood,5\ntool,7\nfood,-2\n")
    } else if n < 3 {
        String::from("cat,amount\nfood,10\nfood,6\nbook,4\nfood,3\nbook,-1\n")
    } else {
        String::from("cat,amount\ntool,2\nbook,30\nfood,10\ntool,8\nbook,-5\nfood,4\ntool,1\nbad\nfood,x\n")
    }
}

fn sort_groups(groups: &mut Vec<Group>) {
    let mut i: i32 = 1;
    while i < groups.len() as i32 {
        let mut j: i32 = i;
        while j > 0 {
            let a: Group = groups[(j - 1) as usize].clone();
            let b: Group = groups[j as usize].clone();
            if a.order > b.order {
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
    let text: String = build_csv(n);
    let mut groups: Vec<Group> = Vec::new();
    let mut invalid: i32 = 0;
    for line in text.lines() {
        let t: String = line.trim().to_string();
        if t.len() > 0 {
            let mut parts: Vec<String> = Vec::new();
            for p in t.split(',') {
                parts.push(p.trim().to_string());
            }
            if parts.len() == 2 && parts[0].as_str() != "cat" {
                let amount: i32 = parse_i32(&parts[1], -999999);
                if amount == -999999 {
                    invalid += 1;
                } else {
                    let idx: i32 = group_idx(&groups, &parts[0]);
                    if idx < 0 {
                        let cat: String = parts[0].clone();
                        let order: i32 = cat_rank(&cat);
                        groups.push(Group {
                            cat: cat,
                            order: order,
                            sum: amount,
                            count: 1,
                            max: amount,
                        });
                    } else {
                        let mut g: Group = groups[idx as usize].clone();
                        g.sum += amount;
                        g.count += 1;
                        if amount > g.max {
                            g.max = amount;
                        }
                        groups[idx as usize] = g;
                    }
                }
            } else {
                invalid += 1;
            }
        }
    }
    sort_groups(&mut groups);
    let filter: String = if n < 0 {
        String::from("tool")
    } else if n < 3 {
        String::from("food")
    } else {
        String::from("book")
    };
    let mut total: i32 = 0;
    let mut max_sum: i32 = 0;
    let mut filtered: i32 = 0;
    let mut key_chars: i32 = 0;
    let mut top_count: i32 = 0;
    let mut top_len: i32 = 0;
    for g in groups.iter() {
        total += g.sum;
        if g.sum > max_sum {
            max_sum = g.sum;
        }
        if g.cat.as_str() == filter.as_str() {
            filtered = g.sum;
        }
        key_chars += g.cat.len() as i32 * g.count;
        if g.count > top_count {
            top_count = g.count;
            top_len = g.cat.len() as i32;
        }
    }
    let avg: i32 = if groups.len() > 0 { total / groups.len() as i32 } else { 0 };
    groups.len() as i32 * 100000
        + total * 10
        + filtered * 7
        + max_sum * 3
        + key_chars * 5
        + top_count * 17
        + top_len * 19
        + avg * 23
        + invalid * 29
        + n
}
