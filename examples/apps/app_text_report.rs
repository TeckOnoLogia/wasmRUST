// T2-App: Textstatistik mit Zeilen, Wörtern, Frequenzen, Top-N und Satzzeichen.
use std::collections::BTreeMap;

struct Report {
    lines: i32,
    words: i32,
    chars: i32,
    vowels: i32,
    unique: i32,
    top: i32,
    top_len: i32,
    longest: i32,
    max_line_words: i32,
    punct: i32,
    letters: i32,
}

fn is_vowel(c: i32) -> bool {
    c == 97 || c == 101 || c == 105 || c == 111 || c == 117
}

fn analyze(text: &String) -> Report {
    let mut r: Report = Report {
        lines: 0,
        words: 0,
        chars: 0,
        vowels: 0,
        unique: 0,
        top: 0,
        top_len: 0,
        longest: 0,
        max_line_words: 0,
        punct: 0,
        letters: 0,
    };
    r.lines = text.lines().count() as i32;
    for line in text.lines() {
        let mut lw: i32 = 0;
        for w in line.split_whitespace() {
            lw += 1;
            r.words += 1;
            let l: i32 = w.len() as i32;
            r.chars += l;
            if l > r.longest {
                r.longest = l;
            }
            for ch in w.chars() {
                let c: i32 = ch as i32;
                if is_vowel(c) {
                    r.vowels += 1;
                }
                if ch.is_ascii_alphabetic() {
                    r.letters += 1;
                }
                if !ch.is_ascii_alphanumeric() && !ch.is_ascii_whitespace() {
                    r.punct += 1;
                }
            }
        }
        if lw > r.max_line_words {
            r.max_line_words = lw;
        }
    }
    let mut freq: BTreeMap<String, i32> = BTreeMap::new();
    for w in text.split_whitespace() {
        let k: String = w.to_lowercase();
        let mut old: i32 = 0;
        let mut found: bool = false;
        for (kk, vv) in &freq {
            if kk.as_str() == k.as_str() {
                old = *vv;
                found = true;
            }
        }
        if found {
            freq.insert(k, old + 1);
        } else {
            freq.insert(k, 1);
        }
    }
    r.unique = freq.len() as i32;
    for (k, v) in &freq {
        if *v > r.top {
            r.top = *v;
            r.top_len = k.len() as i32;
        } else if *v == r.top && r.top > 0 && (k.len() as i32) > r.top_len {
            r.top_len = k.len() as i32;
        }
    }
    r
}

fn build_text(n: i32) -> String {
    if n < 0 {
        String::from("Rust is fast.\nWasm is small.\nRust and wasm.")
    } else if n < 3 {
        String::from("the quick brown fox jumps over the lazy dog.\nthe dog barks; the fox runs.\nRust and wasm compile fast!")
    } else {
        String::from("wasm rust wasm compiler\nwasm test rust wasm\ncompiler test wasm rust\nrust wasm compiler test wasm")
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let text: String = build_text(n);
    let r: Report = analyze(&text);
    r.lines * 100000
        + r.words * 1000
        + r.chars * 10
        + r.vowels * 3
        + r.unique * 7
        + r.top * 11
        + r.top_len * 13
        + r.longest * 17
        + r.max_line_words * 19
        + r.punct * 23
        + r.letters * 29
        + n
}
