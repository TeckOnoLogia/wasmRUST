// T2-App: Kontaktbuch mit Gruppen, Dublettenfilter, Score-Auswertung und
// CSV-Bulkimport. Gruppierung laeuft ueber BTreeMap-Entry-Ketten
// (entry(..).and_modify(..).or_insert(..)); grosse Importe bauen den Puffer
// als lokalen String mit push_str auf (amortisiert seit den P0-Fixes).
use std::collections::BTreeMap;

#[derive(Clone)]
struct Contact {
    name: String,
    group: String,
    score: i32,
}

fn group_name(id: i32) -> String {
    if id == 0 {
        String::from("team-a")
    } else if id == 1 {
        String::from("team-b")
    } else if id == 2 {
        String::from("T Team-C ")
    } else {
        String::from(" team-d ")
    }
}

fn normalize(raw: &String) -> String {
    raw.trim().to_lowercase()
}

fn make_contacts(base: i32) -> Vec<Contact> {
    let count: i32 = 9 + base % 7;
    let mut out: Vec<Contact> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let raw: String = group_name((i * 3 + base) % 4);
        let group: String = normalize(&raw);
        let name: String = format!("user-{}", (i * 5 + base) % 11);
        let score: i32 = (i * 29 + base * 13) % 90;
        out.push(Contact {
            name: name,
            group: group,
            score: score,
        });
        i += 1;
    }
    out
}

fn bulk_import(size: i32) -> i32 {
    let mut text: String = String::new();
    let chunk: String = String::from("user:team-a;");
    let mut pushes: i32 = 0;
    while (text.len() as i32) < size {
        text.push_str(&chunk);
        pushes += 1;
    }
    text.len() as i32 + pushes * 9 * 3 + pushes * 7
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = if n < 0 { -n } else { n };
    let contacts: Vec<Contact> = make_contacts(base);
    let mut group_counts: BTreeMap<String, i32> = BTreeMap::new();
    let mut group_scores: BTreeMap<String, i32> = BTreeMap::new();
    let mut seen: BTreeMap<String, i32> = BTreeMap::new();
    let mut owners: BTreeMap<String, String> = BTreeMap::new();
    let mut directory: String = String::new();
    let mut score_sum: i32 = 0;
    let mut max_score: i32 = 0;
    let mut high_scores: i32 = 0;
    let mut name_chars: i32 = 0;
    let mut i: i32 = 0;
    while i < contacts.len() as i32 {
        let c: Contact = contacts[i as usize].clone();
        let g: String = c.group.clone();
        let nm: String = c.name.clone();
        group_counts.entry(g.clone()).and_modify(|v| { *v += 1; }).or_insert(1);
        group_scores.entry(g.clone()).and_modify(|v| { *v += c.score; }).or_insert(c.score);
        seen.entry(nm.clone()).and_modify(|v| { *v += 1; }).or_insert(1);
        owners.entry(g.clone()).or_insert(nm.clone());
        directory.push_str(&nm);
        directory.push('@');
        directory.push_str(&g);
        directory.push(';');
        score_sum += c.score;
        if c.score > max_score {
            max_score = c.score;
        }
        if c.score >= 70 {
            high_scores += 1;
        }
        name_chars += nm.len() as i32;
        i += 1;
    }
    let count: i32 = contacts.len() as i32;
    let unique: i32 = seen.len() as i32;
    let duplicates: i32 = count - unique;
    let mut group_chars: i32 = 0;
    let mut group_score_sum: i32 = 0;
    let mut top_count: i32 = 0;
    let mut top_len: i32 = 0;
    for (k, v) in &group_counts {
        group_chars += k.len() as i32 * *v;
        if *v > top_count {
            top_count = *v;
            top_len = k.len() as i32;
        }
    }
    for (k, v) in &group_scores {
        group_score_sum += *v + k.len() as i32;
    }
    let mut owner_chars: i32 = 0;
    for (k, v) in &owners {
        owner_chars += k.len() as i32 + v.len() as i32;
    }
    let avg_score: i32 = if count > 0 { score_sum / count } else { 0 };
    let import_size: i32 = 40 + base % 40;
    let bulk: i32 = bulk_import(import_size);
    count * 1000000
        + unique * 100000
        + duplicates * 10000
        + score_sum * 100
        + max_score * 37
        + high_scores * 29
        + avg_score * 23
        + group_counts.len() as i32 * 19
        + group_chars * 13
        + group_score_sum * 7
        + top_count * 41
        + top_len * 43
        + owner_chars * 31
        + name_chars * 17
        + directory.len() as i32 * 11
        + bulk
        + n
}

#[no_mangle]
pub extern "C" fn stress_import(size: i32) -> i32 {
    bulk_import(size)
}

#[no_mangle]
pub extern "C" fn test_contacts() -> i32 {
    let a: String = group_name(0);
    if a != "team-a" {
        return 1;
    }
    let b: String = normalize(&String::from("  Team-C  "));
    if b != "team-c" {
        return 2;
    }
    if bulk_import(120) != 460 {
        return 3;
    }
    if run(5) == 15213333 {
        0
    } else {
        1
    }
}
