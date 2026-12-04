// T2-App: Produktkatalog mit Preisen/Bestand, Sortierung nach Preis,
// Substring-Suche, Lagerfilter und Kennzahlen (Median, Spannweite).
#[derive(Clone)]
struct Product {
    id: i32,
    name: String,
    price: i32,
    stock: i32,
}

fn base_name(k: i32) -> String {
    if k == 0 {
        String::from("widget")
    } else if k == 1 {
        String::from("gadget")
    } else if k == 2 {
        String::from("cable")
    } else if k == 3 {
        String::from("adapter")
    } else if k == 4 {
        String::from("sensor")
    } else if k == 5 {
        String::from("module")
    } else {
        String::from("bracket")
    }
}

fn make_products(base: i32) -> Vec<Product> {
    let count: i32 = 9 + base % 6;
    let mut items: Vec<Product> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let name: String = format!("{}-{}", base_name((i * 3 + base) % 7), i);
        let price: i32 = 15 + (i * 29 + base * 17) % 180;
        let stock: i32 = (i * 13 + base * 5) % 40;
        items.push(Product {
            id: i,
            name: name,
            price: price,
            stock: stock,
        });
        i += 1;
    }
    items
}

fn sort_by_price(items: &mut Vec<Product>) {
    let mut i: i32 = 1;
    while i < items.len() as i32 {
        let mut j: i32 = i;
        while j > 0 {
            let a: Product = items[(j - 1) as usize].clone();
            let b: Product = items[j as usize].clone();
            let swap: bool = if a.price != b.price {
                a.price > b.price
            } else {
                a.id > b.id
            };
            if swap {
                items[(j - 1) as usize] = b;
                items[j as usize] = a;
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
    let mut items: Vec<Product> = make_products(base);
    sort_by_price(&mut items);
    let query: String = base_name(base % 7);
    let threshold: i32 = 4 + base % 6;
    let mut total_value: i32 = 0;
    let mut price_sum: i32 = 0;
    let mut in_stock: i32 = 0;
    let mut low_stock: i32 = 0;
    let mut match_count: i32 = 0;
    let mut match_value: i32 = 0;
    let mut name_chars: i32 = 0;
    let mut max_stock: i32 = 0;
    let mut i: i32 = 0;
    while i < items.len() as i32 {
        let p: Product = items[i as usize].clone();
        total_value += p.price * p.stock;
        price_sum += p.price;
        if p.stock > 0 {
            in_stock += 1;
        }
        if p.stock <= threshold {
            low_stock += 1;
        }
        if p.stock > max_stock {
            max_stock = p.stock;
        }
        let name: String = p.name.clone();
        if name.contains(query.as_str()) {
            match_count += 1;
            match_value += p.price;
        }
        name_chars += name.len() as i32;
        i += 1;
    }
    let count: i32 = items.len() as i32;
    let median: i32 = items[(count / 2) as usize].price;
    let first: Product = items[0].clone();
    let last: Product = items[(count - 1) as usize].clone();
    let range: i32 = last.price - first.price;
    let avg_price: i32 = price_sum / count;
    let mut same_price: i32 = 0;
    i = 1;
    while i < count {
        let a: Product = items[(i - 1) as usize].clone();
        let b: Product = items[i as usize].clone();
        if a.price == b.price {
            same_price += 1;
        }
        i += 1;
    }
    let mut longest: i32 = 0;
    i = 0;
    while i < count {
        let p: Product = items[i as usize].clone();
        if p.name.len() as i32 > longest {
            longest = p.name.len() as i32;
        }
        i += 1;
    }
    count * 1000000
        + total_value * 10
        + price_sum * 3
        + in_stock * 100
        + low_stock * 53
        + match_count * 37
        + match_value * 19
        + name_chars * 13
        + max_stock * 29
        + median * 41
        + first.price * 7
        + last.price * 11
        + range * 17
        + avg_price * 23
        + same_price * 31
        + longest * 43
        + query.len() as i32 * 47
        + threshold * 59
        + n
}

#[no_mangle]
pub extern "C" fn test_catalog() -> i32 {
    let a: String = base_name(0);
    if a != "widget" {
        return 1;
    }
    if base_name(6) != "bracket" {
        return 2;
    }
    if run(5) == 14375455 {
        0
    } else {
        1
    }
}
