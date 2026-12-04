// T2-App: Mini-Markdown nach HTML. Ueberschriften, Listen, **fett** und
// `code` werden transformiert; Zeichen/Woerter/Marker bilden die Checksumme.
struct Stats {
    lines: i32,
    headings: i32,
    bullets: i32,
    bold: i32,
    code: i32,
    words: i32,
    output_chars: i32,
}

fn transform_inline(line: &String) -> String {
    let mut chars: Vec<i32> = Vec::new();
    for c in line.chars() {
        chars.push(c as i32);
    }
    let mut out: String = String::new();
    let mut bold: bool = false;
    let mut code: bool = false;
    let mut i: i32 = 0;
    while i < chars.len() as i32 {
        let c: i32 = chars[i as usize];
        if c == 42 && i + 1 < chars.len() as i32 && chars[(i + 1) as usize] == 42 {
            if bold {
                out.push_str("</b>");
            } else {
                out.push_str("<b>");
            }
            bold = !bold;
            i += 2;
        } else if c == 96 {
            if code {
                out.push_str("</code>");
            } else {
                out.push_str("<code>");
            }
            code = !code;
            i += 1;
        } else {
            out.push((c as u8) as char);
            i += 1;
        }
    }
    if bold {
        out.push_str("</b>");
    }
    if code {
        out.push_str("</code>");
    }
    out
}

fn build_text(n: i32) -> String {
    if n < 0 {
        String::from("# Titel\n- eins\n- zwei\nText mit **fett** und `code`.\n")
    } else if n < 3 {
        String::from("# Release\n## Notes\n- Fix A\n- Fix B\nEin **wichtiger** Hinweis mit `run(5)`.\n")
    } else {
        String::from("# Projekt\n- Parser\n- Compiler\n- Runtime\nDas ist **schnell** und `wasm`-nah.\n## Zahlen\n- 1\n- 2\n- 3\n")
    }
}

fn count_marker(text: &String, marker: i32) -> i32 {
    let mut n: i32 = 0;
    for c in text.chars() {
        if c as i32 == marker {
            n += 1;
        }
    }
    n
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let text: String = build_text(n);
    let mut output: String = String::new();
    let mut headings: i32 = 0;
    let mut bullets: i32 = 0;
    let mut bold_markers: i32 = 0;
    let mut code_markers: i32 = 0;
    let mut lines: i32 = 0;
    for line in text.lines() {
        let t: String = line.trim().to_string();
        if t.len() > 0 {
            lines += 1;
            if t.starts_with("# ") {
                headings += 1;
                let body: String = t[2..].to_string();
                let rendered: String = transform_inline(&body);
                let open: String = String::from("<h1>");
                let close: String = String::from("</h1>\n");
                output.push_str(open.as_str());
                output.push_str(rendered.as_str());
                output.push_str(close.as_str());
            } else if t.starts_with("## ") {
                headings += 1;
                let body: String = t[3..].to_string();
                let rendered: String = transform_inline(&body);
                let open: String = String::from("<h2>");
                let close: String = String::from("</h2>\n");
                output.push_str(open.as_str());
                output.push_str(rendered.as_str());
                output.push_str(close.as_str());
            } else if t.starts_with("- ") {
                bullets += 1;
                let body: String = t[2..].to_string();
                let rendered: String = transform_inline(&body);
                let open: String = String::from("<li>");
                let close: String = String::from("</li>\n");
                output.push_str(open.as_str());
                output.push_str(rendered.as_str());
                output.push_str(close.as_str());
            } else {
                let rendered: String = transform_inline(&t);
                output.push_str(rendered.as_str());
                output.push('\n');
            }
            bold_markers += count_marker(&t, 42) / 2;
            code_markers += count_marker(&t, 96) / 2;
        }
    }
    let stats: Stats = Stats {
        lines: lines,
        headings: headings,
        bullets: bullets,
        bold: bold_markers,
        code: code_markers,
        words: text.split_whitespace().count() as i32,
        output_chars: output.len() as i32,
    };
    stats.lines * 100000
        + stats.headings * 10000
        + stats.bullets * 5000
        + stats.bold * 1000
        + stats.code * 500
        + stats.words * 100
        + stats.output_chars * 3
        + output.len() as i32
        + n
}

#[no_mangle]
pub extern "C" fn test_markdown() -> i32 {
    if run(5) == 955273 { 0 } else { 1 }
}
