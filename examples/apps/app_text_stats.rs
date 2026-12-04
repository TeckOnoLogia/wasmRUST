use std::collections::BTreeMap;

struct TextStats {
    words: i32,
    chars: i32,
    vowels: i32,
    longest: i32,
}

fn is_space(c: i32) -> bool {
    c == 32 || c == 9 || c == 10 || c == 13
}

fn is_vowel(c: i32) -> bool {
    c == 97 || c == 101 || c == 105 || c == 111 || c == 117
}

fn analyze(s: &String) -> TextStats {
    let mut st: TextStats = TextStats {
        words: 0,
        chars: 0,
        vowels: 0,
        longest: 0,
    };
    let mut cur: i32 = 0;
    let mut inw: bool = false;
    for ch in s.chars() {
        let c: i32 = ch as i32;
        st.chars = st.chars + 1;
        if is_vowel(c) {
            st.vowels = st.vowels + 1;
        }
        if is_space(c) {
            if inw {
                st.words = st.words + 1;
                if cur > st.longest {
                    st.longest = cur;
                }
            }
            inw = false;
            cur = 0;
        } else {
            inw = true;
            cur = cur + 1;
        }
    }
    if inw {
        st.words = st.words + 1;
        if cur > st.longest {
            st.longest = cur;
        }
    }
    st
}

fn build_text(n: i32) -> String {
    let mut s: String = String::from("rust wasm compiler rust test");
    if n > 3 {
        s.push_str(" rust");
    }
    s
}

fn longest_key_len(m: &BTreeMap<String, i32>) -> i32 {
    let mut best: i32 = 0;
    for (k, v) in m {
        let kl: i32 = k.len() as i32;
        let vl: i32 = *v;
        let score: i32 = kl + vl;
        if score > best {
            best = score;
        }
    }
    best
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = build_text(n);
    let st: TextStats = analyze(&s);
    let mut freq: BTreeMap<String, i32> = BTreeMap::new();
    for w in s.split(" ") {
        if w.len() > 0 {
            let key: String = w.to_string();
            let mut found: bool = false;
            let mut old: i32 = 0;
            for (k, v) in &freq {
                if *k == key {
                    found = true;
                    old = *v;
                }
            }
            if found {
                freq.insert(key, old + 1);
            } else {
                freq.insert(key, 1);
            }
        }
    }
    let mut top: i32 = 0;
    for (k, v) in &freq {
        let _kl: i32 = k.len() as i32;
        if *v > top {
            top = *v;
        }
    }
    let spread: i32 = longest_key_len(&freq);
    let mlen: i32 = freq.len() as i32;
    let mut score: i32 = 0;
    score = score + st.words * 1000;
    score = score + st.chars * 10;
    score = score + st.vowels * 3;
    score = score + st.longest;
    score = score + top * 7;
    score = score + spread * 11;
    score = score + mlen * 13;
    score + n
}
