// T2-App: Diff-Statistik. Vergleicht zwei Textversionen zeilen- und
// wortweise: gemeinsames Praefix/Suffix, gleiche/geaenderte Zeilen,
// Wortmengen und Zeichenunterschiede in der ersten abweichenden Zeile.
struct DiffStats {
    lines_a: i32,
    lines_b: i32,
    line_prefix: i32,
    line_suffix: i32,
    line_same: i32,
    line_changed: i32,
    words_a: i32,
    words_b: i32,
    word_prefix: i32,
    word_suffix: i32,
    word_common: i32,
    char_diff: i32,
}

fn collect_lines(text: &String) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        out.push(line.trim().to_string());
    }
    out
}

fn collect_words(text: &String) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        out.push(word.to_string());
    }
    out
}

fn word_exists(words: &Vec<String>, needle: &String) -> bool {
    for w in words.iter() {
        if w.as_str() == needle.as_str() {
            return true;
        }
    }
    false
}

fn compare_chars(a: &String, b: &String) -> i32 {
    let mut ca: Vec<i32> = Vec::new();
    for c in a.chars() {
        ca.push(c as i32);
    }
    let mut cb: Vec<i32> = Vec::new();
    for c in b.chars() {
        cb.push(c as i32);
    }
    let mut n: i32 = 0;
    let mut i: i32 = 0;
    while i < ca.len() as i32 && i < cb.len() as i32 {
        if ca[i as usize] != cb[i as usize] {
            n += 1;
        }
        i += 1;
    }
    n + (ca.len() as i32 - cb.len() as i32).abs()
}

fn build_a(n: i32) -> String {
    if n < 0 {
        String::from("alpha beta\ngamma delta\nsame tail\n")
    } else if n < 3 {
        String::from("host=localhost\nport=8080\ntimeout=30\nmode=fast\n")
    } else {
        String::from("header one two\nitem a 1\nitem b 2\nitem c 3\nfooter x y\n")
    }
}

fn build_b(n: i32) -> String {
    if n < 0 {
        String::from("alpha beta\ngamma epsilon\nsame tail\n")
    } else if n < 3 {
        String::from("host=localhost\nport=9090\ntimeout=45\nmode=fast\n")
    } else {
        String::from("header one two\nitem a 1\nitem b 9\nitem d 4\nfooter x y\n")
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: String = build_a(n);
    let b: String = build_b(n);
    let lines_a: Vec<String> = collect_lines(&a);
    let lines_b: Vec<String> = collect_lines(&b);
    let words_a: Vec<String> = collect_words(&a);
    let words_b: Vec<String> = collect_words(&b);

    let mut line_prefix: i32 = 0;
    while line_prefix < lines_a.len() as i32 && line_prefix < lines_b.len() as i32 {
        if lines_a[line_prefix as usize].as_str() != lines_b[line_prefix as usize].as_str() {
            break;
        }
        line_prefix += 1;
    }
    let mut line_suffix: i32 = 0;
    while line_suffix < lines_a.len() as i32 - line_prefix &&
          line_suffix < lines_b.len() as i32 - line_prefix {
        let ia: i32 = lines_a.len() as i32 - 1 - line_suffix;
        let ib: i32 = lines_b.len() as i32 - 1 - line_suffix;
        if lines_a[ia as usize].as_str() != lines_b[ib as usize].as_str() {
            break;
        }
        line_suffix += 1;
    }
    let mut line_same: i32 = 0;
    let mut i: i32 = 0;
    while i < lines_a.len() as i32 && i < lines_b.len() as i32 {
        if lines_a[i as usize].as_str() == lines_b[i as usize].as_str() {
            line_same += 1;
        }
        i += 1;
    }
    let line_changed: i32 = (lines_a.len() as i32 - line_same) +
        (lines_b.len() as i32 - line_same);

    let mut word_prefix: i32 = 0;
    while word_prefix < words_a.len() as i32 && word_prefix < words_b.len() as i32 {
        if words_a[word_prefix as usize].as_str() != words_b[word_prefix as usize].as_str() {
            break;
        }
        word_prefix += 1;
    }
    let mut word_suffix: i32 = 0;
    while word_suffix < words_a.len() as i32 - word_prefix &&
          word_suffix < words_b.len() as i32 - word_prefix {
        let ia: i32 = words_a.len() as i32 - 1 - word_suffix;
        let ib: i32 = words_b.len() as i32 - 1 - word_suffix;
        if words_a[ia as usize].as_str() != words_b[ib as usize].as_str() {
            break;
        }
        word_suffix += 1;
    }
    let mut word_common: i32 = 0;
    for wa in words_a.iter() {
        if word_exists(&words_b, wa) {
            word_common += 1;
        }
    }

    let mut char_diff: i32 = 0;
    let mut d: i32 = 0;
    while d < lines_a.len() as i32 && d < lines_b.len() as i32 {
        if lines_a[d as usize].as_str() != lines_b[d as usize].as_str() {
            let la: String = lines_a[d as usize].clone();
            let lb: String = lines_b[d as usize].clone();
            char_diff += compare_chars(&la, &lb);
            break;
        }
        d += 1;
    }

    let stats: DiffStats = DiffStats {
        lines_a: lines_a.len() as i32,
        lines_b: lines_b.len() as i32,
        line_prefix: line_prefix,
        line_suffix: line_suffix,
        line_same: line_same,
        line_changed: line_changed,
        words_a: words_a.len() as i32,
        words_b: words_b.len() as i32,
        word_prefix: word_prefix,
        word_suffix: word_suffix,
        word_common: word_common,
        char_diff: char_diff,
    };
    stats.lines_a * 1000000
        + stats.lines_b * 100000
        + stats.line_prefix * 10000
        + stats.line_suffix * 5000
        + stats.line_same * 1000
        + stats.line_changed * 700
        + stats.words_a * 100
        + stats.words_b * 70
        + stats.word_prefix * 30
        + stats.word_suffix * 20
        + stats.word_common * 7
        + stats.char_diff * 3
        + n
}
