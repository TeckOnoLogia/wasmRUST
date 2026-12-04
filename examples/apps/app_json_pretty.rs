// T2-App: JSON-Pretty-Printer. Formatiert eine JSON-Teilmenge mit
// Einrueckung, zaehlt Strings/Escapes/Werte/Tiefe und liefert eine Checksumme.
struct Pretty {
    out: String,
    lines: i32,
    maxdepth: i32,
    strings: i32,
    escapes: i32,
    values: i32,
    commas: i32,
    err: bool,
}

fn is_space(c: i32) -> bool {
    c == 32 || c == 9 || c == 10 || c == 13
}

fn is_delim(c: i32) -> bool {
    c == 44 || c == 58 || c == 123 || c == 125 || c == 91 || c == 93 || is_space(c)
}

fn indent(out: &mut String, n: i32) {
    let mut i: i32 = 0;
    while i < n {
        out.push(' ');
        i += 1;
    }
}

fn pretty(text: &String) -> Pretty {
    let mut cps: Vec<i32> = Vec::new();
    for ch in text.chars() {
        cps.push(ch as i32);
    }
    let mut out: String = String::new();
    let mut i: i32 = 0;
    let mut depth: i32 = 0;
    let mut maxdepth: i32 = 0;
    let mut strings: i32 = 0;
    let mut escapes: i32 = 0;
    let mut values: i32 = 0;
    let mut commas: i32 = 0;
    let mut err: bool = false;
    while i < cps.len() as i32 {
        let c: i32 = cps[i as usize];
        if is_space(c) {
            i += 1;
        } else if c == 34 {
            strings += 1;
            out.push('"');
            i += 1;
            let mut closed: bool = false;
            while i < cps.len() as i32 {
                let d: i32 = cps[i as usize];
                if d == 92 {
                    out.push('\\');
                    i += 1;
                    if i < cps.len() as i32 {
                        out.push((cps[i as usize] as u8) as char);
                        escapes += 1;
                        i += 1;
                    } else {
                        err = true;
                    }
                } else if d == 34 {
                    out.push('"');
                    i += 1;
                    closed = true;
                    break;
                } else {
                    out.push((d as u8) as char);
                    i += 1;
                }
            }
            if !closed {
                err = true;
            }
        } else if c == 123 || c == 91 {
            out.push((c as u8) as char);
            depth += 1;
            if depth > maxdepth {
                maxdepth = depth;
            }
            i += 1;
            out.push('\n');
            indent(&mut out, depth * 2);
        } else if c == 125 || c == 93 {
            depth -= 1;
            if depth < 0 {
                err = true;
                depth = 0;
            }
            out.push('\n');
            indent(&mut out, depth * 2);
            out.push((c as u8) as char);
            i += 1;
        } else if c == 44 {
            out.push(',');
            out.push('\n');
            indent(&mut out, depth * 2);
            commas += 1;
            i += 1;
        } else if c == 58 {
            out.push(':');
            out.push(' ');
            i += 1;
        } else {
            let start: i32 = i;
            while i < cps.len() as i32 && !is_delim(cps[i as usize]) {
                out.push((cps[i as usize] as u8) as char);
                i += 1;
            }
            if i == start {
                err = true;
                i += 1;
            } else {
                values += 1;
            }
        }
    }
    if depth != 0 {
        err = true;
    }
    let mut lines: i32 = 1;
    for ch in out.chars() {
        if ch == '\n' {
            lines += 1;
        }
    }
    Pretty {
        out: out,
        lines: lines,
        maxdepth: maxdepth,
        strings: strings,
        escapes: escapes,
        values: values,
        commas: commas,
        err: err,
    }
}

fn build_input(n: i32) -> String {
    if n < 0 {
        String::from("{\"a\":1,\"b\":[true,null,\"xy\"],\"c\":{\"d\":-2}}")
    } else if n < 3 {
        String::from("[[1,2],[3,[4,5]],[]]")
    } else if n < 10 {
        String::from("{\"users\":[{\"name\":\"ann\",\"age\":31},{\"name\":\"bob\",\"age\":27}],\"ok\":true,\"n\":null}")
    } else {
        String::from("{\"s\":\"a\\\"b\\\\c\\n\",\"nums\":[-1,2,-3,4.5,6e2],\"deep\":[[[[1]]]]}")
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let text: String = build_input(n);
    let p: Pretty = pretty(&text);
    if p.err {
        return -800000 + n;
    }
    p.out.len() as i32 * 1000
        + p.lines * 137
        + p.maxdepth * 101
        + p.strings * 53
        + p.escapes * 31
        + p.values * 17
        + p.commas * 7
        + n
}
