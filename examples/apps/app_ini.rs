// T2-App: INI-/Config-Parser mit Sections, Kommentaren, Duplikaten und Defaults.
struct Entry {
    section: String,
    key: String,
    value: String,
}

struct Ini {
    entries: Vec<Entry>,
}

impl Ini {
    fn parse(text: &String) -> Ini {
        let mut entries: Vec<Entry> = Vec::new();
        let mut section: String = String::from("");
        for line in text.lines() {
            let t: String = line.trim().to_string();
            if t.len() > 0 && !t.starts_with("#") && !t.starts_with(";") {
                if t.starts_with("[") && t.ends_with("]") {
                    let inner: String = t[1..t.len() - 1].to_string();
                    section = inner;
                } else if let Some((k, v)) = t.split_once('=') {
                    let key: String = k.trim().to_string();
                    let value: String = v.trim().to_string();
                    entries.push(Entry { section: section.clone(), key: key, value: value });
                }
            }
        }
        Ini { entries: entries }
    }

    fn get_int(&self, section: &String, key: &String, def: i32) -> i32 {
        let mut out: i32 = def;
        let mut found: bool = false;
        for e in self.entries.iter() {
            if e.section.as_str() == section.as_str() && e.key.as_str() == key.as_str() {
                out = parse_i32(&e.value, def);
                found = true;
            }
        }
        if found { out } else { def }
    }

    fn get_str(&self, section: &String, key: &String) -> String {
        let mut out: String = String::from("");
        for e in self.entries.iter() {
            if e.section.as_str() == section.as_str() && e.key.as_str() == key.as_str() {
                out = e.value.clone();
            }
        }
        out
    }

    fn count_section(&self, section: &String) -> i32 {
        let mut c: i32 = 0;
        for e in self.entries.iter() {
            if e.section.as_str() == section.as_str() {
                c += 1;
            }
        }
        c
    }

    fn sum_section(&self, section: &String) -> i32 {
        let mut s: i32 = 0;
        for e in self.entries.iter() {
            if e.section.as_str() == section.as_str() {
                s += parse_i32(&e.value, 0);
            }
        }
        s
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

fn build_ini(n: i32) -> String {
    if n < 0 {
        String::from("[net]\nhost=10.0.0.1\nport=8080\n[ui]\nwidth=800\nheight=600\n")
    } else if n < 3 {
        String::from("# cfg\n[db]\nhost=db.local\nport=5432\nport=5433\n[app]\nname=demo\nretries=3\n")
    } else {
        String::from("[a]\nx = -5\ny=10\n[a]\nx=7\n[empty]\n")
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let text: String = build_ini(n);
    let ini: Ini = Ini::parse(&text);
    let net: String = String::from("net");
    let ui: String = String::from("ui");
    let db: String = String::from("db");
    let app: String = String::from("app");
    let a: String = String::from("a");
    let port: String = String::from("port");
    let width: String = String::from("width");
    let height: String = String::from("height");
    let host: String = String::from("host");
    let missing: String = String::from("missing");
    let retries: String = String::from("retries");
    let kx: String = String::from("x");
    let ky: String = String::from("y");
    let h1: String = ini.get_str(&net, &host);
    let h2: String = ini.get_str(&db, &host);
    let entries: i32 = ini.entries.len() as i32;
    let score: i32 = entries * 100000
        + ini.count_section(&net) * 10000
        + ini.count_section(&ui) * 10000
        + ini.count_section(&db) * 1000
        + ini.count_section(&app) * 1000
        + ini.count_section(&a) * 100
        + ini.get_int(&net, &port, 0)
        + ini.get_int(&ui, &width, 0) * 3
        + ini.get_int(&ui, &height, 0) * 7
        + ini.get_int(&db, &port, 0) * 11
        + ini.get_int(&app, &retries, 0) * 13
        + ini.get_int(&a, &kx, 0) * 17
        + ini.get_int(&a, &ky, 0) * 19
        + ini.get_int(&a, &missing, 42) * 23
        + h1.len() as i32 * 29
        + h2.len() as i32 * 31
        + ini.sum_section(&a) * 37
        + n;
    score + 0
}
