// T2-App: Template-Engine mit {{platzhaltern}}, Variablenmap, fehlenden
// Werten, Validierung und einer kurzen Textstatistik.
use std::collections::BTreeMap;

fn var_value(vars: &BTreeMap<String, String>, key: &String) -> String {
    let mut out: String = String::new();
    for (k, v) in vars {
        if k.as_str() == key.as_str() {
            out = v.clone();
        }
    }
    out
}

struct Rendered {
    text: String,
    missing: i32,
    replaced: i32,
}

fn render(template: &String, vars: &BTreeMap<String, String>) -> Rendered {
    let mut chars: Vec<i32> = Vec::new();
    for c in template.chars() {
        chars.push(c as i32);
    }
    let mut out: String = String::new();
    let mut i: i32 = 0;
    let mut missing: i32 = 0;
    let mut replaced: i32 = 0;
    while i < chars.len() as i32 {
        let c: i32 = chars[i as usize];
        if c == 123 && i + 1 < chars.len() as i32 && chars[(i + 1) as usize] == 123 {
            let mut j: i32 = i + 2;
            let mut key: String = String::new();
            while j + 1 < chars.len() as i32 {
                if chars[j as usize] == 125 && chars[(j + 1) as usize] == 125 {
                    break;
                }
                key.push((chars[j as usize] as u8) as char);
                j += 1;
            }
            if j + 1 < chars.len() as i32 {
                let value: String = var_value(vars, &key);
                if value.len() == 0 {
                    missing += 1;
                    out.push('?');
                } else {
                    out.push_str(value.as_str());
                    replaced += 1;
                }
                i = j + 2;
            } else {
                out.push((c as u8) as char);
                i += 1;
            }
        } else {
            out.push((c as u8) as char);
            i += 1;
        }
    }
    Rendered {
        text: out,
        missing: missing,
        replaced: replaced,
    }
}

fn build_template(n: i32) -> String {
    if n < 0 {
        String::from("Hallo {{name}}, Rolle {{role}}.")
    } else if n < 3 {
        String::from("Hallo {{name}}! Ihr Limit ist {{limit}} und Code {{code}}.\nBitte {{missing}} pruefen.")
    } else {
        String::from("{{name}}/{{role}}/{{limit}}; {{name}} hat {{count}} Tasks und {{missing}} offen.")
    }
}

fn count_char(text: &String, needle: char) -> i32 {
    let mut n: i32 = 0;
    for c in text.chars() {
        if c == needle {
            n += 1;
        }
    }
    n
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let template: String = build_template(n);
    let mut vars: BTreeMap<String, String> = BTreeMap::new();
    vars.insert(String::from("name"), String::from("Ada"));
    vars.insert(String::from("role"), String::from("engineer"));
    let limit: String = format!("{}", 10 + n * 3);
    vars.insert(String::from("limit"), limit);
    let code: String = format!("A{}", (n + 7) % 5);
    vars.insert(String::from("code"), code);
    let count: String = format!("{}", 2 + (n + 5) % 4);
    vars.insert(String::from("count"), count);

    let result: Rendered = render(&template, &vars);
    let rendered: String = result.text;
    let placeholders: i32 = count_char(&template, '{') / 2;
    let lines: i32 = template.lines().count() as i32;
    let words: i32 = template.split_whitespace().count() as i32;
    let mut key_chars: i32 = 0;
    for (k, _v) in &vars {
        key_chars += k.len() as i32;
    }
    let mut upper: i32 = 0;
    for c in rendered.chars() {
        if c.is_ascii_uppercase() {
            upper += 1;
        }
    }
    let mut punctuation: i32 = 0;
    for c in rendered.chars() {
        if !c.is_ascii_alphanumeric() && !c.is_ascii_whitespace() {
            punctuation += 1;
        }
    }
    result.replaced * 1000000
        + result.missing * 100000
        + rendered.len() as i32 * 1000
        + placeholders * 700
        + lines * 500
        + words * 300
        + key_chars * 30
        + upper * 7
        + punctuation * 3
        + n
}

#[no_mangle]
pub extern "C" fn test_template() -> i32 {
    if run(5) == 5152801 { 0 } else { 1 }
}
