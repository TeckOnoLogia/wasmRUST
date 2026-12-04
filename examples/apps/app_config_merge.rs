// T2-App: Config-Merge (INI-artig) mit Sections, Overrides, Defaults und
// Entfernen von Schluesseln. BTreeMap liefert deterministische Sortierung.
use std::collections::BTreeMap;

struct Config {
    map: BTreeMap<String, String>,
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

impl Config {
    fn new() -> Config {
        Config { map: BTreeMap::new() }
    }

    fn set(&mut self, key: &String, value: &String) {
        self.map.insert(key.clone(), value.clone());
    }

    fn remove_key(&mut self, key: &String) {
        self.map.remove(key);
    }

    fn get(&self, key: &String) -> String {
        let mut out: String = String::new();
        for (k, v) in &self.map {
            if k.as_str() == key.as_str() {
                out = v.clone();
            }
        }
        out
    }

    fn get_int(&self, key: &String, def: i32) -> i32 {
        let text: String = self.get(key);
        if text.len() == 0 { def } else { parse_i32(&text, def) }
    }

    fn merge(&mut self, other: &Config) {
        for (k, v) in &other.map {
            self.map.insert(k.clone(), v.clone());
        }
    }

    fn key_chars(&self) -> i32 {
        let mut n: i32 = 0;
        for (k, _v) in &self.map {
            n += k.len() as i32;
        }
        n
    }

    fn value_chars(&self) -> i32 {
        let mut n: i32 = 0;
        for (_k, v) in &self.map {
            n += v.len() as i32;
        }
        n
    }

    fn count_prefix(&self, prefix: &String) -> i32 {
        let mut n: i32 = 0;
        for (k, _v) in &self.map {
            if k.starts_with(prefix.as_str()) {
                n += 1;
            }
        }
        n
    }
}

fn parse_into(text: &String, cfg: &mut Config) {
    let mut section: String = String::from("root");
    for line in text.lines() {
        let t: String = line.trim().to_string();
        if t.len() > 0 && !t.starts_with("#") && !t.starts_with(";") {
            if t.starts_with("[") && t.ends_with("]") {
                section = t[1..t.len() - 1].to_string();
            } else if let Some((k, v)) = t.split_once('=') {
                let key: String = format!("{}.{}", section, k.trim());
                let value: String = v.trim().to_string();
                cfg.set(&key, &value);
            }
        }
    }
}

fn build_base(_n: i32) -> String {
    String::from("[server]\nhost=localhost\nport=8080\ntimeout=30\n[ui]\ntheme=light\nlang=en\n[db]\npool=4\n")
}

fn build_override(n: i32) -> String {
    if n < 0 {
        String::from("[server]\nport=8181\n[ui]\ntheme=dark\n")
    } else if n < 3 {
        String::from("[server]\nport=9090\ntimeout=45\n[db]\nurl=prod\n")
    } else {
        String::from("[server]\nhost=0.0.0.0\nport=7000\n[ui]\ntheme=blue\nlang=de\n")
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base_text: String = build_base(n);
    let override_text: String = build_override(n);
    let mut base: Config = Config::new();
    let mut over: Config = Config::new();
    parse_into(&base_text, &mut base);
    parse_into(&override_text, &mut over);
    base.merge(&over);
    let lang_key: String = String::from("ui.lang");
    let db_url_key: String = String::from("db.url");
    if n % 2 == 0 {
        base.remove_key(&lang_key);
    }
    if n > 3 {
        base.remove_key(&db_url_key);
    }
    let host: String = String::from("server.host");
    let port: String = String::from("server.port");
    let timeout: String = String::from("server.timeout");
    let theme: String = String::from("ui.theme");
    let pool: String = String::from("db.pool");
    let theme_value: String = base.get(&theme);
    let server_prefix: String = String::from("server.");
    let ui_prefix: String = String::from("ui.");
    base.map.len() as i32 * 100000
        + base.get_int(&port, 0) * 101
        + base.get_int(&timeout, 10) * 37
        + base.get_int(&pool, 2) * 29
        + base.get_int(&host, 0) * 3
        + theme_value.len() as i32 * 13
        + base.key_chars() * 5
        + base.value_chars() * 7
        + base.count_prefix(&server_prefix) * 17
        + base.count_prefix(&ui_prefix) * 19
        + n
}
