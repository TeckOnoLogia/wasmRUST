use std::process::Command;

mod common;

use common::{calls, node_ok, run_in_node, SRC};

fn rustc_ok() -> bool {
    Command::new("rustc")
        .arg("--version")
        .stderr(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn strip_bigint_suffix(s: &str) -> String {
    let b: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        let is_bigint = b[i].is_ascii_digit()
            && i + 1 < b.len()
            && b[i + 1] == 'n'
            && !b.get(i + 2).map(|c| c.is_ascii_alphanumeric()).unwrap_or(false);
        if is_bigint {
            out.push(b[i]);
            i += 2;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

struct Seg {
    expr: String,
    fixed1: bool,
}

fn transpile_line(line: &str) -> Option<(String, Vec<Seg>)> {
    let t = line.trim();
    let rest = t.strip_prefix("console.log('")?;
    let rest = rest.strip_suffix(");")?;
    let pos = rest.find("' + ")?;
    let name = rest[..pos].strip_suffix("='")?;
    let exprs = &rest[pos + 4..];
    let mut segs = Vec::new();
    for raw in exprs.split(" + '/' + ") {
        let (expr, fixed1) = match raw.strip_suffix(".toFixed(1)") {
            Some(e) => (e, true),
            None => (raw, false),
        };
        let expr = expr.strip_prefix("e.").expect("segment muss e.fn(..) sein");
        segs.push(Seg {
            expr: strip_bigint_suffix(expr),
            fixed1,
        });
    }
    Some((name.to_string(), segs))
}

#[derive(Clone)]
struct Item {
    name: String,
    kind: ItemKind,
    exported: bool,
    start: usize,
    end: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum ItemKind {
    Fn,
    Impl,
    Decl,
    Const,
}

fn parse_items(src: &str) -> Vec<Item> {
    let lines: Vec<&str> = src.lines().collect();
    let mut items = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let t = lines[i];
        let exported = t.starts_with("pub extern \"C\" fn ");
        let kind = if t.starts_with("pub extern \"C\" fn ") || t.starts_with("fn ") {
            ItemKind::Fn
        } else if t.starts_with("impl ") {
            ItemKind::Impl
        } else if t.starts_with("pub struct ") || t.starts_with("struct ") || t.starts_with("pub enum ") || t.starts_with("enum ") {
            items.push(Item {
                name: decl_name(t),
                kind: ItemKind::Decl,
                exported: false,
                start: i,
                end: i,
            });
            i += 1;
            continue;
        } else if t.starts_with("pub const ") || t.starts_with("const ") {
            items.push(Item {
                name: decl_name(t),
                kind: ItemKind::Const,
                exported: false,
                start: i,
                end: i,
            });
            i += 1;
            continue;
        } else {
            i += 1;
            continue;
        };
        let name = t
            .trim_start_matches("pub ")
            .trim_start_matches("extern \"C\" ")
            .trim_start_matches("fn ")
            .trim_start_matches("impl ")
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .next()
            .unwrap_or("")
            .to_string();
        let mut depth: i64 = 0;
        for c in lines[i].chars() {
            if c == '{' {
                depth += 1;
            } else if c == '}' {
                depth -= 1;
            }
        }
        let mut end = i;
        while end < lines.len() && depth > 0 {
            end += 1;
            if end >= lines.len() {
                break;
            }
            for c in lines[end].chars() {
                if c == '{' {
                    depth += 1;
                } else if c == '}' {
                    depth -= 1;
                }
            }
            if depth == 0 {
                break;
            }
        }
        items.push(Item {
            name,
            kind,
            exported,
            start: i,
            end,
        });
        i = end + 1;
    }
    items
}

fn decl_name(t: &str) -> String {
    t.split_whitespace()
        .nth(2)
        .unwrap_or("")
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .next()
        .unwrap_or("")
        .to_string()
}


fn fix_turbofish(s: &str) -> String {
    let b: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == 'V' && i + 3 < b.len() && b[i + 1] == 'e' && b[i + 2] == 'c' && b[i + 3] == '<' {
            let mut depth = 0i64;
            let mut j = i + 3;
            let mut ok = false;
            while j < b.len() {
                if b[j] == '<' {
                    depth += 1;
                } else if b[j] == '>' {
                    depth -= 1;
                    if depth == 0 {
                        ok = true;
                        break;
                    }
                } else if b[j] == ';' {
                    break;
                }
                j += 1;
            }
            if ok && j + 2 < b.len() && b[j + 1] == ':' && b[j + 2] == ':' {
                out.push_str("Vec::<");
                i += 4;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

fn byte_literals_to_i32(s: &str) -> String {
    let b: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == 'b' && i + 1 < b.len() && b[i + 1] == '\'' {
            let mut j = i + 2;
            let mut val: Option<u32> = None;
            while j < b.len() {
                if b[j] == '\\' && j + 1 < b.len() {
                    val = match b[j + 1] {
                        'n' => Some(10),
                        't' => Some(9),
                        'r' => Some(13),
                        '0' => Some(0),
                        '\\' => Some(92),
                        '\'' => Some(39),
                        _ => None,
                    };
                    j += 2;
                    continue;
                }
                if b[j] == '\'' {
                    break;
                }
                val = Some(b[j] as u32);
                j += 1;
            }
            if let Some(v) = val {
                out.push_str(&format!("{}i32", v));
                i = j + 1;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

fn to_owned_strings(s: &str) -> String {
    let b: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == '"' {
            let mut j = i + 1;
            let mut lit = String::new();
            while j < b.len() {
                if b[j] == '\\' && j + 1 < b.len() {
                    lit.push(b[j]);
                    lit.push(b[j + 1]);
                    j += 2;
                    continue;
                }
                if b[j] == '"' {
                    break;
                }
                lit.push(b[j]);
                j += 1;
            }
            let mut k = j + 1;
            while k < b.len() && (b[k] == ' ' || b[k] == '\t') {
                k += 1;
            }
            let is_pattern =
                k < b.len() && (b[k] == '|' || (b[k] == '=' && k + 1 < b.len() && b[k + 1] == '>'));
            let preceding: String = out
                .chars()
                .rev()
                .skip_while(|c| *c == ' ' || *c == '\t')
                .take(9)
                .collect::<Vec<char>>()
                .iter()
                .rev()
                .collect();
            let is_format = preceding.ends_with("format!(");
            let is_expect = preceding.ends_with(".expect(");
            if !is_pattern && !is_format && !is_expect {
                out.push_str("String::from(\"");
                out.push_str(&lit);
                out.push_str("\")");
            } else {
                out.push('"');
                out.push_str(&lit);
                out.push('"');
            }
            i = j + 1;
            continue;
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

fn normalize_for_native(body: &str) -> String {
    to_owned_strings(&byte_literals_to_i32(&fix_turbofish(
        &body
            .replace("pub extern \"C\" fn", "pub fn")
            .replace("extern \"C\" fn", "fn")
            .replace("::with_cap(", "::with_capacity(")
            .replace(": &str", ": String"),
    )))
}

fn native_program(items: &[Item], kept: &[usize]) -> (String, Vec<(usize, usize, usize)>) {
    let mut out = String::from(
        "#![allow(dead_code, unused_variables, unused_assignments, unused_mut, unused_parens, unused_imports)]\n\n",
    );
    let mut map = Vec::new();
    let mut cur = out.lines().count();
    for &ix in kept {
        let it = &items[ix];
        if it.kind == ItemKind::Decl && !it.name.is_empty() {
            out.push_str("#[derive(Clone, PartialEq)]\n");
            cur += 1;
        }
        let body: String = normalize_for_native(
            &SRC
                .lines()
                .skip(it.start)
                .take(it.end - it.start + 1)
                .collect::<Vec<&str>>()
                .join("\n"),
        );
        map.push((cur, it.start, it.end));
        cur += it.end - it.start + 1 + 1;
        out.push_str(&body);
        out.push_str("\n\n");
    }
    out.push_str("fn main() {\n");
    for line in calls().lines() {
        if transpile_line(line).is_none() {
            continue;
        }
        let Some((name, segs)) = transpile_line(line) else {
            continue;
        };
        let all_kept = segs.iter().all(|s| {
            let fname = s.expr.split('(').next().unwrap_or("");
            kept.iter().any(|&ix| {
                items[ix].kind == ItemKind::Fn
                    && items[ix].name == fname
            })
        });
        if !all_kept {
            continue;
        }
        let mut fmt = String::new();
        let mut args = Vec::new();
        fmt.push_str(&name);
        fmt.push('=');
        for (i, seg) in segs.iter().enumerate() {
            if i > 0 {
                fmt.push('/');
            }
            if seg.fixed1 {
                fmt.push_str("{:.1}");
            } else {
                fmt.push_str("{}");
            }
            args.push(seg.expr.clone());
        }
        let args_part = if args.is_empty() {
            String::new()
        } else {
            format!(", {}", args.join(", "))
        };
        out.push_str(&format!("    println!(\"{}\"{});\n", fmt, args_part));
    }
    out.push_str("}\n");
    (out, map)
}


fn wasm_calls_for(kept_names: &std::collections::HashSet<String>) -> String {
    let mut out = String::new();
    for line in calls().lines() {
        if transpile_line(line).is_none() {
            continue;
        }
        let Some((_, segs)) = transpile_line(line) else {
            continue;
        };
        let all = segs
            .iter()
            .all(|s| kept_names.contains(s.expr.split('(').next().unwrap_or("")));
        if all {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

fn rustc_error_spans(stderr: &str) -> Vec<(usize, String, String)> {
    let mut out: Vec<(usize, String, String)> = Vec::new();
    let mut in_error = false;
    let mut taken = false;
    let mut code = String::from("?");
    let mut msg = String::new();
    for line in stderr.lines() {
        if !line.starts_with(' ') {
            in_error = line.starts_with("error");
            taken = false;
            code = String::from("?");
            msg = String::new();
            if in_error {
                let rest = &line[5..];
                if let Some(stripped) = rest.strip_prefix('[') {
                    if let Some(end) = stripped.find(']') {
                        code = stripped[..end].to_string();
                        msg = stripped[end + 1..].trim_start().to_string();
                    }
                }
                if msg.is_empty() {
                    msg = line.trim().to_string();
                }
            }
            continue;
        }
        if in_error && !taken {
            if let Some(rest) = line.trim_start().strip_prefix("--> ") {
                if let Some((_, pos)) = rest.split_once(':') {
                    if let Some((num, _)) = pos.split_once(':') {
                        if let Ok(n) = num.parse::<usize>() {
                            out.push((n, code.clone(), msg.clone()));
                            taken = true;
                        }
                    }
                }
            }
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

fn item_at(map: &[(usize, usize, usize)], line: usize) -> Option<usize> {
    let l = line.saturating_sub(1);
    map.iter()
        .position(|(start, src_start, src_end)| {
            l >= *start && l <= start + (src_end - src_start)
        })
}

fn callee_names(body: &str, known: &std::collections::HashSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    let b: Vec<char> = body.chars().collect();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_alphabetic() || b[i] == '_' {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == '_') {
                i += 1;
            }
            let word: String = b[start..i].iter().collect();
            let mut j = i;
            while j < b.len() && (b[j] == ' ' || b[j] == '\n') {
                j += 1;
            }
            if j < b.len() && b[j] == '(' && known.contains(&word) && !out.contains(&word) {
                out.push(word);
            }
            continue;
        }
        i += 1;
    }
    out
}

#[test]
fn differential_native_vs_wasm() {
    assert!(node_ok(), "node ist erforderlich (wasm-ausfuehrung)");
    assert!(rustc_ok(), "rustc ist erforderlich (native-orakel)");
    let dir = std::env::temp_dir().join("wasmrustwasm_differential");
    std::fs::create_dir_all(&dir).unwrap();

    let items = parse_items(SRC);

    let mut kept: Vec<usize> = (0..items.len()).collect();
    let mut excluded_note = String::new();
    let main_path = dir.join("oracle_main.rs");
    let bin_path = dir.join(format!("oracle_prog{}", std::env::consts::EXE_SUFFIX));

    let mut callers_of: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();
    for it in &items {
        if it.kind != ItemKind::Fn {
            continue;
        }
        let body: String = SRC
            .lines()
            .skip(it.start)
            .take(it.end - it.start + 1)
            .collect::<Vec<&str>>()
            .join("\n");
        let fn_names: std::collections::HashSet<String> = items
            .iter()
            .filter(|i| i.kind == ItemKind::Fn)
            .map(|i| i.name.clone())
            .collect();
        for callee in callee_names(&body, &fn_names) {
            callers_of.entry(callee).or_default().push(it.name.clone());
        }
    }

    let mut round = 0;
    let mut codes_by_name: std::collections::HashMap<String, std::collections::BTreeSet<String>> =
        std::collections::HashMap::new();
    let mut example_msgs: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    let native_out = loop {
        let (prog, map) = native_program(&items, &kept);
        std::fs::write(&main_path, &prog).expect("oracle-main schreiben");
        let out = Command::new("rustc")
            .arg("--edition")
            .arg("2021")
            .arg("-O")
            .arg("-o")
            .arg(bin_path.to_str().unwrap())
            .arg(main_path.to_str().unwrap())
            .output()
            .expect("rustc ausfuehren");
        if out.status.success() {
            let run = Command::new(bin_path.to_str().unwrap())
                .output()
                .expect("native-orakel ausfuehren");
            assert!(
                run.status.success(),
                "native-orakel trap:\n{}",
                String::from_utf8_lossy(&run.stderr)
            );
            break String::from_utf8_lossy(&run.stdout).to_string();
        }
        round += 1;
        assert!(
            round <= 400,
            "differential-konvergenz fehlgeschlagen nach {} runden:\n{}",
            round,
            excluded_note
        );
        println!("differential: rustc-runde {} ({} items behalten)", round, kept.len());
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        let err_spans = rustc_error_spans(&stderr);
        assert!(
            !err_spans.is_empty(),
            "rustc fehlgeschlagen ohne zeilenzuordnung:\n{}",
            stderr
        );
        let mut drop_names: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut kinds: Vec<(bool, String)> = Vec::new();
        for (l, code, emsg) in &err_spans {
            if let Some(kp) = item_at(&map, *l) {
                let ix = kept[kp];
                if drop_names.insert(items[ix].name.clone()) {
                    kinds.push((
                        items[ix].kind != ItemKind::Fn,
                        format!(
                            "{} {}",
                            match items[ix].kind {
                                ItemKind::Fn => "fn",
                                ItemKind::Impl => "impl",
                                ItemKind::Decl => "decl",
                                ItemKind::Const => "const",
                            },
                            items[ix].name
                        ),
                    ));
                }
                codes_by_name
                    .entry(items[ix].name.clone())
                    .or_default()
                    .insert(code.clone());
                example_msgs
                    .entry(code.clone())
                    .or_insert_with(|| format!("{} @ {}", emsg, items[ix].name));
            }
        }
        assert!(
            !drop_names.is_empty(),
            "rustc-fehler nicht zuordnungbar:\n{}",
            stderr
        );
        for _ in 0..items.len() {
            let mut added = Vec::new();
            for (callee, callers) in &callers_of {
                if drop_names.contains(callee) {
                    for c in callers {
                        if !drop_names.contains(c) && kept.iter().any(|&ix| items[ix].name == *c) {
                            added.push(c.clone());
                        }
                    }
                }
            }
            if added.is_empty() {
                break;
            }
            for a in added {
                drop_names.insert(a);
            }
        }
        for (_, label) in &kinds {
            excluded_note.push_str(&format!("  - {}\n", label));
        }
        kept.retain(|&ix| !drop_names.contains(&items[ix].name));
    };

    let kept_names: std::collections::HashSet<String> = kept
        .iter()
        .filter(|&&ix| items[ix].kind == ItemKind::Fn)
        .map(|&ix| items[ix].name.clone())
        .collect();
    let total_exports = items.iter().filter(|i| i.exported).count();
    let kept_exports = items
        .iter()
        .filter(|i| i.exported && kept_names.contains(&i.name))
        .count();
    assert!(
        kept_exports > 0,
        "keine native-kompilierbare testgruppe übrig:\n{}",
        excluded_note
    );
    let mut by_code: std::collections::HashMap<String, Vec<String>> =
        std::collections::HashMap::new();
    let mut caller_only: Vec<String> = Vec::new();
    let mut dropped_exports = 0;
    for it in &items {
        if !it.exported || kept_names.contains(&it.name) {
            continue;
        }
        dropped_exports += 1;
        match codes_by_name.get(&it.name) {
            Some(codes) => {
                for c in codes {
                    by_code.entry(c.clone()).or_default().push(it.name.clone());
                }
            }
            None => caller_only.push(it.name.clone()),
        }
    }
    caller_only.sort();
    let mut report: Vec<(String, Vec<String>)> = by_code.into_iter().collect();
    report.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
    for names in report.iter_mut().map(|r| &mut r.1) {
        names.sort();
    }
    println!(
        "differential-scope: {}/{} exportierte fns nativ-valide (rustc-orakel-verglichen)",
        kept_exports, total_exports
    );
    println!(
        "differential-gaps: {} exportierte fns ausgeschlossen (davon {} nur-caller); gruppen nach rustc-fehlercode:",
        dropped_exports,
        caller_only.len()
    );
    for (code, names) in &report {
        let ex = example_msgs
            .get(code)
            .map(|m| {
                let mut m = m.as_str();
                if m.len() > 90 {
                    m = &m[..m.char_indices().take(90).last().map(|(i, c)| i + c.len_utf8()).unwrap_or(90)];
                }
                m
            })
            .unwrap_or("");
        println!(
            "  {} x{} [z.b. {}]: {}",
            code,
            names.len(),
            ex,
            names.join(", ")
        );
    }
    if !caller_only.is_empty() {
        println!("  caller x{}: {}", caller_only.len(), caller_only.join(", "));
    }

    let wasm_calls = wasm_calls_for(&kept_names);
    let wasm = compiler::compile(SRC).expect("compilen");
    let wasm_out = run_in_node(&dir, &wasm, &wasm_calls);

    let a: Vec<&str> = native_out.lines().collect();
    let b: Vec<&str> = wasm_out.lines().collect();
    assert_eq!(
        a.len(),
        b.len(),
        "zeilenzahl: native {} vs wasm {}",
        a.len(),
        b.len()
    );
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            let lo = i.saturating_sub(2);
            let hi = (i + 3).min(a.len());
            let mut ctx = String::new();
            for j in lo..hi {
                ctx.push_str(&format!("  [{}] native: {} | wasm: {}\n", j, a[j], b[j]));
            }
            panic!("differential-abweichung in zeile {}:\n{}", i + 1, ctx);
        }
        i += 1;
    }
}
