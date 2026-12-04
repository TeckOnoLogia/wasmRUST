// T2-App: CSV-Auswertung (Header, Split, Filter, Summen, Sortierung).
struct Row {
    name: String,
    cat: String,
    qty: i32,
    price: i32,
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

fn parse_rows(text: &String) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for line in text.lines() {
        let t: String = line.trim().to_string();
        if t.len() > 0 {
            let mut parts: Vec<String> = Vec::new();
            for p in t.split(',') {
                parts.push(p.trim().to_string());
            }
            if parts.len() == 4 && parts[0].as_str() != "name" {
                let name: String = parts[0].clone();
                let cat: String = parts[1].clone();
                let qty: i32 = parse_i32(&parts[2], 0);
                let price: i32 = parse_i32(&parts[3], 0);
                rows.push(Row { name: name, cat: cat, qty: qty, price: price });
            }
        }
    }
    rows
}

fn build_csv(n: i32) -> String {
    if n < 0 {
        String::from("name,cat,qty,price\nhammer,tool,3,12\nwrench,tool,4,9\nscrew,tool,10,1\n")
    } else if n < 3 {
        String::from("name,cat,qty,price\napple,food,10,2\npear,food,6,3\nbread,food,4,5\n")
    } else {
        String::from("name,cat,qty,price\nrustbook,book,2,30\nnovel,book,1,25\nhammer,tool,3,12\napple,food,10,2\npen,book,20,1\n")
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let text: String = build_csv(n);
    let rows: Vec<Row> = parse_rows(&text);
    let filter: String = if n < 0 {
        String::from("tool")
    } else if n < 3 {
        String::from("food")
    } else {
        String::from("book")
    };
    let mut sum_all: i32 = 0;
    let mut sum_filtered: i32 = 0;
    let mut qty_total: i32 = 0;
    let mut max_value: i32 = 0;
    let mut expensive: i32 = 0;
    let mut tools: i32 = 0;
    let mut foods: i32 = 0;
    let mut books: i32 = 0;
    let mut names: Vec<String> = Vec::new();
    for r in rows.iter() {
        let v: i32 = r.qty * r.price;
        sum_all += v;
        qty_total += r.qty;
        if v > max_value {
            max_value = v;
        }
        if r.price >= 20 {
            expensive += 1;
        }
        if r.cat.as_str() == filter.as_str() {
            sum_filtered += v;
        }
        if r.cat.as_str() == "tool" {
            tools += 1;
        } else if r.cat.as_str() == "food" {
            foods += 1;
        } else {
            books += 1;
        }
        names.push(r.name.clone());
    }
    names.sort();
    let mut name_chars: i32 = 0;
    for nm in names.iter() {
        name_chars += nm.len() as i32;
    }
    rows.len() as i32 * 100000
        + sum_all * 10
        + sum_filtered * 3
        + qty_total * 100
        + max_value * 7
        + expensive * 11
        + names.len() as i32 * 13
        + name_chars
        + (tools * 2 + foods * 3 + books * 5) * 17
        + n
}
