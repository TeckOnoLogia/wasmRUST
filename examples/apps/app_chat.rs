// T2-App: Chat-/Nachrichtenaggregation. Nachrichten werden klassifiziert,
// Woerter/Zeichen/Befehle/Mentions/Tags gezaehlt und pro Benutzer aggregiert.
use std::collections::BTreeMap;

#[derive(Clone)]
struct Message {
    user: String,
    text: String,
    kind: i32,
}

fn make_messages(n: i32) -> Vec<Message> {
    let base: i32 = if n < 0 { -n } else { n };
    let count: i32 = 8 + base % 5;
    let mut texts: Vec<String> = Vec::new();
    texts.push(String::from("hallo team"));
    texts.push(String::from("/join dev"));
    texts.push(String::from("/msg u2 bitte pruefen"));
    texts.push(String::from("@u1 siehe #rust"));
    texts.push(String::from("build ist gruen"));
    texts.push(String::from("/topic roadmap"));
    texts.push(String::from("#wasm #rust"));
    texts.push(String::from("danke fuer die hilfe"));
    let mut out: Vec<Message> = Vec::new();
    let mut i: i32 = 0;
    while i < count {
        let user: String = format!("u{}", (i + base) % 4);
        let text: String = texts[((i * 3 + base) % 8) as usize].clone();
        let kind: i32 = if text.starts_with('/') {
            1
        } else if text.contains('@') {
            2
        } else if text.contains('#') {
            3
        } else {
            0
        };
        out.push(Message {
            user: user,
            text: text,
            kind: kind,
        });
        i += 1;
    }
    out
}

fn add_count(map: &mut BTreeMap<String, i32>, key: &String) {
    let mut old: i32 = 0;
    let mut found: bool = false;
    for (k, v) in &*map {
        if k.as_str() == key.as_str() {
            old = *v;
            found = true;
        }
    }
    map.insert(key.clone(), if found { old + 1 } else { 1 });
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let messages: Vec<Message> = make_messages(n);
    let mut users: BTreeMap<String, i32> = BTreeMap::new();
    let mut commands: BTreeMap<String, i32> = BTreeMap::new();
    let mut words: i32 = 0;
    let mut chars: i32 = 0;
    let mut cmd_count: i32 = 0;
    let mut mentions: i32 = 0;
    let mut tags: i32 = 0;
    let mut longest: i32 = 0;
    let mut text_chars: i32 = 0;
    let mut transcript: String = String::new();
    for m in messages.iter() {
        let user: String = m.user.clone();
        let text: String = m.text.clone();
        add_count(&mut users, &user);
        chars += user.len() as i32;
        text_chars += text.len() as i32;
        transcript.push_str(&format!("{}:{};", user, text.len() as i32));
        if m.kind == 1 {
            cmd_count += 1;
        }
        for w in text.split_whitespace() {
            words += 1;
            if w.len() as i32 > longest {
                longest = w.len() as i32;
            }
            if w.starts_with('@') {
                mentions += 1;
            }
            if w.starts_with('#') {
                tags += 1;
            }
        }
        if m.kind == 1 {
            add_count(&mut commands, &text);
        }
    }
    let mut user_sum: i32 = 0;
    let mut user_chars: i32 = 0;
    let mut top_user: i32 = 0;
    for (k, v) in &users {
        user_sum += *v;
        user_chars += k.len() as i32 * *v;
        if *v > top_user {
            top_user = *v;
        }
    }
    let mut cmd_sum: i32 = 0;
    for (k, v) in &commands {
        cmd_sum += k.len() as i32 * *v;
    }
    messages.len() as i32 * 1000000
        + user_sum * 100000
        + user_chars * 1000
        + words * 100
        + chars * 7
        + text_chars * 3
        + cmd_count * 37
        + mentions * 29
        + tags * 23
        + longest * 19
        + cmd_sum * 11
        + commands.len() as i32 * 13
        + transcript.len() as i32 * 5
        + top_user * 17
        + n
}

#[no_mangle]
pub extern "C" fn test_chat() -> i32 {
    if run(5) == 8819796 { 0 } else { 1 }
}
