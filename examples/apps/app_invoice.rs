// T2-App: Rechnung mit Positionen, Steuersaetzen, Rabatt, Versand und
// Rundung. Positionen werden summiert, Steuer je Satz getrennt ausgewiesen.
use std::collections::BTreeMap;

#[derive(Clone)]
struct Item {
    desc: String,
    qty: i32,
    unit: i32,
    tax_bp: i32,
}

fn make_item(id: i32, base: i32) -> Item {
    let desc: String = format!("item{}", id);
    let qty: i32 = 1 + (id * 3 + base) % 7;
    let unit: i32 = 10 + (id * 17 + base * 3) % 80;
    let tax_bp: i32 = if id % 3 == 0 {
        700
    } else if id % 3 == 1 {
        1900
    } else {
        0
    };
    Item {
        desc: desc,
        qty: qty,
        unit: unit,
        tax_bp: tax_bp,
    }
}

fn build_items(n: i32) -> Vec<Item> {
    let base: i32 = if n < 0 { -n } else { n };
    let count: i32 = 3 + base % 4;
    let mut out: Vec<Item> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let item: Item = make_item(i, base);
        out.push(item);
        i += 1;
    }
    out
}

fn add_tax(map: &mut BTreeMap<String, i32>, key: &String, amount: i32) {
    let mut old: i32 = 0;
    let mut found: bool = false;
    for (k, v) in &*map {
        if k.as_str() == key.as_str() {
            old = *v;
            found = true;
        }
    }
    map.insert(key.clone(), if found { old + amount } else { amount });
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let items: Vec<Item> = build_items(n);
    let mut subtotal: i32 = 0;
    let mut tax_total: i32 = 0;
    let mut desc_chars: i32 = 0;
    let mut units: i32 = 0;
    let mut min_line: i32 = 1000000;
    let mut max_line: i32 = 0;
    let mut taxes: BTreeMap<String, i32> = BTreeMap::new();
    for item in items.iter() {
        let line: i32 = item.qty * item.unit;
        subtotal += line;
        units += item.qty;
        desc_chars += item.desc.len() as i32;
        if line < min_line {
            min_line = line;
        }
        if line > max_line {
            max_line = line;
        }
        let tax: i32 = line * item.tax_bp / 10000;
        tax_total += tax;
        let key: String = format!("bp{}", item.tax_bp);
        add_tax(&mut taxes, &key, tax);
    }
    let mut discount: i32 = 0;
    if subtotal >= 200 {
        discount = subtotal * 5 / 100;
    } else if subtotal >= 100 {
        discount = subtotal * 2 / 100;
    }
    let net: i32 = subtotal - discount;
    let shipping: i32 = if net >= 500 { 0 } else { 15 };
    let total: i32 = net + tax_total + shipping;
    let rounded: i32 = ((total + 2) / 5) * 5;
    let status: i32 = if n < 0 {
        2
    } else if n % 3 == 0 {
        0
    } else {
        1
    };
    let mut receipt: String = String::new();
    let header: String = format!("invoice items={} net={} tax={} ship={} total={}", items.len(), net, tax_total, shipping, rounded);
    receipt.push_str(header.as_str());
    for (k, v) in &taxes {
        let part: String = format!(";{}={}", k, *v);
        receipt.push_str(part.as_str());
    }
    let mut tax_sum: i32 = 0;
    let mut tax_key_chars: i32 = 0;
    for (k, v) in &taxes {
        tax_sum += *v;
        tax_key_chars += k.len() as i32 * *v;
    }
    items.len() as i32 * 1000000
        + subtotal * 100
        + discount * 37
        + tax_total * 23
        + tax_sum * 19
        + shipping * 17
        + rounded * 13
        + status * 11
        + units * 7
        + desc_chars * 5
        + min_line * 3
        + max_line
        + tax_key_chars
        + receipt.len() as i32 * 29
        + n
}

#[no_mangle]
pub extern "C" fn test_invoice() -> i32 {
    if run(5) == 4073725 { 0 } else { 1 }
}
