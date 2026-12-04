// T2-App: Staffelpreise, Mengenrabatt, Steuer, Rundung und Belegformat.
// Drei Angebote pro Lauf; Min/Max/Summe und Textlaengen bilden die Checksumme.
#[derive(Clone)]
struct Tier {
    limit: i32,
    unit: i32,
}

#[derive(Clone)]
struct Quote {
    units: i32,
    net: i32,
    tax: i32,
    total: i32,
    rounded: i32,
    receipt: String,
}

fn make_tiers() -> Vec<Tier> {
    let mut tiers: Vec<Tier> = Vec::new();
    tiers.push(Tier { limit: 10, unit: 100 });
    tiers.push(Tier { limit: 30, unit: 90 });
    tiers.push(Tier { limit: 60, unit: 75 });
    tiers.push(Tier { limit: 100, unit: 60 });
    tiers
}

fn price_for(units: i32, tiers: &Vec<Tier>) -> i32 {
    let mut remaining: i32 = units;
    let mut prev: i32 = 0;
    let mut total: i32 = 0;
    let mut i: i32 = 0;
    while i < tiers.len() as i32 && remaining > 0 {
        let tier: Tier = tiers[i as usize].clone();
        let cap: i32 = tier.limit - prev;
        let take: i32 = if remaining < cap { remaining } else { cap };
        total += take * tier.unit;
        remaining -= take;
        prev = tier.limit;
        i += 1;
    }
    if remaining > 0 {
        let last: Tier = tiers[tiers.len() - 1].clone();
        total += remaining * last.unit;
    }
    total
}

fn quote_for(units: i32, tiers: &Vec<Tier>) -> Quote {
    let base: i32 = price_for(units, tiers);
    let mut discount: i32 = 0;
    if units >= 50 {
        discount = base * 12 / 100;
    } else if units >= 20 {
        discount = base * 6 / 100;
    }
    let net: i32 = base - discount;
    let tax: i32 = net * 7 / 100;
    let gross: i32 = net + tax;
    let rounded: i32 = ((gross + 2) / 5) * 5;
    let receipt: String = format!("qty={} net={} tax={} total={}", units, net, tax, rounded);
    Quote {
        units: units,
        net: net,
        tax: tax,
        total: gross,
        rounded: rounded,
        receipt: receipt,
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let tiers: Vec<Tier> = make_tiers();
    let base: i32 = if n < 0 { -n } else { n };
    let mut quotes: Vec<Quote> = Vec::new();
    let mut i: i32 = 0;
    while i < 3 {
        let units: i32 = 1 + (base * 7 + i * 23) % 95;
        let q: Quote = quote_for(units, &tiers);
        quotes.push(q);
        i += 1;
    }
    let mut net_sum: i32 = 0;
    let mut tax_sum: i32 = 0;
    let mut rounded_sum: i32 = 0;
    let mut min_total: i32 = 1000000;
    let mut max_total: i32 = 0;
    let mut receipt_chars: i32 = 0;
    let mut units_sum: i32 = 0;
    for q in quotes.iter() {
        net_sum += q.net;
        tax_sum += q.tax;
        rounded_sum += q.rounded;
        units_sum += q.units;
        receipt_chars += q.receipt.len() as i32;
        if q.rounded < min_total {
            min_total = q.rounded;
        }
        if q.rounded > max_total {
            max_total = q.rounded;
        }
    }
    let rounded_total: i32 = ((net_sum + tax_sum + 2) / 5) * 5;
    quotes.len() as i32 * 100000
        + net_sum * 100
        + tax_sum * 37
        + rounded_sum * 11
        + rounded_total * 7
        + min_total * 5
        + max_total * 3
        + units_sum * 13
        + receipt_chars * 17
        + n
}

#[no_mangle]
pub extern "C" fn test_pricing() -> i32 {
    if run(5) == 1927152 { 0 } else { 1 }
}
