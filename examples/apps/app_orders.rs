// T2-App: Bestellauswertung. CSV-Zeilen customer,item,qty,price,status;
// gruppiert Umsatz/Einheiten, Rabattstaffel, Min/Max und Fehlerzeilen.
#[derive(Clone)]
struct Customer {
    name: String,
    orders: i32,
    units: i32,
    revenue: i32,
    min_order: i32,
    max_order: i32,
}

fn parse_i32(text: &String, def: i32) -> i32 {
    if text.len() == 0 {
        return def;
    }
    let mut value: i32 = 0;
    let mut neg: bool = false;
    let mut first: bool = true;
    let mut ok: bool = true;
    for ch in text.chars() {
        let c: i32 = ch as i32;
        if first && c == 45 {
            neg = true;
            first = false;
        } else if c >= 48 && c <= 57 {
            value = value * 10 + (c - 48);
            first = false;
        } else {
            ok = false;
        }
    }
    if ok {
        if neg { -value } else { value }
    } else {
        def
    }
}

fn customer_idx(rows: &Vec<Customer>, name: &String) -> i32 {
    let mut i: i32 = 0;
    while i < rows.len() as i32 {
        let row: Customer = rows[i as usize].clone();
        let row_name: String = row.name;
        if row_name.as_str() == name.as_str() {
            return i;
        }
        i += 1;
    }
    -1
}

fn build_csv(n: i32) -> String {
    if n < 0 {
        String::from("customer,item,qty,price,status\nada,pen,2,5,paid\nbob,book,1,20,open\nada,ink,3,4,paid\n")
    } else if n < 3 {
        String::from("customer,item,qty,price,status\nada,pen,4,5,paid\nbob,book,2,20,paid\ncy,desk,1,90,cancel\nada,ink,2,8,open\nbad,row\nbob,pen,0,5,paid\n")
    } else {
        String::from("customer,item,qty,price,status\nada,pen,10,5,paid\nbob,book,3,40,paid\nada,desk,1,120,open\ncy,ink,5,8,paid\nbob,pen,7,5,paid\nada,chair,2,60,paid\ncy,book,-1,20,paid\nbad,row\nbob,desk,1,100,cancel\n")
    }
}

fn sort_customers(rows: &mut Vec<Customer>) {
    let mut i: i32 = 1;
    while i < rows.len() as i32 {
        let mut j: i32 = i;
        while j > 0 {
            let a: Customer = rows[(j - 1) as usize].clone();
            let b: Customer = rows[j as usize].clone();
            let an: String = a.name.clone();
            let bn: String = b.name.clone();
            let swap: bool = if a.revenue != b.revenue {
                a.revenue < b.revenue
            } else {
                an.len() < bn.len()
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

fn discount_for(revenue: i32, units: i32) -> i32 {
    if revenue >= 500 || units >= 15 {
        10
    } else if revenue >= 200 || units >= 8 {
        5
    } else {
        0
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let text: String = build_csv(n);
    let mut rows: Vec<Customer> = Vec::new();
    let mut invalid: i32 = 0;
    let mut cancelled: i32 = 0;
    let mut open: i32 = 0;
    let mut item_chars: i32 = 0;
    for line in text.lines() {
        let trimmed: String = line.trim().to_string();
        if trimmed.len() > 0 {
            let mut parts: Vec<String> = Vec::new();
            for part in trimmed.split(',') {
                parts.push(part.trim().to_string());
            }
            if parts.len() == 5 && parts[0].as_str() != "customer" {
                let qty: i32 = parse_i32(&parts[2], -999999);
                let price: i32 = parse_i32(&parts[3], -999999);
                if qty == -999999 || price == -999999 || qty <= 0 || price < 0 {
                    invalid += 1;
                } else if parts[4].as_str() == "cancel" {
                    cancelled += 1;
                } else {
                    let amount: i32 = qty * price;
                    let idx: i32 = customer_idx(&rows, &parts[0]);
                    if idx < 0 {
                        let cust: Customer = Customer {
                            name: parts[0].clone(),
                            orders: 1,
                            units: qty,
                            revenue: amount,
                            min_order: amount,
                            max_order: amount,
                        };
                        rows.push(cust);
                    } else {
                        let mut row: Customer = rows[idx as usize].clone();
                        row.orders += 1;
                        row.units += qty;
                        row.revenue += amount;
                        if amount < row.min_order {
                            row.min_order = amount;
                        }
                        if amount > row.max_order {
                            row.max_order = amount;
                        }
                        rows[idx as usize] = row;
                    }
                    if parts[4].as_str() == "open" {
                        open += 1;
                    }
                    item_chars += parts[1].len() as i32;
                }
            } else if parts[0].as_str() != "customer" {
                invalid += 1;
            }
        }
    }
    sort_customers(&mut rows);
    let mut total: i32 = 0;
    let mut units: i32 = 0;
    let mut discount: i32 = 0;
    let mut name_chars: i32 = 0;
    let mut min_order: i32 = 1000000;
    let mut max_order: i32 = 0;
    let mut top_revenue: i32 = 0;
    for row in rows.iter() {
        total += row.revenue;
        units += row.units;
        discount += row.revenue * discount_for(row.revenue, row.units) / 100;
        name_chars += row.name.len() as i32;
        if row.min_order < min_order {
            min_order = row.min_order;
        }
        if row.max_order > max_order {
            max_order = row.max_order;
        }
        if row.revenue > top_revenue {
            top_revenue = row.revenue;
        }
    }
    rows.len() as i32 * 1000000
        + total * 100
        + units * 17
        + discount * 13
        + open * 1000
        + cancelled * 500
        + invalid * 100
        + item_chars * 7
        + name_chars * 11
        + min_order * 3
        + max_order * 5
        + top_revenue
        + n
}

#[no_mangle]
pub extern "C" fn test_orders() -> i32 {
    if run(5) == 3052191 { 0 } else { 1 }
}
