pub mod ast;
pub mod bits;
pub mod ir;
pub mod irmit;
pub mod lexer;
pub mod parser;
pub mod typecheck;
pub mod wasmenc;
pub mod wasmmeta;

pub use crate::parser::{expand_includes, IncFiles};

#[derive(Debug)]
pub struct CompileError {
    pub msg: String,
    pub line: usize,
    pub col: usize,
    pub phase: i32,
    pub len: usize,
}

pub const PHASE_PARSE: i32 = 1;
pub const PHASE_COMPILE: i32 = 2;
pub const PHASE_TYPECHECK: i32 = 3;
pub const PHASE_CODEGEN: i32 = 4;

pub fn phase_name(phase: i32) -> &'static str {
    match phase {
        PHASE_PARSE => "parse",
        PHASE_COMPILE => "compile",
        PHASE_TYPECHECK => "typecheck",
        PHASE_CODEGEN => "codegen",
        _ => "?",
    }
}

pub fn phase_code(phase: i32) -> &'static str {
    match phase {
        PHASE_PARSE => "P001",
        PHASE_COMPILE => "C001",
        PHASE_TYPECHECK => "T001",
        PHASE_CODEGEN => "G001",
        _ => "X001",
    }
}

fn src_has_parse(src: &str) -> bool {
    let b = src.as_bytes();
    let mut i: usize = 0;
    while i + 5 < b.len() {
        if b[i] == 46
            && b[i + 1] == 112
            && b[i + 2] == 97
            && b[i + 3] == 114
            && b[i + 4] == 115
            && b[i + 5] == 101
        {
            let mut ident_next: bool = false;
            if i + 6 < b.len() {
                let c: u8 = b[i + 6];
                if (c >= 97 && c <= 122)
                    || (c >= 65 && c <= 90)
                    || (c >= 48 && c <= 57)
                    || c == 95
                {
                    ident_next = true;
                }
            }
            if !ident_next {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn parse_helpers() -> String {
    let mut s: String = String::new();
    s.push_str("fn __parse_i32(s: String) -> Option<i32> {\n");
    s.push_str("    let b = s.as_bytes();\n");
    s.push_str("    let mut i: i32 = 0;\n");
    s.push_str("    let mut neg: i32 = 0;\n");
    s.push_str("    let mut val: i32 = 0;\n");
    s.push_str("    let mut any: i32 = 0;\n");
    s.push_str("    if b.len() > 0 { if b[0] == 45 { neg = 1; i = 1; } }\n");
    s.push_str("    while i < b.len() {\n");
    s.push_str("        let c: i32 = b[i] as i32;\n");
    s.push_str("        if c < 48 || c > 57 { return None; }\n");
    s.push_str("        val = val * 10 + (c - 48);\n");
    s.push_str("        any = 1;\n");
    s.push_str("        i += 1;\n");
    s.push_str("    }\n");
    s.push_str("    if any == 0 { return None; }\n");
    s.push_str("    if neg == 1 { val = 0 - val; }\n");
    s.push_str("    Some(val)\n");
    s.push_str("}\n");
    s.push_str("fn __parse_f64(s: String) -> Option<f64> {\n");
    s.push_str("    let b = s.as_bytes();\n");
    s.push_str("    let mut i: i32 = 0;\n");
    s.push_str("    let mut neg: i32 = 0;\n");
    s.push_str("    let mut iv: f64 = 0.0;\n");
    s.push_str("    let mut fr: f64 = 0.0;\n");
    s.push_str("    let mut sc: f64 = 1.0;\n");
    s.push_str("    let mut dot: i32 = 0;\n");
    s.push_str("    let mut any: i32 = 0;\n");
    s.push_str("    if b.len() > 0 { if b[0] == 45 { neg = 1; i = 1; } }\n");
    s.push_str("    while i < b.len() {\n");
    s.push_str("        let c: i32 = b[i] as i32;\n");
    s.push_str("        if c == 46 {\n");
    s.push_str("            if dot == 1 { return None; }\n");
    s.push_str("            dot = 1;\n");
    s.push_str("        } else if c >= 48 && c <= 57 {\n");
    s.push_str("            let d: f64 = (c - 48) as f64;\n");
    s.push_str("            if dot == 0 { iv = iv * 10.0 + d; } else { sc = sc * 10.0; fr = fr + d / sc; }\n");
    s.push_str("            any = 1;\n");
    s.push_str("        } else {\n");
    s.push_str("            return None;\n");
    s.push_str("        }\n");
    s.push_str("        i += 1;\n");
    s.push_str("    }\n");
    s.push_str("    if any == 0 { return None; }\n");
    s.push_str("    let mut v: f64 = iv + fr;\n");
    s.push_str("    if neg == 1 { v = 0.0 - v; }\n");
    s.push_str("    Some(v)\n");
    s.push_str("}\n");
    s.push_str("fn __parse_res_i32(s: String) -> Result<i32, i32> {\n");
    s.push_str("    if let Some(v) = __parse_i32(s) {\n");
    s.push_str("        return Ok(v);\n");
    s.push_str("    }\n");
    s.push_str("    Err(1)\n");
    s.push_str("}\n");
    s.push_str("fn __parse_res_f64(s: String) -> Result<f64, i32> {\n");
    s.push_str("    if let Some(v) = __parse_f64(s) {\n");
    s.push_str("        return Ok(v);\n");
    s.push_str("    }\n");
    s.push_str("    Err(1)\n");
    s.push_str("}\n");
    s
}

fn src_has_dur_try(src: &str) -> bool {
    let mut n1: String = String::from("try_from_secs_f64");
    n1.push('(');
    if src.contains("try_from_secs_f64") {
        if src.contains(n1.as_str()) {
            return true;
        }
    }
    let mut n2: String = String::from("try_from_secs_f32");
    n2.push('(');
    if src.contains("try_from_secs_f32") {
        if src.contains(n2.as_str()) {
            return true;
        }
    }
    let mut n3: String = String::from("::from_secs_f64");
    n3.push('(');
    if src.contains(n3.as_str()) {
        return true;
    }
    let mut n4: String = String::from("::from_secs_f32");
    n4.push('(');
    if src.contains(n4.as_str()) {
        return true;
    }
    false
}

fn dur_try_helpers() -> String {
    let mut s: String = String::new();
    s.push_str("fn __wrs_dur_try_secs_f64(x: f64) -> Result<i64, i32> {\n");
    s.push_str("    if x < 0.0 { return Err(1); }\n");
    s.push_str("    if x.is_nan() { return Err(1); }\n");
    s.push_str("    if x.is_infinite() { return Err(1); }\n");
    s.push_str("    if x > 9223372036.854774 { return Err(1); }\n");
    s.push_str("    let bits: i64 = x.to_bits();\n");
    s.push_str("    let mant: i64 = (bits & 4503599627370495) | 4503599627370496;\n");
    s.push_str("    let expb: i64 = (bits >> 52) & 2047;\n");
    s.push_str("    let exp: i64 = expb - 1023;\n");
    s.push_str("    let neg31: i64 = 0 - 31;\n");
    s.push_str("    if exp < neg31 { return Ok(0); }\n");
    s.push_str("    let one: i64 = 1;\n");
    s.push_str("    let mh: i64 = mant >> 32;\n");
    s.push_str("    let ml: i64 = mant & 4294967295;\n");
    s.push_str("    let p1: i64 = mh * 1953125;\n");
    s.push_str("    let p2: i64 = ml * 1953125;\n");
    s.push_str("    let mhi: i64 = p1 + (p2 >> 32);\n");
    s.push_str("    let mlo: i64 = p2 & 4294967295;\n");
    s.push_str("    let sh43: i64 = 43;\n");
    s.push_str("    let s: i64 = sh43 - exp;\n");
    s.push_str("    let mut q: i64 = 0;\n");
    s.push_str("    let mut cmpv: i64 = 0;\n");
    s.push_str("    if s <= 32 {\n");
    s.push_str("        let sh: i64 = 32 - s;\n");
    s.push_str("        q = (mhi << sh) | (mlo >> s);\n");
    s.push_str("        let msk: i64 = (one << s) - 1;\n");
    s.push_str("        let rem: i64 = mlo & msk;\n");
    s.push_str("        let half: i64 = one << (s - 1);\n");
    s.push_str("        if rem > half {\n");
    s.push_str("            cmpv = 1;\n");
    s.push_str("        } else if rem < half {\n");
    s.push_str("            cmpv = 0 - 1;\n");
    s.push_str("        }\n");
    s.push_str("    } else {\n");
    s.push_str("        let s2: i64 = s - 32;\n");
    s.push_str("        q = mhi >> s2;\n");
    s.push_str("        let msk2: i64 = (one << s2) - 1;\n");
    s.push_str("        let alow: i64 = mhi & msk2;\n");
    s.push_str("        let half2: i64 = one << (s2 - 1);\n");
    s.push_str("        if alow > half2 {\n");
    s.push_str("            cmpv = 1;\n");
    s.push_str("        } else if alow < half2 {\n");
    s.push_str("            cmpv = 0 - 1;\n");
    s.push_str("        } else if mlo > 0 {\n");
    s.push_str("            cmpv = 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    if cmpv > 0 {\n");
    s.push_str("        q += 1;\n");
    s.push_str("    } else if cmpv == 0 {\n");
    s.push_str("        if q % 2 != 0 {\n");
    s.push_str("            q += 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    Ok(q)\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_dur_try_secs_f32(x: f32) -> Result<i64, i32> {\n");
    s.push_str("    let xd: f64 = x as f64;\n");
    s.push_str("    if xd < 0.0 { return Err(1); }\n");
    s.push_str("    if xd.is_nan() { return Err(1); }\n");
    s.push_str("    if xd.is_infinite() { return Err(1); }\n");
    s.push_str("    if xd > 9223372036.854774 { return Err(1); }\n");
    s.push_str("    let bits: i64 = xd.to_bits();\n");
    s.push_str("    let mant: i64 = (bits & 4503599627370495) | 4503599627370496;\n");
    s.push_str("    let expb: i64 = (bits >> 52) & 2047;\n");
    s.push_str("    let exp: i64 = expb - 1023;\n");
    s.push_str("    let neg31: i64 = 0 - 31;\n");
    s.push_str("    if exp < neg31 { return Ok(0); }\n");
    s.push_str("    let one: i64 = 1;\n");
    s.push_str("    let mh: i64 = mant >> 32;\n");
    s.push_str("    let ml: i64 = mant & 4294967295;\n");
    s.push_str("    let p1: i64 = mh * 1953125;\n");
    s.push_str("    let p2: i64 = ml * 1953125;\n");
    s.push_str("    let mhi: i64 = p1 + (p2 >> 32);\n");
    s.push_str("    let mlo: i64 = p2 & 4294967295;\n");
    s.push_str("    let sh43: i64 = 43;\n");
    s.push_str("    let s: i64 = sh43 - exp;\n");
    s.push_str("    let mut q: i64 = 0;\n");
    s.push_str("    let mut cmpv: i64 = 0;\n");
    s.push_str("    if s <= 32 {\n");
    s.push_str("        let sh: i64 = 32 - s;\n");
    s.push_str("        q = (mhi << sh) | (mlo >> s);\n");
    s.push_str("        let msk: i64 = (one << s) - 1;\n");
    s.push_str("        let rem: i64 = mlo & msk;\n");
    s.push_str("        let half: i64 = one << (s - 1);\n");
    s.push_str("        if rem > half {\n");
    s.push_str("            cmpv = 1;\n");
    s.push_str("        } else if rem < half {\n");
    s.push_str("            cmpv = 0 - 1;\n");
    s.push_str("        }\n");
    s.push_str("    } else {\n");
    s.push_str("        let s2: i64 = s - 32;\n");
    s.push_str("        q = mhi >> s2;\n");
    s.push_str("        let msk2: i64 = (one << s2) - 1;\n");
    s.push_str("        let alow: i64 = mhi & msk2;\n");
    s.push_str("        let half2: i64 = one << (s2 - 1);\n");
    s.push_str("        if alow > half2 {\n");
    s.push_str("            cmpv = 1;\n");
    s.push_str("        } else if alow < half2 {\n");
    s.push_str("            cmpv = 0 - 1;\n");
    s.push_str("        } else if mlo > 0 {\n");
    s.push_str("            cmpv = 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    if cmpv > 0 {\n");
    s.push_str("        q += 1;\n");
    s.push_str("    } else if cmpv == 0 {\n");
    s.push_str("        if q % 2 != 0 {\n");
    s.push_str("            q += 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    Ok(q)\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_dur_from_secs_f64(x: f64) -> i64 {\n");
    s.push_str("    let r = __wrs_dur_try_secs_f64(x);\n");
    s.push_str("    if r.is_ok() {\n");
    s.push_str("        r.unwrap()\n");
    s.push_str("    } else {\n");
    s.push_str("        panic!(\"invalid duration\")\n");
    s.push_str("    }\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_dur_from_secs_f32(x: f32) -> i64 {\n");
    s.push_str("    let r = __wrs_dur_try_secs_f32(x);\n");
    s.push_str("    if r.is_ok() {\n");
    s.push_str("        r.unwrap()\n");
    s.push_str("    } else {\n");
    s.push_str("        panic!(\"invalid duration\")\n");
    s.push_str("    }\n");
    s.push_str("}\n");
    s
}

fn src_has_overflowing(src: &str) -> bool {
    let mut n1: String = String::from(".");
    n1.push_str("overflowing_");
    if src.contains(n1.as_str()) {
        return true;
    }
    false
}

fn overflowing_helpers() -> String {
    let mut s: String = String::new();
    let mut ti: usize = 0;
    while ti < 2 {
        let mut ty: &str = "i32";
        let mut bits: i32 = 32;
        let mut mask: i32 = 31;
        let mut minx: &str = "-2147483647 - 1";
        if ti == 1 {
            ty = "i64";
            bits = 64;
            mask = 63;
            minx = "-9223372036854775807 - 1";
        }
        s.push_str(&format!("fn __wrs_ovf_add_{}(a: {}, b: {}) -> ({}, bool) {{\n    let r: {} = a + b;\n    let o: bool = ((a ^ r) & (b ^ r)) < 0;\n    (r, o)\n}}\n", ty, ty, ty, ty, ty));
        s.push_str(&format!("fn __wrs_ovf_sub_{}(a: {}, b: {}) -> ({}, bool) {{\n    let r: {} = a - b;\n    let o: bool = ((a ^ b) & (a ^ r)) < 0;\n    (r, o)\n}}\n", ty, ty, ty, ty, ty));
        s.push_str(&format!("fn __wrs_ovf_mul_{}(a: {}, b: {}) -> ({}, bool) {{\n    let r: {} = a * b;\n    let mut o: bool = false;\n    if a != 0 && b != 0 {{\n        if (a == ({}) && b == -1) || (b == ({}) && a == -1) {{\n            o = true;\n        }} else if r / a != b {{\n            o = true;\n        }}\n    }}\n    (r, o)\n}}\n", ty, ty, ty, ty, ty, minx, minx));
        s.push_str(&format!("fn __wrs_ovf_div_{}(a: {}, b: {}) -> ({}, bool) {{\n    if a == ({}) && b == -1 {{\n        let m: {} = {};\n        return (m, true);\n    }}\n    let r: {} = a / b;\n    (r, false)\n}}\n", ty, ty, ty, ty, minx, ty, minx, ty));
        s.push_str(&format!("fn __wrs_ovf_rem_{}(a: {}, b: {}) -> ({}, bool) {{\n    if a == ({}) && b == -1 {{\n        let z: {} = 0;\n        return (z, true);\n    }}\n    let r: {} = a % b;\n    (r, false)\n}}\n", ty, ty, ty, ty, minx, ty, ty));
        s.push_str(&format!("fn __wrs_ovf_neg_{}(a: {}) -> ({}, bool) {{\n    let r: {} = 0 - a;\n    let o: bool = a == ({});\n    (r, o)\n}}\n", ty, ty, ty, ty, minx));
        s.push_str(&format!("fn __wrs_ovf_abs_{}(a: {}) -> ({}, bool) {{\n    let mut r: {} = a;\n    if a < 0 {{\n        r = 0 - a;\n    }}\n    let o: bool = a == ({});\n    (r, o)\n}}\n", ty, ty, ty, ty, minx));
        s.push_str(&format!("fn __wrs_ovf_shl_{}(a: {}, rhs: i32) -> ({}, bool) {{\n    let sh: {} = (rhs & {}) as {};\n    let r: {} = a << sh;\n    let o: bool = rhs < 0 || rhs >= {};\n    (r, o)\n}}\n", ty, ty, ty, ty, mask, ty, ty, bits));
        s.push_str(&format!("fn __wrs_ovf_shr_{}(a: {}, rhs: i32) -> ({}, bool) {{\n    let sh: {} = (rhs & {}) as {};\n    let r: {} = a >> sh;\n    let o: bool = rhs < 0 || rhs >= {};\n    (r, o)\n}}\n", ty, ty, ty, ty, mask, ty, ty, bits));
        ti += 1;
    }
    s
}

fn src_has_bsearch(src: &str) -> bool {
    let mut needle: String = String::from(".binary");
    needle.push('_');
    needle.push_str("search(");
    src.contains(needle.as_str())
}

fn bsearch_helpers() -> String {
    let mut s: String = String::new();
    s.push_str("fn __wasmrust_bsearch_i32(v: Vec<i32>, key: i32) -> Result<i32, i32> {\n");
    s.push_str("    let mut lo: i32 = 0;\n");
    s.push_str("    let mut hi: i32 = v.len() as i32;\n");
    s.push_str("    while lo < hi {\n");
    s.push_str("        let mid: i32 = lo + (hi - lo) / 2;\n");
    s.push_str("        let x: i32 = v[mid];\n");
    s.push_str("        if x == key { return Ok(mid); }\n");
    s.push_str("        if x < key { lo = mid + 1; } else { hi = mid; }\n");
    s.push_str("    }\n");
    s.push_str("    Err(lo)\n");
    s.push_str("}\n");
    s.push_str("fn __wasmrust_bsearch_i64(v: Vec<i64>, key: i64) -> Result<i32, i32> {\n");
    s.push_str("    let mut lo: i32 = 0;\n");
    s.push_str("    let mut hi: i32 = v.len() as i32;\n");
    s.push_str("    while lo < hi {\n");
    s.push_str("        let mid: i32 = lo + (hi - lo) / 2;\n");
    s.push_str("        let x: i64 = v[mid];\n");
    s.push_str("        if x == key { return Ok(mid); }\n");
    s.push_str("        if x < key { lo = mid + 1; } else { hi = mid; }\n");
    s.push_str("    }\n");
    s.push_str("    Err(lo)\n");
    s.push_str("}\n");
    s.push_str("fn __wasmrust_bsearch_str(v: Vec<String>, key: String) -> Result<i32, i32> {\n");
    s.push_str("    let mut lo: i32 = 0;\n");
    s.push_str("    let mut hi: i32 = v.len() as i32;\n");
    s.push_str("    while lo < hi {\n");
    s.push_str("        let mid: i32 = lo + (hi - lo) / 2;\n");
    s.push_str("        let x: String = v[mid].clone();\n");
    s.push_str("        if x == key { return Ok(mid); }\n");
    s.push_str("        if x < key { lo = mid + 1; } else { hi = mid; }\n");
    s.push_str("    }\n");
    s.push_str("    Err(lo)\n");
    s.push_str("}\n");
    s
}

fn src_has_nth(src: &str) -> bool {
    let mut needle: String = String::from(".nt");
    needle.push('h');
    needle.push('(');
    src.contains(needle.as_str())
}

fn nth_helpers() -> String {
    let mut s: String = String::new();
    s.push_str("fn __wrs_chars_nth(s: &str, n: i32) -> Option<i32> {\n");
    s.push_str("    if n < 0 || n >= s.len() as i32 {\n");
    s.push_str("        return None;\n");
    s.push_str("    }\n");
    s.push_str("    let bs = s.as_bytes();\n");
    s.push_str("    let b: i32 = bs[n as usize] as i32;\n");
    s.push_str("    Some(b)\n");
    s.push_str("}\n");
    s
}

fn src_has_strict_ffi(src: &str) -> bool {
    let mut m: String = String::from("#![");
    m.push_str("deny(improper_");
    m.push_str("ctypes_definitions)]");
    src.contains(m.as_str())
}

fn src_has_path_ends(src: &str) -> bool {
    let mut e: String = String::from(".ends");
    e.push('_');
    e.push_str("with(");
    let mut st: String = String::from(".start");
    st.push('s');
    st.push('_');
    st.push_str("with(");
    let mut sp: String = String::from(".strip");
    sp.push('_');
    sp.push_str("prefix(");
    let mut fnm: String = String::from(".file");
    fnm.push('_');
    fnm.push_str("name(");
    let mut fst: String = String::from(".file");
    fst.push('_');
    fst.push_str("stem(");
    let mut par: String = String::from(".par");
    par.push_str("ent(");
    let mut ext: String = String::from(".exte");
    ext.push_str("nsion(");
    if !src.contains(e.as_str())
        && !src.contains(st.as_str())
        && !src.contains(sp.as_str())
        && !src.contains(fnm.as_str())
        && !src.contains(fst.as_str())
        && !src.contains(par.as_str())
        && !src.contains(ext.as_str())
    {
        return false;
    }
    let mut p1: String = String::from("Path::new");
    p1.push('(');
    if src.contains(p1.as_str()) {
        return true;
    }
    let mut p2: String = String::from("PathBuf::new");
    p2.push('(');
    if src.contains(p2.as_str()) {
        return true;
    }
    let mut p2b: String = String::from("PathBuf::from");
    p2b.push('(');
    if src.contains(p2b.as_str()) {
        return true;
    }
    if src.contains("env::temp_dir(") {
        return true;
    }
    let mut p3: String = String::from("env::current");
    p3.push('_');
    p3.push_str("dir(");
    src.contains(p3.as_str())
}

fn path_helpers() -> String {
    let mut s: String = String::new();
    s.push_str("fn __wrs_path_ends_with(a: &str, b: &str) -> bool {\n");
    s.push_str("    if b.len() == 0 {\n");
    s.push_str("        return true;\n");
    s.push_str("    }\n");
    s.push_str("    let ab = a.as_bytes();\n");
    s.push_str("    let bb = b.as_bytes();\n");
    s.push_str("    let al: i32 = ab.len() as i32;\n");
    s.push_str("    let bl: i32 = bb.len() as i32;\n");
    s.push_str("    let abs_a: bool = al > 0 && ab[0] as i32 == 47;\n");
    s.push_str("    let abs_b: bool = bl > 0 && bb[0] as i32 == 47;\n");
    s.push_str("    if abs_b && !abs_a {\n");
    s.push_str("        return false;\n");
    s.push_str("    }\n");
    s.push_str("    let mut si: i32 = al;\n");
    s.push_str("    let mut ci: i32 = bl;\n");
    s.push_str("    while ci > 0 {\n");
    s.push_str("        while ci > 0 && bb[(ci - 1) as usize] as i32 == 47 {\n");
    s.push_str("            ci = ci - 1;\n");
    s.push_str("        }\n");
    s.push_str("        if ci == 0 {\n");
    s.push_str("            break;\n");
    s.push_str("        }\n");
    s.push_str("        let mut cs: i32 = ci - 1;\n");
    s.push_str("        while cs > 0 && bb[(cs - 1) as usize] as i32 != 47 {\n");
    s.push_str("            cs = cs - 1;\n");
    s.push_str("        }\n");
    s.push_str("        let clen: i32 = ci - cs;\n");
    s.push_str("        if clen == 1 && bb[cs as usize] as i32 == 46 && !(cs == 0 && !abs_b) {\n");
    s.push_str("            ci = cs;\n");
    s.push_str("            continue;\n");
    s.push_str("        }\n");
    s.push_str("        while si > 0 && ab[(si - 1) as usize] as i32 == 47 {\n");
    s.push_str("            si = si - 1;\n");
    s.push_str("        }\n");
    s.push_str("        if si == 0 {\n");
    s.push_str("            return false;\n");
    s.push_str("        }\n");
    s.push_str("        let mut ss: i32 = si - 1;\n");
    s.push_str("        while ss > 0 && ab[(ss - 1) as usize] as i32 != 47 {\n");
    s.push_str("            ss = ss - 1;\n");
    s.push_str("        }\n");
    s.push_str("        let slen: i32 = si - ss;\n");
    s.push_str("        if slen == 1 && ab[ss as usize] as i32 == 46 && !(ss == 0 && !abs_a) {\n");
    s.push_str("            si = ss;\n");
    s.push_str("            continue;\n");
    s.push_str("        }\n");
    s.push_str("        if slen != clen {\n");
    s.push_str("            return false;\n");
    s.push_str("        }\n");
    s.push_str("        let mut k: i32 = 0;\n");
    s.push_str("        while k < clen {\n");
    s.push_str("            if ab[(ss + k) as usize] as i32 != bb[(cs + k) as usize] as i32 {\n");
    s.push_str("                return false;\n");
    s.push_str("            }\n");
    s.push_str("            k = k + 1;\n");
    s.push_str("        }\n");
    s.push_str("        si = ss;\n");
    s.push_str("        ci = cs;\n");
    s.push_str("    }\n");
    s.push_str("    if abs_b {\n");
    s.push_str("        while si > 0 && ab[(si - 1) as usize] as i32 == 47 {\n");
    s.push_str("            si = si - 1;\n");
    s.push_str("        }\n");
    s.push_str("        if si > 0 {\n");
    s.push_str("            return false;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    true\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_path_starts_with(a: &str, b: &str) -> bool {\n");
    s.push_str("    let ab = a.as_bytes();\n");
    s.push_str("    let bb = b.as_bytes();\n");
    s.push_str("    let al: i32 = ab.len() as i32;\n");
    s.push_str("    let bl: i32 = bb.len() as i32;\n");
    s.push_str("    if bl == 0 {\n");
    s.push_str("        return true;\n");
    s.push_str("    }\n");
    s.push_str("    let abs_a: bool = al > 0 && ab[0] as i32 == 47;\n");
    s.push_str("    let abs_b: bool = bl > 0 && bb[0] as i32 == 47;\n");
    s.push_str("    if abs_a != abs_b {\n");
    s.push_str("        return false;\n");
    s.push_str("    }\n");
    s.push_str("    let mut sp: i32 = 0;\n");
    s.push_str("    let mut bp: i32 = 0;\n");
    s.push_str("    if abs_a {\n");
    s.push_str("        while sp < al && ab[sp] as i32 == 47 {\n");
    s.push_str("            sp = sp + 1;\n");
    s.push_str("        }\n");
    s.push_str("        while bp < bl && bb[bp] as i32 == 47 {\n");
    s.push_str("            bp = bp + 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    loop {\n");
    s.push_str("        let mut b_ok: bool = false;\n");
    s.push_str("        let mut bs: i32 = 0;\n");
    s.push_str("        let mut blen: i32 = 0;\n");
    s.push_str("        while !b_ok {\n");
    s.push_str("            while bp < bl && bb[bp] as i32 == 47 {\n");
    s.push_str("                bp = bp + 1;\n");
    s.push_str("            }\n");
    s.push_str("            if bp >= bl {\n");
    s.push_str("                return true;\n");
    s.push_str("            }\n");
    s.push_str("            bs = bp;\n");
    s.push_str("            while bp < bl && bb[bp] as i32 != 47 {\n");
    s.push_str("                bp = bp + 1;\n");
    s.push_str("            }\n");
    s.push_str("            blen = bp - bs;\n");
    s.push_str("            if blen == 1 && bb[bs] as i32 == 46 && !(bs == 0 && !abs_b) {\n");
    s.push_str("                b_ok = false;\n");
    s.push_str("            } else {\n");
    s.push_str("                b_ok = true;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("        let mut s_ok: bool = false;\n");
    s.push_str("        let mut ss: i32 = 0;\n");
    s.push_str("        let mut slen: i32 = 0;\n");
    s.push_str("        while !s_ok {\n");
    s.push_str("            while sp < al && ab[sp] as i32 == 47 {\n");
    s.push_str("                sp = sp + 1;\n");
    s.push_str("            }\n");
    s.push_str("            if sp >= al {\n");
    s.push_str("                return false;\n");
    s.push_str("            }\n");
    s.push_str("            ss = sp;\n");
    s.push_str("            while sp < al && ab[sp] as i32 != 47 {\n");
    s.push_str("                sp = sp + 1;\n");
    s.push_str("            }\n");
    s.push_str("            slen = sp - ss;\n");
    s.push_str("            if slen == 1 && ab[ss] as i32 == 46 && !(ss == 0 && !abs_a) {\n");
    s.push_str("                s_ok = false;\n");
    s.push_str("            } else {\n");
    s.push_str("                s_ok = true;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("        if slen != blen {\n");
    s.push_str("            return false;\n");
    s.push_str("        }\n");
    s.push_str("        let mut k: i32 = 0;\n");
    s.push_str("        while k < blen {\n");
    s.push_str("            if ab[(ss + k) as usize] as i32 != bb[(bs + k) as usize] as i32 {\n");
    s.push_str("                return false;\n");
    s.push_str("            }\n");
    s.push_str("            k = k + 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_path_strip_prefix_off(a: &str, b: &str) -> i32 {\n");
    s.push_str("    let ab = a.as_bytes();\n");
    s.push_str("    let bb = b.as_bytes();\n");
    s.push_str("    let al: i32 = ab.len() as i32;\n");
    s.push_str("    let bl: i32 = bb.len() as i32;\n");
    s.push_str("    if bl == 0 {\n");
    s.push_str("        return 0;\n");
    s.push_str("    }\n");
    s.push_str("    let abs_a: bool = al > 0 && ab[0] as i32 == 47;\n");
    s.push_str("    let abs_b: bool = bl > 0 && bb[0] as i32 == 47;\n");
    s.push_str("    if abs_a != abs_b {\n");
    s.push_str("        return -1;\n");
    s.push_str("    }\n");
    s.push_str("    let mut sp: i32 = 0;\n");
    s.push_str("    let mut bp: i32 = 0;\n");
    s.push_str("    if abs_a {\n");
    s.push_str("        while sp < al && ab[sp] as i32 == 47 {\n");
    s.push_str("            sp = sp + 1;\n");
    s.push_str("        }\n");
    s.push_str("        while bp < bl && bb[bp] as i32 == 47 {\n");
    s.push_str("            bp = bp + 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    let mut done: bool = false;\n");
    s.push_str("    while !done {\n");
    s.push_str("        let mut b_ok: bool = false;\n");
    s.push_str("        let mut bs: i32 = 0;\n");
    s.push_str("        let mut blen: i32 = 0;\n");
    s.push_str("        while !b_ok {\n");
    s.push_str("            while bp < bl && bb[bp] as i32 == 47 {\n");
    s.push_str("                bp = bp + 1;\n");
    s.push_str("            }\n");
    s.push_str("            if bp >= bl {\n");
    s.push_str("                done = true;\n");
    s.push_str("                break;\n");
    s.push_str("            }\n");
    s.push_str("            bs = bp;\n");
    s.push_str("            while bp < bl && bb[bp] as i32 != 47 {\n");
    s.push_str("                bp = bp + 1;\n");
    s.push_str("            }\n");
    s.push_str("            blen = bp - bs;\n");
    s.push_str("            if blen == 1 && bb[bs] as i32 == 46 && !(bs == 0 && !abs_b) {\n");
    s.push_str("                b_ok = false;\n");
    s.push_str("            } else {\n");
    s.push_str("                b_ok = true;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("        if done {\n");
    s.push_str("            break;\n");
    s.push_str("        }\n");
    s.push_str("        let mut s_ok: bool = false;\n");
    s.push_str("        let mut ss: i32 = 0;\n");
    s.push_str("        let mut slen: i32 = 0;\n");
    s.push_str("        while !s_ok {\n");
    s.push_str("            while sp < al && ab[sp] as i32 == 47 {\n");
    s.push_str("                sp = sp + 1;\n");
    s.push_str("            }\n");
    s.push_str("            if sp >= al {\n");
    s.push_str("                return -1;\n");
    s.push_str("            }\n");
    s.push_str("            ss = sp;\n");
    s.push_str("            while sp < al && ab[sp] as i32 != 47 {\n");
    s.push_str("                sp = sp + 1;\n");
    s.push_str("            }\n");
    s.push_str("            slen = sp - ss;\n");
    s.push_str("            if slen == 1 && ab[ss] as i32 == 46 && !(ss == 0 && !abs_a) {\n");
    s.push_str("                s_ok = false;\n");
    s.push_str("            } else {\n");
    s.push_str("                s_ok = true;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("        if slen != blen {\n");
    s.push_str("            return -1;\n");
    s.push_str("        }\n");
    s.push_str("        let mut k: i32 = 0;\n");
    s.push_str("        while k < blen {\n");
    s.push_str("            if ab[(ss + k) as usize] as i32 != bb[(bs + k) as usize] as i32 {\n");
    s.push_str("                return -1;\n");
    s.push_str("            }\n");
    s.push_str("            k = k + 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    loop {\n");
    s.push_str("        while sp < al && ab[sp] as i32 == 47 {\n");
    s.push_str("            sp = sp + 1;\n");
    s.push_str("        }\n");
    s.push_str("        if sp >= al {\n");
    s.push_str("            return sp;\n");
    s.push_str("        }\n");
    s.push_str("        let ss: i32 = sp;\n");
    s.push_str("        while sp < al && ab[sp] as i32 != 47 {\n");
    s.push_str("            sp = sp + 1;\n");
    s.push_str("        }\n");
    s.push_str("        let slen: i32 = sp - ss;\n");
    s.push_str("        if !(slen == 1 && ab[ss] as i32 == 46 && !(ss == 0 && !abs_a)) {\n");
    s.push_str("            return ss;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    -1\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_path_trim_end(a: &str) -> i32 {\n");
    s.push_str("    let ab = a.as_bytes();\n");
    s.push_str("    let al: i32 = ab.len() as i32;\n");
    s.push_str("    let abs_a: bool = al > 0 && ab[0] as i32 == 47;\n");
    s.push_str("    let mut e: i32 = al;\n");
    s.push_str("    loop {\n");
    s.push_str("        while e > 0 && ab[(e - 1) as usize] as i32 == 47 {\n");
    s.push_str("            e = e - 1;\n");
    s.push_str("        }\n");
    s.push_str("        if e == 0 {\n");
    s.push_str("            return 0;\n");
    s.push_str("        }\n");
    s.push_str("        let mut ss: i32 = e - 1;\n");
    s.push_str("        while ss > 0 && ab[(ss - 1) as usize] as i32 != 47 {\n");
    s.push_str("            ss = ss - 1;\n");
    s.push_str("        }\n");
    s.push_str("        let slen: i32 = e - ss;\n");
    s.push_str("        if slen == 1 && ab[ss as usize] as i32 == 46 && !(ss == 0 && !abs_a) {\n");
    s.push_str("            e = ss;\n");
    s.push_str("        } else {\n");
    s.push_str("            return e;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    0\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_path_file_name_off(a: &str) -> i32 {\n");
    s.push_str("    let ab = a.as_bytes();\n");
    s.push_str("    let mut e: i32 = ab.len() as i32;\n");
    s.push_str("    let mut res: i32 = -1;\n");
    s.push_str("    let mut go: bool = true;\n");
    s.push_str("    while go {\n");
    s.push_str("        while e > 0 && ab[(e - 1) as usize] as i32 == 47 {\n");
    s.push_str("            e = e - 1;\n");
    s.push_str("        }\n");
    s.push_str("        if e == 0 {\n");
    s.push_str("            go = false;\n");
    s.push_str("        } else {\n");
    s.push_str("            let mut s: i32 = e - 1;\n");
    s.push_str("            while s > 0 && ab[(s - 1) as usize] as i32 != 47 {\n");
    s.push_str("                s = s - 1;\n");
    s.push_str("            }\n");
    s.push_str("            let cl: i32 = e - s;\n");
    s.push_str("            if cl == 1 && ab[s as usize] as i32 == 46 {\n");
    s.push_str("                e = s;\n");
    s.push_str("            } else {\n");
    s.push_str("                if cl == 2 && ab[s as usize] as i32 == 46\n");
    s.push_str("                    && ab[(s + 1) as usize] as i32 == 46\n");
    s.push_str("                {\n");
    s.push_str("                    res = -1;\n");
    s.push_str("                } else {\n");
    s.push_str("                    res = s;\n");
    s.push_str("                }\n");
    s.push_str("                go = false;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    res\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_path_file_stem_len(a: &str) -> i32 {\n");
    s.push_str("    let off: i32 = __wrs_path_file_name_off(a);\n");
    s.push_str("    if off < 0 {\n");
    s.push_str("        return -1;\n");
    s.push_str("    }\n");
    s.push_str("    let ab = a.as_bytes();\n");
    s.push_str("    let mut e: i32 = ab.len() as i32;\n");
    s.push_str("    while e > 0 && ab[(e - 1) as usize] as i32 == 47 {\n");
    s.push_str("        e = e - 1;\n");
    s.push_str("    }\n");
    s.push_str("    let cl: i32 = e - off;\n");
    s.push_str("    let mut dot: i32 = -1;\n");
    s.push_str("    let mut k: i32 = off;\n");
    s.push_str("    while k < e {\n");
    s.push_str("        if ab[k as usize] as i32 == 46 {\n");
    s.push_str("            dot = k;\n");
    s.push_str("        }\n");
    s.push_str("        k = k + 1;\n");
    s.push_str("    }\n");
    s.push_str("    if dot <= off {\n");
    s.push_str("        return cl;\n");
    s.push_str("    }\n");
    s.push_str("    dot - off\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_path_extension_off(a: &str) -> i32 {\n");
    s.push_str("    let off: i32 = __wrs_path_file_name_off(a);\n");
    s.push_str("    if off < 0 {\n");
    s.push_str("        return -1;\n");
    s.push_str("    }\n");
    s.push_str("    let ab = a.as_bytes();\n");
    s.push_str("    let mut e: i32 = ab.len() as i32;\n");
    s.push_str("    while e > 0 && ab[(e - 1) as usize] as i32 == 47 {\n");
    s.push_str("        e = e - 1;\n");
    s.push_str("    }\n");
    s.push_str("    let mut dot: i32 = -1;\n");
    s.push_str("    let mut k: i32 = off;\n");
    s.push_str("    while k < e {\n");
    s.push_str("        if ab[k as usize] as i32 == 46 {\n");
    s.push_str("            dot = k;\n");
    s.push_str("        }\n");
    s.push_str("        k = k + 1;\n");
    s.push_str("    }\n");
    s.push_str("    if dot <= off {\n");
    s.push_str("        return -1;\n");
    s.push_str("    }\n");
    s.push_str("    dot + 1\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_path_parent_len(a: &str) -> i32 {\n");
    s.push_str("    let ab = a.as_bytes();\n");
    s.push_str("    let mut e: i32 = ab.len() as i32;\n");
    s.push_str("    let mut res: i32 = -1;\n");
    s.push_str("    let mut go: bool = true;\n");
    s.push_str("    let mut skipped: bool = false;\n");
    s.push_str("    while go {\n");
    s.push_str("        while e > 0 && ab[(e - 1) as usize] as i32 == 47 {\n");
    s.push_str("            e = e - 1;\n");
    s.push_str("        }\n");
    s.push_str("        if e == 0 {\n");
    s.push_str("            if skipped {\n");
    s.push_str("                res = 0;\n");
    s.push_str("            }\n");
    s.push_str("            go = false;\n");
    s.push_str("        } else {\n");
    s.push_str("            let mut s: i32 = e - 1;\n");
    s.push_str("            while s > 0 && ab[(s - 1) as usize] as i32 != 47 {\n");
    s.push_str("                s = s - 1;\n");
    s.push_str("            }\n");
    s.push_str("            let cl: i32 = e - s;\n");
    s.push_str("            if cl == 1 && ab[s as usize] as i32 == 46 {\n");
    s.push_str("                e = s;\n");
    s.push_str("                skipped = true;\n");
    s.push_str("            } else {\n");
    s.push_str("                let mut pe: i32 = s;\n");
    s.push_str("                while pe > 0 && ab[(pe - 1) as usize] as i32 == 47 {\n");
    s.push_str("                    pe = pe - 1;\n");
    s.push_str("                }\n");
    s.push_str("                if pe == 0 {\n");
    s.push_str("                    if s > 0 && ab[0] as i32 == 47 {\n");
    s.push_str("                        res = 1;\n");
    s.push_str("                    } else {\n");
    s.push_str("                        res = 0;\n");
    s.push_str("                    }\n");
    s.push_str("                } else {\n");
    s.push_str("                    res = pe;\n");
    s.push_str("                }\n");
    s.push_str("                go = false;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    res\n");
    s.push_str("}\n");
    s
}

pub fn prepare(src: &str) -> Result<crate::ast::AstProgram, crate::parser::ParseError> {
    let strict: bool = src_has_strict_ffi(src);
    let need_parse: bool = src_has_parse(src);
    let need_bs: bool = src_has_bsearch(src);
    let need_nth: bool = src_has_nth(src);
    let need_pends: bool = src_has_path_ends(src);
    let need_dur_try: bool = src_has_dur_try(src);
    let need_ovf: bool = src_has_overflowing(src);
    let mut extra: String = String::new();
    if need_parse {
        extra.push_str(&parse_helpers());
    }
    if need_bs {
        extra.push_str(&bsearch_helpers());
    }
    if need_nth {
        extra.push_str(&nth_helpers());
    }
    if need_pends {
        extra.push_str(&path_helpers());
    }
    if need_dur_try {
        extra.push_str(&dur_try_helpers());
    }
    if need_ovf {
        extra.push_str(&overflowing_helpers());
    }
    let mut prog: crate::ast::AstProgram = if extra.is_empty() {
        prepare_inner(src)?
    } else {
        let combined: String = format!("{}\n{}\n", src, extra);
        prepare_inner(combined.as_str())?
    };
    if strict {
        prog.ffi_strict = true;
    }
    Ok(prog)
}

fn prepare_inner(src: &str) -> Result<crate::ast::AstProgram, crate::parser::ParseError> {
    let bs = src.as_bytes();
    let n: usize = bs.len();
    let mut want_dbg: bool = false;
    let mut want_fmt: bool = false;
    let mut has_float: bool = false;
    let mut want_exp: bool = false;
    let mut want_utf8: bool = false;
    let mut want_lossy: bool = false;
    let mut want_vup: bool = false;
    let mut want_elen: bool = false;
    let mut dbg_specs: Vec<String> = Vec::new();
    let mut i: usize = 0;
    while i < n {
        if i + 2 < n && bs[i] == 123 && bs[i + 1] == 58 {
            let mut j: usize = i + 2;
            let mut lastb: u8 = 0;
            while j < n && j < i + 64 && bs[j] != 125 {
                lastb = bs[j];
                j += 1;
            }
            if j < n && bs[j] == 125 {
                want_fmt = true;
                if lastb == 101 || lastb == 69 {
                    want_exp = true;
                }
                if lastb == b'?' && (i == 0 || bs[i - 1] != b'{') {
                    want_dbg = true;
                    let mut spec: String = String::new();
                    let mut k: usize = i + 2;
                    while k < j {
                        spec.push(bs[k] as char);
                        k += 1;
                    }
                    if spec != "?" && spec != "#?" {
                        let mut ok: bool = spec.len() > 0 && spec.len() <= 48;
                        let sb = spec.as_bytes();
                        let mut sk: usize = 0;
                        while sk < sb.len() {
                            let c: u8 = sb[sk];
                            if c == 123 || c == 125 || c < 32 {
                                ok = false;
                            }
                            sk += 1;
                        }
                        if ok {
                            let mut dup: bool = false;
                            let mut di: usize = 0;
                            while di < dbg_specs.len() {
                                if dbg_specs[di] == spec {
                                    dup = true;
                                }
                                di += 1;
                            }
                            if !dup {
                                dbg_specs.push(spec);
                            }
                        }
                    }
                }
            }
        }
        if i + 3 < n && bs[i] == 123 && bs[i + 1] == 58 && bs[i + 2] == 63 && bs[i + 3] == 125 {
            if i == 0 {
                want_dbg = true;
            } else if bs[i - 1] != 123 {
                want_dbg = true;
            }
        }
        if i + 4 < n && bs[i] == 123 && bs[i + 1] == 58 && bs[i + 2] == 35 && bs[i + 3] == 63 && bs[i + 4] == 125 {
            if i == 0 {
                want_dbg = true;
            } else if bs[i - 1] != 123 {
                want_dbg = true;
            }
        }
        if i + 3 < n && bs[i] == 123 && bs[i + 1] == 58 && bs[i + 2] == 35 && bs[i + 3] == 125 {
            if i == 0 {
                want_fmt = true;
            } else if bs[i - 1] != 123 {
                want_fmt = true;
            }
        }
        if i + 1 < n && bs[i] == 123 && bs[i + 1] == 125 {
            if i == 0 {
                want_fmt = true;
            } else if bs[i - 1] != 123 {
                want_fmt = true;
            }
        }
        if i + 14 < n {
            if bs[i] == 102
                && bs[i + 1] == 114
                && bs[i + 2] == 111
                && bs[i + 3] == 109
                && bs[i + 4] == 95
                && bs[i + 5] == 117
                && bs[i + 6] == 116
                && bs[i + 7] == 102
                && bs[i + 8] == 56
                && bs[i + 9] == 95
                && bs[i + 10] == 108
                && bs[i + 11] == 111
                && bs[i + 12] == 115
                && bs[i + 13] == 115
                && bs[i + 14] == 121
            {
                want_lossy = true;
            }
        }
        if i + 8 < n {
            if bs[i] == 101
                && bs[i + 1] == 114
                && bs[i + 2] == 114
                && bs[i + 3] == 111
                && bs[i + 4] == 114
                && bs[i + 5] == 95
                && bs[i + 6] == 108
                && bs[i + 7] == 101
                && bs[i + 8] == 110
            {
                want_elen = true;
            }
        }
        if i + 10 < n {
            if bs[i] == 118
                && bs[i + 1] == 97
                && bs[i + 2] == 108
                && bs[i + 3] == 105
                && bs[i + 4] == 100
                && bs[i + 5] == 95
                && bs[i + 6] == 117
                && bs[i + 7] == 112
                && bs[i + 8] == 95
                && bs[i + 9] == 116
                && bs[i + 10] == 111
            {
                want_vup = true;
            }
        }
        if i + 8 < n {
            if bs[i] == 102
                && bs[i + 1] == 114
                && bs[i + 2] == 111
                && bs[i + 3] == 109
                && bs[i + 4] == 95
                && bs[i + 5] == 117
                && bs[i + 6] == 116
                && bs[i + 7] == 102
                && bs[i + 8] == 56
            {
                want_utf8 = true;
            }
        }
        if i + 2 < n {
            let a: u8 = bs[i];
            let b1: u8 = bs[i + 1];
            let c1: u8 = bs[i + 2];
            if a == 102 && b1 == 51 && c1 == 50 {
                has_float = true;
            }
            if a == 102 && b1 == 54 && c1 == 52 {
                has_float = true;
            }
            if a >= 48 && a <= 57 && b1 == 46 && c1 >= 48 && c1 <= 57 {
                has_float = true;
            }
            if a >= 48 && a <= 57 && (b1 == 101 || b1 == 69) && c1 >= 48 && c1 <= 57 {
                has_float = true;
            }
            if a >= 48 && a <= 57 && (b1 == 101 || b1 == 69) && (c1 == 43 || c1 == 45) {
                if i + 3 < n && bs[i + 3] >= 48 && bs[i + 3] <= 57 {
                    has_float = true;
                }
            }
            if a >= 48 && a <= 57 && (b1 == 46 || b1 == 101 || b1 == 69) && c1 >= 48 && c1 <= 57 {
                has_float = true;
            }
        }
        i += 1;
    }
    let mut utf8_src: String = String::new();
    if want_utf8 {
        utf8_src = utf8_helper();
    }
    if want_lossy {
        utf8_src = format!("{}{}", utf8_src, utf8_lossy_helper());
    }
    if want_vup {
        utf8_src = format!("{}{}", utf8_src, utf8_valid_up_to_helper());
    }
    if want_elen {
        utf8_src = format!("{}{}", utf8_src, utf8_error_len_helper());
    }
    if want_dbg {
        let prog: crate::ast::AstProgram = crate::parser::parse(src)?;
        let containers: Vec<String> = scan_container_types(src);
        let mut helpers: String = dbg_float_helpers();
        helpers = format!("{}{}", helpers, big_float_fmt_helpers());
        helpers = format!("{}{}", helpers, small_float_fmt_helpers());
        if want_exp {
            helpers = format!("{}{}", helpers, exp_float_helpers());
        }
        helpers = format!("{}{}", helpers, dbg_pad_helper());
        helpers = format!("{}{}", helpers, debug_helpers(&prog, &containers, &dbg_specs));
        let mut combined: String = format!("{}\n{}\n", src, helpers);
        if want_utf8 {
            combined = format!("{}{}", combined, utf8_src);
        }
        return crate::parser::parse(&combined);
    }
    if want_exp {
        let mut combined: String = format!(
            "{}\n{}\n{}\n",
            src,
            format!(
                "{}{}{}",
                dbg_float_helpers(),
                big_float_fmt_helpers(),
                small_float_fmt_helpers()
            ),
            exp_float_helpers()
        );
        if want_utf8 {
            combined = format!("{}{}", combined, utf8_src);
        }
        return crate::parser::parse(&combined);
    }
    if want_fmt && has_float {
        let fl_helpers: String = format!(
            "{}{}{}",
            dbg_float_helpers(),
            big_float_fmt_helpers(),
            small_float_fmt_helpers()
        );
        if want_utf8 {
            let combined: String = format!("{}\n{}\n{}", src, fl_helpers, utf8_src);
            return crate::parser::parse(&combined);
        }
        let combined: String = format!("{}\n{}\n", src, fl_helpers);
        return crate::parser::parse(&combined);
    }
    if want_utf8 {
        let combined: String = format!("{}\n{}\n", src, utf8_src);
        return crate::parser::parse(&combined);
    }
    crate::parser::parse(src)
}

fn small_float_fmt_helpers() -> String {
    let mut s: String = String::new();
    s.push_str("fn __wrs_sm_trim(l: &mut Vec<i64>) {\n");
    s.push_str("    let mut n: i32 = l.len() as i32;\n");
    s.push_str("    while n > 1 && l[(n - 1) as usize] == 0 {\n");
    s.push_str("        n = n - 1;\n");
    s.push_str("    }\n");
    s.push_str("    if n < l.len() as i32 {\n");
    s.push_str("        l.truncate(n as usize);\n");
    s.push_str("    }\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_sm_mul(l: &mut Vec<i64>, m: i64) {\n");
    s.push_str("    let mut carry: i64 = 0;\n");
    s.push_str("    let n: i32 = l.len() as i32;\n");
    s.push_str("    let mut i: i32 = 0;\n");
    s.push_str("    while i < n {\n");
    s.push_str("        let v: i64 = l[i as usize] * m + carry;\n");
    s.push_str("        carry = v / 1000000000;\n");
    s.push_str("        l[i as usize] = v - carry * 1000000000;\n");
    s.push_str("        i = i + 1;\n");
    s.push_str("    }\n");
    s.push_str("    while carry > 0 {\n");
    s.push_str("        l.push(carry - (carry / 1000000000) * 1000000000);\n");
    s.push_str("        carry = carry / 1000000000;\n");
    s.push_str("    }\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_sm_copy(v: &Vec<i64>) -> Vec<i64> {\n");
    s.push_str("    let mut o: Vec<i64> = Vec::new();\n");
    s.push_str("    let mut i: i32 = 0;\n");
    s.push_str("    while i < v.len() as i32 {\n");
    s.push_str("        o.push(v[i as usize]);\n");
    s.push_str("        i = i + 1;\n");
    s.push_str("    }\n");
    s.push_str("    o\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_sm_cmp(a: &Vec<i64>, b: &Vec<i64>) -> i32 {\n");
    s.push_str("    let mut la: i32 = a.len() as i32;\n");
    s.push_str("    while la > 1 && a[(la - 1) as usize] == 0 {\n");
    s.push_str("        la = la - 1;\n");
    s.push_str("    }\n");
    s.push_str("    let mut lb: i32 = b.len() as i32;\n");
    s.push_str("    while lb > 1 && b[(lb - 1) as usize] == 0 {\n");
    s.push_str("        lb = lb - 1;\n");
    s.push_str("    }\n");
    s.push_str("    if la != lb {\n");
    s.push_str("        if la < lb {\n");
    s.push_str("            return -1;\n");
    s.push_str("        }\n");
    s.push_str("        return 1;\n");
    s.push_str("    }\n");
    s.push_str("    let mut i: i32 = la - 1;\n");
    s.push_str("    while i >= 0 {\n");
    s.push_str("        if a[i as usize] != b[i as usize] {\n");
    s.push_str("            if a[i as usize] < b[i as usize] {\n");
    s.push_str("                return -1;\n");
    s.push_str("            }\n");
    s.push_str("            return 1;\n");
    s.push_str("        }\n");
    s.push_str("        i = i - 1;\n");
    s.push_str("    }\n");
    s.push_str("    0\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_sm_add(a: &Vec<i64>, b: &Vec<i64>) -> Vec<i64> {\n");
    s.push_str("    let mut out: Vec<i64> = Vec::new();\n");
    s.push_str("    let mut n: i32 = a.len() as i32;\n");
    s.push_str("    if b.len() as i32 > n {\n");
    s.push_str("        n = b.len() as i32;\n");
    s.push_str("    }\n");
    s.push_str("    let mut carry: i64 = 0;\n");
    s.push_str("    let mut i: i32 = 0;\n");
    s.push_str("    while i < n {\n");
    s.push_str("        let mut av: i64 = 0;\n");
    s.push_str("        if i < a.len() as i32 {\n");
    s.push_str("            av = a[i as usize];\n");
    s.push_str("        }\n");
    s.push_str("        let mut bv: i64 = 0;\n");
    s.push_str("        if i < b.len() as i32 {\n");
    s.push_str("            bv = b[i as usize];\n");
    s.push_str("        }\n");
    s.push_str("        let v: i64 = av + bv + carry;\n");
    s.push_str("        carry = v / 1000000000;\n");
    s.push_str("        out.push(v - carry * 1000000000);\n");
    s.push_str("        i = i + 1;\n");
    s.push_str("    }\n");
    s.push_str("    if carry > 0 {\n");
    s.push_str("        out.push(carry);\n");
    s.push_str("    }\n");
    s.push_str("    out\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_sm_sub(a: &Vec<i64>, b: &Vec<i64>) -> Vec<i64> {\n");
    s.push_str("    let mut out: Vec<i64> = Vec::new();\n");
    s.push_str("    let n: i32 = a.len() as i32;\n");
    s.push_str("    let mut borrow: i64 = 0;\n");
    s.push_str("    let mut i: i32 = 0;\n");
    s.push_str("    while i < n {\n");
    s.push_str("        let mut bv: i64 = 0;\n");
    s.push_str("        if i < b.len() as i32 {\n");
    s.push_str("            bv = b[i as usize];\n");
    s.push_str("        }\n");
    s.push_str("        let mut v: i64 = a[i as usize] - bv - borrow;\n");
    s.push_str("        if v < 0 {\n");
    s.push_str("            v = v + 1000000000;\n");
    s.push_str("            borrow = 1;\n");
    s.push_str("        } else {\n");
    s.push_str("            borrow = 0;\n");
    s.push_str("        }\n");
    s.push_str("        out.push(v);\n");
    s.push_str("        i = i + 1;\n");
    s.push_str("    }\n");
    s.push_str("    __wrs_sm_trim(&mut out);\n");
    s.push_str("    out\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_sm_digits(n0: &Vec<i64>) -> String {\n");
    s.push_str("    let mut cur: Vec<i64> = __wrs_sm_copy(n0);\n");
    s.push_str("    __wrs_sm_trim(&mut cur);\n");
    s.push_str("    let mut rev: String = String::new();\n");
    s.push_str("    loop {\n");
    s.push_str("        let mut carry: i64 = 0;\n");
    s.push_str("        let mut j: i32 = cur.len() as i32 - 1;\n");
    s.push_str("        while j >= 0 {\n");
    s.push_str("            let v: i64 = carry * 1000000000 + cur[j as usize];\n");
    s.push_str("            cur[j as usize] = v / 10;\n");
    s.push_str("            carry = v - (v / 10) * 10;\n");
    s.push_str("            j = j - 1;\n");
    s.push_str("        }\n");
    s.push_str("        rev.push((48 + carry as i32) as char);\n");
    s.push_str("        __wrs_sm_trim(&mut cur);\n");
    s.push_str("        if cur.len() == 1 && cur[0] == 0 {\n");
    s.push_str("            break;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    let rb = rev.as_bytes();\n");
    s.push_str("    let mut out: String = String::new();\n");
    s.push_str("    let mut k: i32 = rev.len() as i32 - 1;\n");
    s.push_str("    while k >= 0 {\n");
    s.push_str("        out.push(rb[k as usize] as char);\n");
    s.push_str("        k = k - 1;\n");
    s.push_str("    }\n");
    s.push_str("    out\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_dbgsmall(ax: f64, is32: i32, is_dbg: i32) -> String {\n");
    s.push_str("    let bits: i64 = f64_bits(ax);\n");
    s.push_str("    let exp: i32 = ((bits >> 52) as i32) & 2047;\n");
    s.push_str("    let mut mant: i64 = bits & 4503599627370495;\n");
    s.push_str("    let mut e64: i32 = -1074;\n");
    s.push_str("    if exp > 0 {\n");
    s.push_str("        mant = mant + 4503599627370496;\n");
    s.push_str("        e64 = exp - 1075;\n");
    s.push_str("    }\n");
    s.push_str("    let k: i32 = 0 - e64;\n");
    s.push_str("    let mut b: Vec<i64> = Vec::new();\n");
    s.push_str("    b.push(1);\n");
    s.push_str("    let mut i: i32 = 0;\n");
    s.push_str("    while i < k {\n");
    s.push_str("        __wrs_sm_mul(&mut b, 5);\n");
    s.push_str("        i = i + 1;\n");
    s.push_str("    }\n");
    s.push_str("    let mut n: Vec<i64> = Vec::new();\n");
    s.push_str("    let mut mm: i64 = mant;\n");
    s.push_str("    while mm > 0 {\n");
    s.push_str("        n.push(mm % 1000000000);\n");
    s.push_str("        mm = mm / 1000000000;\n");
    s.push_str("    }\n");
    s.push_str("    if n.len() as i32 == 0 {\n");
    s.push_str("        n.push(0);\n");
    s.push_str("    }\n");
    s.push_str("    let mut i5: i32 = 0;\n");
    s.push_str("    while i5 < k {\n");
    s.push_str("        __wrs_sm_mul(&mut n, 5);\n");
    s.push_str("        i5 = i5 + 1;\n");
    s.push_str("    }\n");
    s.push_str("    let ds: String = __wrs_sm_digits(&n);\n");
    s.push_str("    let db = ds.as_bytes();\n");
    s.push_str("    let dn: i32 = db.len() as i32;\n");
    s.push_str("    let e32f: i32 = e64 + 52;\n");
    s.push_str("    let mut parity: i64 = mant & 1;\n");
    s.push_str("    let mut powtwo: bool = false;\n");
    s.push_str("    let mut ss: i32 = -1;\n");
    s.push_str("    if is32 == 1 {\n");
    s.push_str("        if e32f >= -126 {\n");
    s.push_str("            let mut pv: i64 = mant;\n");
    s.push_str("            let mut si: i32 = 0;\n");
    s.push_str("            while si < 29 {\n");
    s.push_str("                pv = pv / 2;\n");
    s.push_str("                si = si + 1;\n");
    s.push_str("            }\n");
    s.push_str("            parity = pv % 2;\n");
    s.push_str("            ss = 28;\n");
    s.push_str("            if mant == 4503599627370496 {\n");
    s.push_str("                powtwo = true;\n");
    s.push_str("            }\n");
    s.push_str("        } else {\n");
    s.push_str("            let sh: i32 = 926 - exp;\n");
    s.push_str("            let mut pv: i64 = mant;\n");
    s.push_str("            let mut si: i32 = 0;\n");
    s.push_str("            while si < sh {\n");
    s.push_str("                pv = pv / 2;\n");
    s.push_str("                si = si + 1;\n");
    s.push_str("            }\n");
    s.push_str("            parity = pv % 2;\n");
    s.push_str("            ss = 0 - 150 - e64;\n");
    s.push_str("        }\n");
    s.push_str("    } else {\n");
    s.push_str("        if exp > 0 && mant == 4503599627370496 {\n");
    s.push_str("            powtwo = true;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    let mut aa: i64 = 1;\n");
    s.push_str("    if powtwo {\n");
    s.push_str("        aa = 2;\n");
    s.push_str("    }\n");
    s.push_str("    let mut gg: i64 = 1;\n");
    s.push_str("    let mut mval: Vec<i64> = __wrs_sm_copy(&n);\n");
    s.push_str("    let mut u0: Vec<i64> = __wrs_sm_copy(&b);\n");
    s.push_str("    if ss >= 0 {\n");
    s.push_str("        let mut di: i32 = 0;\n");
    s.push_str("        while di < ss {\n");
    s.push_str("            __wrs_sm_mul(&mut u0, 2);\n");
    s.push_str("            di = di + 1;\n");
    s.push_str("        }\n");
    s.push_str("    } else {\n");
    s.push_str("        let mut di: i32 = 0;\n");
    s.push_str("        while di < 0 - ss {\n");
    s.push_str("            __wrs_sm_mul(&mut mval, 2);\n");
    s.push_str("            di = di + 1;\n");
    s.push_str("            gg = gg * 2;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    let sf: i64 = gg * aa;\n");
    s.push_str("    __wrs_sm_mul(&mut mval, aa);\n");
    s.push_str("    let mut upper: Vec<i64> = __wrs_sm_copy(&u0);\n");
    s.push_str("    __wrs_sm_mul(&mut upper, aa);\n");
    s.push_str("    let mut haslow: bool = false;\n");
    s.push_str("    let mut lowb: Vec<i64> = Vec::new();\n");
    s.push_str("    if __wrs_sm_cmp(&mval, &u0) >= 0 {\n");
    s.push_str("        lowb = __wrs_sm_sub(&mval, &u0);\n");
    s.push_str("        haslow = true;\n");
    s.push_str("    }\n");
    s.push_str("    let upb: Vec<i64> = __wrs_sm_add(&mval, &upper);\n");
    s.push_str("    let mut m: i32 = 1;\n");
    s.push_str("    let mut found: bool = false;\n");
    s.push_str("    let mut rsel: i32 = 0;\n");
    s.push_str("    let mut dsel: i64 = 0;\n");
    s.push_str("    let mut msel: i32 = 0;\n");
    s.push_str("    while m <= 17 && m <= dn && !found {\n");
    s.push_str("        let mut d: i64 = 0;\n");
    s.push_str("        let mut j: i32 = 0;\n");
    s.push_str("        while j < m {\n");
    s.push_str("            d = d * 10 + ((db[j as usize] as i32) - 48) as i64;\n");
    s.push_str("            j = j + 1;\n");
    s.push_str("        }\n");
    s.push_str("        let mut r: i32 = dn - m;\n");
    s.push_str("        if m < dn {\n");
    s.push_str("            let nx: i32 = (db[m as usize] as i32) - 48;\n");
    s.push_str("            let mut roundup: bool = false;\n");
    s.push_str("            if nx > 5 {\n");
    s.push_str("                roundup = true;\n");
    s.push_str("            } else if nx == 5 {\n");
    s.push_str("                let mut st: bool = false;\n");
    s.push_str("                let mut q: i32 = m + 1;\n");
    s.push_str("                while q < dn {\n");
    s.push_str("                    if db[q as usize] != 48 {\n");
    s.push_str("                        st = true;\n");
    s.push_str("                    }\n");
    s.push_str("                    q = q + 1;\n");
    s.push_str("                }\n");
    s.push_str("                if st {\n");
    s.push_str("                    roundup = true;\n");
    s.push_str("                } else if d % 2 == 1 {\n");
    s.push_str("                    roundup = true;\n");
    s.push_str("                }\n");
    s.push_str("            }\n");
    s.push_str("            if roundup {\n");
    s.push_str("                d = d + 1;\n");
    s.push_str("                let mut pw: i64 = 1;\n");
    s.push_str("                let mut t2: i32 = 0;\n");
    s.push_str("                while t2 < m {\n");
    s.push_str("                    pw = pw * 10;\n");
    s.push_str("                    t2 = t2 + 1;\n");
    s.push_str("                }\n");
    s.push_str("                if d >= pw {\n");
    s.push_str("                    d = d / 10;\n");
    s.push_str("                    r = r + 1;\n");
    s.push_str("                }\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("        let mut ca: Vec<i64> = Vec::new();\n");
    s.push_str("        let mut dd: i64 = d;\n");
    s.push_str("        while dd > 0 {\n");
    s.push_str("            ca.push(dd % 1000000000);\n");
    s.push_str("            dd = dd / 1000000000;\n");
    s.push_str("        }\n");
    s.push_str("        if ca.len() as i32 == 0 {\n");
    s.push_str("            ca.push(0);\n");
    s.push_str("        }\n");
    s.push_str("        let mut p: i64 = 1;\n");
    s.push_str("        let rm9: i32 = r % 9;\n");
    s.push_str("        let mut ri: i32 = 0;\n");
    s.push_str("        while ri < rm9 {\n");
    s.push_str("            p = p * 10;\n");
    s.push_str("            ri = ri + 1;\n");
    s.push_str("        }\n");
    s.push_str("        __wrs_sm_mul(&mut ca, p);\n");
    s.push_str("        let z: i32 = r / 9;\n");
    s.push_str("        let mut zi: i32 = 0;\n");
    s.push_str("        while zi < z {\n");
    s.push_str("            __wrs_sm_mul(&mut ca, 1000000000);\n");
    s.push_str("            zi = zi + 1;\n");
    s.push_str("        }\n");
    s.push_str("        __wrs_sm_mul(&mut ca, sf);\n");
    s.push_str("        let cu: i32 = __wrs_sm_cmp(&ca, &upb);\n");
    s.push_str("        let mut ok: bool = cu <= 0;\n");
    s.push_str("        if ok && cu == 0 && parity != 0 {\n");
    s.push_str("            ok = false;\n");
    s.push_str("        }\n");
    s.push_str("        if ok && haslow {\n");
    s.push_str("            let cl: i32 = __wrs_sm_cmp(&ca, &lowb);\n");
    s.push_str("            if cl < 0 {\n");
    s.push_str("                ok = false;\n");
    s.push_str("            }\n");
    s.push_str("            if cl == 0 && parity != 0 {\n");
    s.push_str("                ok = false;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("        if ok {\n");
    s.push_str("            dsel = d;\n");
    s.push_str("            rsel = r;\n");
    s.push_str("            msel = m;\n");
    s.push_str("            found = true;\n");
    s.push_str("        }\n");
    s.push_str("        m = m + 1;\n");
    s.push_str("    }\n");
    s.push_str("    if !found {\n");
    s.push_str("        unreachable!();\n");
    s.push_str("    }\n");
    s.push_str("    let mut dd2: i64 = dsel;\n");
    s.push_str("    let mut pw2: i64 = 1;\n");
    s.push_str("    while pw2 * 10 <= dd2 {\n");
    s.push_str("        pw2 = pw2 * 10;\n");
    s.push_str("    }\n");
    s.push_str("    let mut outd: String = String::new();\n");
    s.push_str("    while pw2 >= 1 {\n");
    s.push_str("        let dg: i64 = dd2 / pw2;\n");
    s.push_str("        outd.push((48 + dg as i32) as char);\n");
    s.push_str("        dd2 = dd2 - dg * pw2;\n");
    s.push_str("        pw2 = pw2 / 10;\n");
    s.push_str("    }\n");
    s.push_str("    let ob = outd.as_bytes();\n");
    s.push_str("    let mut len2: i32 = outd.len() as i32;\n");
    s.push_str("    while len2 > 1 && ob[(len2 - 1) as usize] == 48 {\n");
    s.push_str("        len2 = len2 - 1;\n");
    s.push_str("    }\n");
    s.push_str("    let e10: i32 = (msel - 1) + rsel - k;\n");
    s.push_str("    let mut out: String = String::new();\n");
    s.push_str("    if is_dbg == 1 {\n");
    s.push_str("        out.push(ob[0] as char);\n");
    s.push_str("        if len2 > 1 {\n");
    s.push_str("            out.push('.');\n");
    s.push_str("            let mut i3: i32 = 1;\n");
    s.push_str("            while i3 < len2 {\n");
    s.push_str("                out.push(ob[i3 as usize] as char);\n");
    s.push_str("                i3 = i3 + 1;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("        out.push('e');\n");
    s.push_str("        let mut ea: i32 = e10;\n");
    s.push_str("        if ea < 0 {\n");
    s.push_str("            out.push('-');\n");
    s.push_str("            ea = 0 - ea;\n");
    s.push_str("        }\n");
    s.push_str("        let mut ep: i32 = 1;\n");
    s.push_str("        while ep * 10 <= ea {\n");
    s.push_str("            ep = ep * 10;\n");
    s.push_str("        }\n");
    s.push_str("        while ep >= 1 {\n");
    s.push_str("            out.push((48 + ea / ep) as char);\n");
    s.push_str("            ea = ea - (ea / ep) * ep;\n");
    s.push_str("            ep = ep / 10;\n");
    s.push_str("        }\n");
    s.push_str("    } else {\n");
    s.push_str("        out.push_str(\"0.\");\n");
    s.push_str("        let mut zc: i32 = 0 - e10 - 1;\n");
    s.push_str("        while zc > 0 {\n");
    s.push_str("            out.push('0');\n");
    s.push_str("            zc = zc - 1;\n");
    s.push_str("        }\n");
    s.push_str("        let mut i4: i32 = 0;\n");
    s.push_str("        while i4 < len2 {\n");
    s.push_str("            out.push(ob[i4 as usize] as char);\n");
    s.push_str("            i4 = i4 + 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    out\n");
    s.push_str("}\n");
    s.push_str("\n");
    s.push_str("fn __wrs_precsmall(ax: f64, p: i32, upper: i32) -> String {\n");
    s.push_str("    let bits: i64 = f64_bits(ax);\n");
    s.push_str("    let exp: i32 = ((bits >> 52) as i32) & 2047;\n");
    s.push_str("    let mut mant: i64 = bits & 4503599627370495;\n");
    s.push_str("    let mut e64: i32 = -1074;\n");
    s.push_str("    if exp > 0 {\n");
    s.push_str("        mant = mant + 4503599627370496;\n");
    s.push_str("        e64 = exp - 1075;\n");
    s.push_str("    }\n");
    s.push_str("    let k: i32 = 0 - e64;\n");
    s.push_str("    let mut n: Vec<i64> = Vec::new();\n");
    s.push_str("    let mut mm: i64 = mant;\n");
    s.push_str("    while mm > 0 {\n");
    s.push_str("        n.push(mm % 1000000000);\n");
    s.push_str("        mm = mm / 1000000000;\n");
    s.push_str("    }\n");
    s.push_str("    if n.len() as i32 == 0 {\n");
    s.push_str("        n.push(0);\n");
    s.push_str("    }\n");
    s.push_str("    let mut i5: i32 = 0;\n");
    s.push_str("    while i5 < k {\n");
    s.push_str("        __wrs_sm_mul(&mut n, 5);\n");
    s.push_str("        i5 = i5 + 1;\n");
    s.push_str("    }\n");
    s.push_str("    let ds: String = __wrs_sm_digits(&n);\n");
    s.push_str("    let db = ds.as_bytes();\n");
    s.push_str("    let dn: i32 = ds.len() as i32;\n");
    s.push_str("    let keep: i32 = p + 1;\n");
    s.push_str("    let mut up: bool = false;\n");
    s.push_str("    if dn > keep {\n");
    s.push_str("        let d: i32 = (db[keep as usize] as i32) - 48;\n");
    s.push_str("        if d > 5 {\n");
    s.push_str("            up = true;\n");
    s.push_str("        } else if d == 5 {\n");
    s.push_str("            let mut rest: bool = false;\n");
    s.push_str("            let mut q: i32 = keep + 1;\n");
    s.push_str("            while q < dn {\n");
    s.push_str("                if db[q as usize] != 48 {\n");
    s.push_str("                    rest = true;\n");
    s.push_str("                }\n");
    s.push_str("                q = q + 1;\n");
    s.push_str("            }\n");
    s.push_str("            let last: i32 = (db[(keep - 1) as usize] as i32) - 48;\n");
    s.push_str("            if rest || last % 2 == 1 {\n");
    s.push_str("                up = true;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    let mut digs: Vec<i32> = Vec::new();\n");
    s.push_str("    let mut i: i32 = 0;\n");
    s.push_str("    while i < keep {\n");
    s.push_str("        let mut dg: i32 = 0;\n");
    s.push_str("        if i < dn {\n");
    s.push_str("            dg = (db[i as usize] as i32) - 48;\n");
    s.push_str("        }\n");
    s.push_str("        digs.push(dg);\n");
    s.push_str("        i = i + 1;\n");
    s.push_str("    }\n");
    s.push_str("    let mut e10: i32 = dn - 1 - k;\n");
    s.push_str("    if up {\n");
    s.push_str("        let mut j: i32 = keep - 1;\n");
    s.push_str("        let mut done: bool = false;\n");
    s.push_str("        while j >= 0 && !done {\n");
    s.push_str("            if digs[j as usize] == 9 {\n");
    s.push_str("                digs[j as usize] = 0;\n");
    s.push_str("                j = j - 1;\n");
    s.push_str("            } else {\n");
    s.push_str("                digs[j as usize] = digs[j as usize] + 1;\n");
    s.push_str("                done = true;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("        if !done {\n");
    s.push_str("            e10 = e10 + 1;\n");
    s.push_str("            let mut z: i32 = 1;\n");
    s.push_str("            while z < keep {\n");
    s.push_str("                digs[z as usize] = 0;\n");
    s.push_str("                z = z + 1;\n");
    s.push_str("            }\n");
    s.push_str("            digs[0] = 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    let mut out: String = String::new();\n");
    s.push_str("    out.push((48 + digs[0]) as char);\n");
    s.push_str("    if p > 0 {\n");
    s.push_str("        out.push('.');\n");
    s.push_str("        let mut i2: i32 = 1;\n");
    s.push_str("        while i2 < keep {\n");
    s.push_str("            out.push((48 + digs[i2 as usize]) as char);\n");
    s.push_str("            i2 = i2 + 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    if upper == 1 {\n");
    s.push_str("        out.push('E');\n");
    s.push_str("    } else {\n");
    s.push_str("        out.push('e');\n");
    s.push_str("    }\n");
    s.push_str("    let mut ea: i32 = e10;\n");
    s.push_str("    if ea < 0 {\n");
    s.push_str("        out.push('-');\n");
    s.push_str("        ea = 0 - ea;\n");
    s.push_str("    }\n");
    s.push_str("    let mut ep: i32 = 1;\n");
    s.push_str("    while ep * 10 <= ea {\n");
    s.push_str("        ep = ep * 10;\n");
    s.push_str("    }\n");
    s.push_str("    while ep >= 1 {\n");
    s.push_str("        out.push((48 + ea / ep) as char);\n");
    s.push_str("        ea = ea - (ea / ep) * ep;\n");
    s.push_str("        ep = ep / 10;\n");
    s.push_str("    }\n");
    s.push_str("    out\n");
    s.push_str("}\n");

    s
}

fn big_float_fmt_helpers() -> String {
    let mut s: String = String::new();
    s.push_str("fn __wrs_pad9(v: i64) -> String {\n");
    s.push_str("    let mut s: String = String::new();\n");
    s.push_str("    let mut d: i64 = 100000000;\n");
    s.push_str("    while d >= 1 {\n");
    s.push_str("        let dg: i64 = (v / d) % 10;\n");
    s.push_str("        s.push((48 + dg as i32) as char);\n");
    s.push_str("        d = d / 10;\n");
    s.push_str("    }\n");
    s.push_str("    s\n");
    s.push_str("}\n");
    s.push_str("\n");
    s.push_str("fn __wrs_fmt_big(x: f64, prec: i32, neg: i32) -> String {\n");
    s.push_str("    let bits: i64 = f64_bits(x);\n");
    s.push_str("    let mut exp: i32 = ((bits >> 52) as i32) & 2047;\n");
    s.push_str("    let mut mant: i64 = bits & 4503599627370495;\n");
    s.push_str("    if exp > 0 {\n");
    s.push_str("        mant = mant + 4503599627370496;\n");
    s.push_str("    }\n");
    s.push_str("    let mut e: i32 = exp - 1075;\n");
    s.push_str("    let mut limbs: Vec<i64> = Vec::new();\n");
    s.push_str("    let mut mm: i64 = mant;\n");
    s.push_str("    while mm > 0 {\n");
    s.push_str("        limbs.push(mm % 1000000000);\n");
    s.push_str("        mm = mm / 1000000000;\n");
    s.push_str("    }\n");
    s.push_str("    if limbs.len() == 0 {\n");
    s.push_str("        limbs.push(0);\n");
    s.push_str("    }\n");
    s.push_str("    while e > 0 {\n");
    s.push_str("        let mut carry: i64 = 0;\n");
    s.push_str("        let mut i: i32 = 0;\n");
    s.push_str("        let ln: i32 = limbs.len() as i32;\n");
    s.push_str("        while i < ln {\n");
    s.push_str("            let v: i64 = limbs[i as usize] * 2 + carry;\n");
    s.push_str("            carry = v / 1000000000;\n");
    s.push_str("            limbs[i as usize] = v % 1000000000;\n");
    s.push_str("            i = i + 1;\n");
    s.push_str("        }\n");
    s.push_str("        if carry > 0 {\n");
    s.push_str("            limbs.push(carry);\n");
    s.push_str("        }\n");
    s.push_str("        e = e - 1;\n");
    s.push_str("    }\n");
    s.push_str("    let mut s: String = String::new();\n");
    s.push_str("    if neg != 0 {\n");
    s.push_str("        s.push('-');\n");
    s.push_str("    }\n");
    s.push_str("    let mut li: i32 = limbs.len() as i32 - 1;\n");
    s.push_str("    while li >= 0 {\n");
    s.push_str("        let v2: i64 = limbs[li as usize];\n");
    s.push_str("        if li == limbs.len() as i32 - 1 {\n");
    s.push_str("            s.push_str(&format!(\"{}\", v2));\n");
    s.push_str("        } else {\n");
    s.push_str("            s.push_str(&__wrs_pad9(v2));\n");
    s.push_str("        }\n");
    s.push_str("        li = li - 1;\n");
    s.push_str("    }\n");
    s.push_str("    if prec > 0 {\n");
    s.push_str("        s.push('.');\n");
    s.push_str("        let mut i2: i32 = 0;\n");
    s.push_str("        while i2 < prec {\n");
    s.push_str("            s.push('0');\n");
    s.push_str("            i2 = i2 + 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    s\n");
    s.push_str("}\n");
    s.push_str("\n");
    s.push_str("fn __wrs_fmt_prec(x: f64, prec: i32) -> String {\n");
    s.push_str("    let bits: i64 = f64_bits(x);\n");
    s.push_str("    let neg: bool = (bits >> 63) != 0;\n");
    s.push_str("    let exp: i32 = ((bits >> 52) as i32) & 2047;\n");
    s.push_str("    let mut mant: i64 = bits & 4503599627370495;\n");
    s.push_str("    let mut e: i32 = 0;\n");
    s.push_str("    if exp == 0 {\n");
    s.push_str("        if mant == 0 {\n");
    s.push_str("            let mut zs: String = String::new();\n");
    s.push_str("            if neg {\n");
    s.push_str("                zs.push('-');\n");
    s.push_str("            }\n");
    s.push_str("            zs.push('0');\n");
    s.push_str("            if prec > 0 {\n");
    s.push_str("                zs.push('.');\n");
    s.push_str("                let mut zi: i32 = 0;\n");
    s.push_str("                while zi < prec {\n");
    s.push_str("                    zs.push('0');\n");
    s.push_str("                    zi = zi + 1;\n");
    s.push_str("                }\n");
    s.push_str("            }\n");
    s.push_str("            return zs;\n");
    s.push_str("        }\n");
    s.push_str("        e = -1074;\n");
    s.push_str("    } else {\n");
    s.push_str("        mant = mant + 4503599627370496;\n");
    s.push_str("        e = exp - 1075;\n");
    s.push_str("    }\n");
    s.push_str("    let mut limbs: Vec<i64> = Vec::new();\n");
    s.push_str("    limbs.push(mant % 1000000000);\n");
    s.push_str("    limbs.push(mant / 1000000000);\n");
    s.push_str("    let mut pi: i32 = 0;\n");
    s.push_str("    while pi < prec {\n");
    s.push_str("        let mut carry: i64 = 0;\n");
    s.push_str("        let mut li: i32 = 0;\n");
    s.push_str("        while li < limbs.len() as i32 {\n");
    s.push_str("            let v: i64 = limbs[li as usize] * 10 + carry;\n");
    s.push_str("            limbs[li as usize] = v % 1000000000;\n");
    s.push_str("            carry = v / 1000000000;\n");
    s.push_str("            li = li + 1;\n");
    s.push_str("        }\n");
    s.push_str("        if carry > 0 {\n");
    s.push_str("            limbs.push(carry);\n");
    s.push_str("        }\n");
    s.push_str("        pi = pi + 1;\n");
    s.push_str("    }\n");
    s.push_str("    if e >= 0 {\n");
    s.push_str("        let mut gi: i32 = 0;\n");
    s.push_str("        while gi < e {\n");
    s.push_str("            let mut carry: i64 = 0;\n");
    s.push_str("            let mut li: i32 = 0;\n");
    s.push_str("            while li < limbs.len() as i32 {\n");
    s.push_str("                let v: i64 = limbs[li as usize] * 2 + carry;\n");
    s.push_str("                limbs[li as usize] = v % 1000000000;\n");
    s.push_str("                carry = v / 1000000000;\n");
    s.push_str("                li = li + 1;\n");
    s.push_str("            }\n");
    s.push_str("            if carry > 0 {\n");
    s.push_str("                limbs.push(carry);\n");
    s.push_str("            }\n");
    s.push_str("            gi = gi + 1;\n");
    s.push_str("        }\n");
    s.push_str("    } else {\n");
    s.push_str("        let k: i32 = 0 - e;\n");
    s.push_str("        let mut any_low: bool = false;\n");
    s.push_str("        let mut halfbit: bool = false;\n");
    s.push_str("        let mut step: i32 = 0;\n");
    s.push_str("        while step < k {\n");
    s.push_str("            let mut carry: i64 = 0;\n");
    s.push_str("            let mut li: i32 = limbs.len() as i32 - 1;\n");
    s.push_str("            while li >= 0 {\n");
    s.push_str("                let cur: i64 = carry * 1000000000 + limbs[li as usize];\n");
    s.push_str("                limbs[li as usize] = cur / 2;\n");
    s.push_str("                carry = cur % 2;\n");
    s.push_str("                li = li - 1;\n");
    s.push_str("            }\n");
    s.push_str("            if step == k - 1 {\n");
    s.push_str("                if carry != 0 {\n");
    s.push_str("                    halfbit = true;\n");
    s.push_str("                }\n");
    s.push_str("            } else {\n");
    s.push_str("                if carry != 0 {\n");
    s.push_str("                    any_low = true;\n");
    s.push_str("                }\n");
    s.push_str("            }\n");
    s.push_str("            step = step + 1;\n");
    s.push_str("        }\n");
    s.push_str("        let mut up: bool = false;\n");
    s.push_str("        if halfbit {\n");
    s.push_str("            if any_low {\n");
    s.push_str("                up = true;\n");
    s.push_str("            } else if limbs[0] % 2 != 0 {\n");
    s.push_str("                up = true;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("        if up {\n");
    s.push_str("            let mut carry: i64 = 1;\n");
    s.push_str("            let mut li: i32 = 0;\n");
    s.push_str("            while li < limbs.len() as i32 && carry != 0 {\n");
    s.push_str("                let v: i64 = limbs[li as usize] + carry;\n");
    s.push_str("                limbs[li as usize] = v % 1000000000;\n");
    s.push_str("                carry = v / 1000000000;\n");
    s.push_str("                li = li + 1;\n");
    s.push_str("            }\n");
    s.push_str("            if carry > 0 {\n");
    s.push_str("                limbs.push(carry);\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    let mut top: i32 = limbs.len() as i32 - 1;\n");
    s.push_str("    while top > 0 && limbs[top as usize] == 0 {\n");
    s.push_str("        top = top - 1;\n");
    s.push_str("    }\n");
    s.push_str("    let mut ds: String = String::new();\n");
    s.push_str("    let mut ti: i32 = top;\n");
    s.push_str("    while ti >= 0 {\n");
    s.push_str("        let v: i64 = limbs[ti as usize];\n");
    s.push_str("        if ti == top {\n");
    s.push_str("            ds.push_str(&format!(\"{}\", v));\n");
    s.push_str("        } else {\n");
    s.push_str("            ds.push_str(&__wrs_pad9(v));\n");
    s.push_str("        }\n");
    s.push_str("        ti = ti - 1;\n");
    s.push_str("    }\n");
    s.push_str("    let mut out: String = String::new();\n");
    s.push_str("    if neg {\n");
    s.push_str("        out.push('-');\n");
    s.push_str("    }\n");
    s.push_str("    let n: i32 = ds.len() as i32;\n");
    s.push_str("    if prec == 0 {\n");
    s.push_str("        out.push_str(ds.as_str());\n");
    s.push_str("    } else if n <= prec {\n");
    s.push_str("        out.push_str(\"0.\");\n");
    s.push_str("        let mut zi: i32 = 0;\n");
    s.push_str("        while zi < prec - n {\n");
    s.push_str("            out.push('0');\n");
    s.push_str("            zi = zi + 1;\n");
    s.push_str("        }\n");
    s.push_str("        out.push_str(ds.as_str());\n");
    s.push_str("    } else {\n");
    s.push_str("        let cut: usize = (n - prec) as usize;\n");
    s.push_str("        out.push_str(&ds[0..cut]);\n");
    s.push_str("        out.push('.');\n");
    s.push_str("        out.push_str(&ds[cut..]);\n");
    s.push_str("    }\n");
    s.push_str("    out\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_fmt_prec_f32(x: f32, prec: i32) -> String {\n");
    s.push_str("    __wrs_fmt_prec(x as f64, prec)\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_exp_prec(x: f64, p: i32, upper: i32) -> String {\n");
    s.push_str("    let bits: i64 = f64_bits(x);\n");
    s.push_str("    let neg: bool = (bits >> 63) != 0;\n");
    s.push_str("    let exp: i32 = ((bits >> 52) as i32) & 2047;\n");
    s.push_str("    let mut mant: i64 = bits & 4503599627370495;\n");
    s.push_str("    let mut e: i32 = 0;\n");
    s.push_str("    if exp == 0 {\n");
    s.push_str("        if mant == 0 {\n");
    s.push_str("            let mut zs: String = String::new();\n");
    s.push_str("            if neg {\n");
    s.push_str("                zs.push('-');\n");
    s.push_str("            }\n");
    s.push_str("            zs.push('0');\n");
    s.push_str("            if p > 0 {\n");
    s.push_str("                zs.push('.');\n");
    s.push_str("                let mut zi: i32 = 0;\n");
    s.push_str("                while zi < p {\n");
    s.push_str("                    zs.push('0');\n");
    s.push_str("                    zi = zi + 1;\n");
    s.push_str("                }\n");
    s.push_str("            }\n");
    s.push_str("            if upper == 1 {\n");
    s.push_str("                zs.push('E');\n");
    s.push_str("            } else {\n");
    s.push_str("                zs.push('e');\n");
    s.push_str("            }\n");
    s.push_str("            zs.push('0');\n");
    s.push_str("            return zs;\n");
    s.push_str("        }\n");
    s.push_str("        e = -1074;\n");
    s.push_str("    } else {\n");
    s.push_str("        mant = mant + 4503599627370496;\n");
    s.push_str("        e = exp - 1075;\n");
    s.push_str("    }\n");
    s.push_str("    let mut limbs: Vec<i64> = Vec::new();\n");
    s.push_str("    limbs.push(mant % 1000000000);\n");
    s.push_str("    limbs.push(mant / 1000000000);\n");
    s.push_str("    let mut scale: i32 = 0;\n");
    s.push_str("    if e >= 0 {\n");
    s.push_str("        let mut gi: i32 = 0;\n");
    s.push_str("        while gi < e {\n");
    s.push_str("            let mut carry: i64 = 0;\n");
    s.push_str("            let mut li: i32 = 0;\n");
    s.push_str("            while li < limbs.len() as i32 {\n");
    s.push_str("                let v: i64 = limbs[li as usize] * 2 + carry;\n");
    s.push_str("                limbs[li as usize] = v % 1000000000;\n");
    s.push_str("                carry = v / 1000000000;\n");
    s.push_str("                li = li + 1;\n");
    s.push_str("            }\n");
    s.push_str("            if carry > 0 {\n");
    s.push_str("                limbs.push(carry);\n");
    s.push_str("            }\n");
    s.push_str("            gi = gi + 1;\n");
    s.push_str("        }\n");
    s.push_str("    } else {\n");
    s.push_str("        scale = 0 - e;\n");
    s.push_str("        let mut fi: i32 = 0;\n");
    s.push_str("        while fi < scale {\n");
    s.push_str("            let mut carry: i64 = 0;\n");
    s.push_str("            let mut li: i32 = 0;\n");
    s.push_str("            while li < limbs.len() as i32 {\n");
    s.push_str("                let v: i64 = limbs[li as usize] * 5 + carry;\n");
    s.push_str("                limbs[li as usize] = v % 1000000000;\n");
    s.push_str("                carry = v / 1000000000;\n");
    s.push_str("                li = li + 1;\n");
    s.push_str("            }\n");
    s.push_str("            if carry > 0 {\n");
    s.push_str("                limbs.push(carry);\n");
    s.push_str("            }\n");
    s.push_str("            fi = fi + 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    let mut top: i32 = limbs.len() as i32 - 1;\n");
    s.push_str("    while top > 0 && limbs[top as usize] == 0 {\n");
    s.push_str("        top = top - 1;\n");
    s.push_str("    }\n");
    s.push_str("    let mut ds: String = String::new();\n");
    s.push_str("    let mut ti: i32 = top;\n");
    s.push_str("    while ti >= 0 {\n");
    s.push_str("        let v: i64 = limbs[ti as usize];\n");
    s.push_str("        if ti == top {\n");
    s.push_str("            ds.push_str(&format!(\"{}\", v));\n");
    s.push_str("        } else {\n");
    s.push_str("            ds.push_str(&__wrs_pad9(v));\n");
    s.push_str("        }\n");
    s.push_str("        ti = ti - 1;\n");
    s.push_str("    }\n");
    s.push_str("    let mut edec: i32 = ds.len() as i32 - scale - 1;\n");
    s.push_str("    let kdig: i32 = p + 1;\n");
    s.push_str("    let db = ds.as_bytes();\n");
    s.push_str("    let mut digs: Vec<i32> = Vec::new();\n");
    s.push_str("    let mut di: i32 = 0;\n");
    s.push_str("    while di < kdig {\n");
    s.push_str("        if di < ds.len() as i32 {\n");
    s.push_str("            digs.push((db[di as usize] - 48) as i32);\n");
    s.push_str("        } else {\n");
    s.push_str("            digs.push(0);\n");
    s.push_str("        }\n");
    s.push_str("        di = di + 1;\n");
    s.push_str("    }\n");
    s.push_str("    let mut up: bool = false;\n");
    s.push_str("    if ds.len() as i32 > kdig {\n");
    s.push_str("        let nd: i32 = (db[kdig as usize] - 48) as i32;\n");
    s.push_str("        if nd > 5 {\n");
    s.push_str("            up = true;\n");
    s.push_str("        } else if nd == 5 {\n");
    s.push_str("            let mut nz: bool = false;\n");
    s.push_str("            let mut jj: i32 = kdig + 1;\n");
    s.push_str("            while jj < ds.len() as i32 {\n");
    s.push_str("                if db[jj as usize] != 48 {\n");
    s.push_str("                    nz = true;\n");
    s.push_str("                }\n");
    s.push_str("                jj = jj + 1;\n");
    s.push_str("            }\n");
    s.push_str("            if nz {\n");
    s.push_str("                up = true;\n");
    s.push_str("            } else if digs[(kdig - 1) as usize] % 2 != 0 {\n");
    s.push_str("                up = true;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    if up {\n");
    s.push_str("        let mut pos: i32 = kdig - 1;\n");
    s.push_str("        let mut done: bool = false;\n");
    s.push_str("        while pos >= 0 && !done {\n");
    s.push_str("            if digs[pos as usize] == 9 {\n");
    s.push_str("                digs[pos as usize] = 0;\n");
    s.push_str("                pos = pos - 1;\n");
    s.push_str("            } else {\n");
    s.push_str("                digs[pos as usize] = digs[pos as usize] + 1;\n");
    s.push_str("                done = true;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("        if !done {\n");
    s.push_str("            digs[0] = 1;\n");
    s.push_str("            edec = edec + 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    let mut out: String = String::new();\n");
    s.push_str("    if neg {\n");
    s.push_str("        out.push('-');\n");
    s.push_str("    }\n");
    s.push_str("    out.push((48 + digs[0]) as char);\n");
    s.push_str("    if p > 0 {\n");
    s.push_str("        out.push('.');\n");
    s.push_str("        let mut oi: i32 = 1;\n");
    s.push_str("        while oi < kdig {\n");
    s.push_str("            out.push((48 + digs[oi as usize]) as char);\n");
    s.push_str("            oi = oi + 1;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    if upper == 1 {\n");
    s.push_str("        out.push('E');\n");
    s.push_str("    } else {\n");
    s.push_str("        out.push('e');\n");
    s.push_str("    }\n");
    s.push_str("    out.push_str(&format!(\"{}\", edec));\n");
    s.push_str("    out\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_exp_prec_f64(x: f64, p: i32) -> String {\n");
    s.push_str("    __wrs_exp_prec(x, p, 0)\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_exp_precE_f64(x: f64, p: i32) -> String {\n");
    s.push_str("    __wrs_exp_prec(x, p, 1)\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_exp_prec_f32(x: f32, p: i32) -> String {\n");
    s.push_str("    __wrs_exp_prec(x as f64, p, 0)\n");
    s.push_str("}\n");
    s.push_str("fn __wrs_exp_precE_f32(x: f32, p: i32) -> String {\n");
    s.push_str("    __wrs_exp_prec(x as f64, p, 1)\n");
    s.push_str("}\n");
    s
}

fn utf8_helper() -> String {
    let mut s: String = String::new();
    s.push_str("fn __utf8_valid(p: i32, l: i32) -> i32 {\n");
    s.push_str("    let s: String = str_from_raw(p, l);\n");
    s.push_str("    let b = s.as_bytes();\n");
    s.push_str("    let mut i: i32 = 0;\n");
    s.push_str("    let mut need: i32 = 0;\n");
    s.push_str("    let mut lo: i32 = 128;\n");
    s.push_str("    let mut hi: i32 = 191;\n");
    s.push_str("    let mut ok: i32 = 1;\n");
    s.push_str("    while i < l && ok == 1 {\n");
    s.push_str("        let c: i32 = b[i] as i32;\n");
    s.push_str("        if need > 0 {\n");
    s.push_str("            if c < lo || c > hi {\n");
    s.push_str("                ok = 0;\n");
    s.push_str("            } else {\n");
    s.push_str("                need -= 1;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("                i += 1;\n");
    s.push_str("            }\n");
    s.push_str("        } else if c < 128 {\n");
    s.push_str("            i += 1;\n");
    s.push_str("        } else if c >= 194 && c <= 223 {\n");
    s.push_str("            need = 1;\n");
    s.push_str("            lo = 128;\n");
    s.push_str("            hi = 191;\n");
    s.push_str("            i += 1;\n");
    s.push_str("        } else if c == 224 {\n");
    s.push_str("            need = 2;\n");
    s.push_str("            lo = 160;\n");
    s.push_str("            hi = 191;\n");
    s.push_str("            i += 1;\n");
    s.push_str("        } else if c >= 225 && c <= 236 {\n");
    s.push_str("            need = 2;\n");
    s.push_str("            lo = 128;\n");
    s.push_str("            hi = 191;\n");
    s.push_str("            i += 1;\n");
    s.push_str("        } else if c == 237 {\n");
    s.push_str("            need = 2;\n");
    s.push_str("            lo = 128;\n");
    s.push_str("            hi = 159;\n");
    s.push_str("            i += 1;\n");
    s.push_str("        } else if c >= 238 && c <= 239 {\n");
    s.push_str("            need = 2;\n");
    s.push_str("            lo = 128;\n");
    s.push_str("            hi = 191;\n");
    s.push_str("            i += 1;\n");
    s.push_str("        } else if c == 240 {\n");
    s.push_str("            need = 3;\n");
    s.push_str("            lo = 144;\n");
    s.push_str("            hi = 191;\n");
    s.push_str("            i += 1;\n");
    s.push_str("        } else if c >= 241 && c <= 243 {\n");
    s.push_str("            need = 3;\n");
    s.push_str("            lo = 128;\n");
    s.push_str("            hi = 191;\n");
    s.push_str("            i += 1;\n");
    s.push_str("        } else if c == 244 {\n");
    s.push_str("            need = 3;\n");
    s.push_str("            lo = 128;\n");
    s.push_str("            hi = 143;\n");
    s.push_str("            i += 1;\n");
    s.push_str("        } else {\n");
    s.push_str("            ok = 0;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    if need > 0 {\n");
    s.push_str("        ok = 0;\n");
    s.push_str("    }\n");
    s.push_str("    ok\n");
    s.push_str("}\n");
    s.push_str("\n");
    s
}

fn utf8_lossy_helper() -> String {
    let mut s: String = String::new();
    s.push_str("fn __utf8_lossy(p: i32, l: i32) -> String {\n");
    s.push_str("    let s: String = str_from_raw(p, l);\n");
    s.push_str("    let b = s.as_bytes();\n");
    s.push_str("    let mut out: Vec<u8> = Vec::new();\n");
    s.push_str("    let mut i: i32 = 0;\n");
    s.push_str("    while i < l {\n");
    s.push_str("        let c: i32 = b[i] as i32;\n");
    s.push_str("        if c < 128 {\n");
    s.push_str("            out.push(c);\n");
    s.push_str("            i += 1;\n");
    s.push_str("        } else {\n");
    s.push_str("            let mut need: i32 = 0;\n");
    s.push_str("            let mut lo: i32 = 128;\n");
    s.push_str("            let mut hi: i32 = 191;\n");
    s.push_str("            let mut seq_ok: i32 = 1;\n");
    s.push_str("            if c >= 194 && c <= 223 {\n");
    s.push_str("                need = 1;\n");
    s.push_str("            } else if c == 224 {\n");
    s.push_str("                need = 2;\n");
    s.push_str("                lo = 160;\n");
    s.push_str("            } else if c >= 225 && c <= 236 {\n");
    s.push_str("                need = 2;\n");
    s.push_str("            } else if c == 237 {\n");
    s.push_str("                need = 2;\n");
    s.push_str("                hi = 159;\n");
    s.push_str("            } else if c >= 238 && c <= 239 {\n");
    s.push_str("                need = 2;\n");
    s.push_str("            } else if c == 240 {\n");
    s.push_str("                need = 3;\n");
    s.push_str("                lo = 144;\n");
    s.push_str("            } else if c >= 241 && c <= 243 {\n");
    s.push_str("                need = 3;\n");
    s.push_str("            } else if c == 244 {\n");
    s.push_str("                need = 3;\n");
    s.push_str("                hi = 143;\n");
    s.push_str("            } else {\n");
    s.push_str("                seq_ok = 0;\n");
    s.push_str("            }\n");
    s.push_str("            let mut k: i32 = 1;\n");
    s.push_str("            if seq_ok == 1 {\n");
    s.push_str("                while k <= need && i + k < l {\n");
    s.push_str("                    let d: i32 = b[i + k] as i32;\n");
    s.push_str("                    let mut cmin: i32 = 128;\n");
    s.push_str("                    let mut cmax: i32 = 191;\n");
    s.push_str("                    if k == 1 {\n");
    s.push_str("                        cmin = lo;\n");
    s.push_str("                        cmax = hi;\n");
    s.push_str("                    }\n");
    s.push_str("                    if d < cmin || d > cmax {\n");
    s.push_str("                        seq_ok = 0;\n");
    s.push_str("                    }\n");
    s.push_str("                    if seq_ok == 0 {\n");
    s.push_str("                        break;\n");
    s.push_str("                    } else {\n");
    s.push_str("                        k += 1;\n");
    s.push_str("                    }\n");
    s.push_str("                }\n");
    s.push_str("            }\n");
    s.push_str("            if seq_ok == 1 && k > need {\n");
    s.push_str("                let mut j: i32 = 0;\n");
    s.push_str("                while j <= need {\n");
    s.push_str("                    out.push(b[i + j])\n");
    s.push_str("                    ;\n");
    s.push_str("                    j += 1;\n");
    s.push_str("                }\n");
    s.push_str("                i += need + 1;\n");
    s.push_str("            } else if seq_ok == 1 {\n");
    s.push_str("                out.push(239);\n");
    s.push_str("                out.push(191);\n");
    s.push_str("                out.push(189);\n");
    s.push_str("                i = l;\n");
    s.push_str("            } else {\n");
    s.push_str("                out.push(239);\n");
    s.push_str("                out.push(191);\n");
    s.push_str("                out.push(189);\n");
    s.push_str("                i += k;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    String::from_utf8(out).unwrap()\n");
    s.push_str("}\n");
    s.push_str("\n");
    s
}

fn utf8_valid_up_to_helper() -> String {
    let mut s: String = String::new();
    s.push_str("fn __utf8_valid_up_to(p: i32, l: i32) -> i32 {\n");
    s.push_str("    let s: String = str_from_raw(p, l);\n");
    s.push_str("    let b = s.as_bytes();\n");
    s.push_str("    let mut i: i32 = 0;\n");
    s.push_str("    let mut need: i32 = 0;\n");
    s.push_str("    let mut lo: i32 = 128;\n");
    s.push_str("    let mut hi: i32 = 191;\n");
    s.push_str("    let mut lead: i32 = 0;\n");
    s.push_str("    let mut res: i32 = -1;\n");
    s.push_str("    while i < l && res < 0 {\n");
    s.push_str("        let c: i32 = b[i] as i32;\n");
    s.push_str("        if need > 0 {\n");
    s.push_str("            if c < lo || c > hi {\n");
    s.push_str("                res = lead;\n");
    s.push_str("            } else {\n");
    s.push_str("                need -= 1;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("                i += 1;\n");
    s.push_str("            }\n");
    s.push_str("        } else if c < 128 {\n");
    s.push_str("            i += 1;\n");
    s.push_str("        } else {\n");
    s.push_str("            lead = i;\n");
    s.push_str("            let mut ok: i32 = 1;\n");
    s.push_str("            if c >= 194 && c <= 223 {\n");
    s.push_str("                need = 1;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("            } else if c == 224 {\n");
    s.push_str("                need = 2;\n");
    s.push_str("                lo = 160;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("            } else if c >= 225 && c <= 236 {\n");
    s.push_str("                need = 2;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("            } else if c == 237 {\n");
    s.push_str("                need = 2;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 159;\n");
    s.push_str("            } else if c >= 238 && c <= 239 {\n");
    s.push_str("                need = 2;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("            } else if c == 240 {\n");
    s.push_str("                need = 3;\n");
    s.push_str("                lo = 144;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("            } else if c >= 241 && c <= 243 {\n");
    s.push_str("                need = 3;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("            } else if c == 244 {\n");
    s.push_str("                need = 3;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 143;\n");
    s.push_str("            } else {\n");
    s.push_str("                ok = 0;\n");
    s.push_str("            }\n");
    s.push_str("            if ok == 0 {\n");
    s.push_str("                res = lead;\n");
    s.push_str("            } else {\n");
    s.push_str("                i += 1;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    if res < 0 {\n");
    s.push_str("        if need > 0 {\n");
    s.push_str("            res = lead;\n");
    s.push_str("        } else {\n");
    s.push_str("            res = l;\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    res\n");
    s.push_str("}\n");
    s.push_str("\n");
    s
}

fn utf8_error_len_helper() -> String {
    let mut s: String = String::new();
    s.push_str("fn __utf8_error_len(p: i32, l: i32) -> i32 {\n");
    s.push_str("    let s: String = str_from_raw(p, l);\n");
    s.push_str("    let b = s.as_bytes();\n");
    s.push_str("    let mut i: i32 = 0;\n");
    s.push_str("    let mut need: i32 = 0;\n");
    s.push_str("    let mut lo: i32 = 128;\n");
    s.push_str("    let mut hi: i32 = 191;\n");
    s.push_str("    let mut cnt: i32 = 0;\n");
    s.push_str("    let mut res: i32 = 0;\n");
    s.push_str("    let mut done: i32 = 0;\n");
    s.push_str("    while i < l && done == 0 {\n");
    s.push_str("        let c: i32 = b[i] as i32;\n");
    s.push_str("        if need > 0 {\n");
    s.push_str("            if c < lo || c > hi {\n");
    s.push_str("                res = cnt;\n");
    s.push_str("                done = 1;\n");
    s.push_str("            } else {\n");
    s.push_str("                need -= 1;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("                i += 1;\n");
    s.push_str("                cnt += 1;\n");
    s.push_str("            }\n");
    s.push_str("        } else if c < 128 {\n");
    s.push_str("            i += 1;\n");
    s.push_str("        } else {\n");
    s.push_str("            cnt = 1;\n");
    s.push_str("            let mut ok: i32 = 1;\n");
    s.push_str("            if c >= 194 && c <= 223 {\n");
    s.push_str("                need = 1;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("            } else if c == 224 {\n");
    s.push_str("                need = 2;\n");
    s.push_str("                lo = 160;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("            } else if c >= 225 && c <= 236 {\n");
    s.push_str("                need = 2;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("            } else if c == 237 {\n");
    s.push_str("                need = 2;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 159;\n");
    s.push_str("            } else if c >= 238 && c <= 239 {\n");
    s.push_str("                need = 2;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("            } else if c == 240 {\n");
    s.push_str("                need = 3;\n");
    s.push_str("                lo = 144;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("            } else if c >= 241 && c <= 243 {\n");
    s.push_str("                need = 3;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 191;\n");
    s.push_str("            } else if c == 244 {\n");
    s.push_str("                need = 3;\n");
    s.push_str("                lo = 128;\n");
    s.push_str("                hi = 143;\n");
    s.push_str("            } else {\n");
    s.push_str("                ok = 0;\n");
    s.push_str("            }\n");
    s.push_str("            if ok == 0 {\n");
    s.push_str("                res = 1;\n");
    s.push_str("                done = 1;\n");
    s.push_str("            } else {\n");
    s.push_str("                i += 1;\n");
    s.push_str("            }\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("    res\n");
    s.push_str("}\n");
    s.push_str("\n");
    s
}

fn container_ty_name(t: crate::ast::Ty) -> String {
    if t == crate::ast::Ty::I32 {
        return String::from("i32");
    }
    if t == crate::ast::Ty::I64 {
        return String::from("i64");
    }
    if t == crate::ast::Ty::F32 {
        return String::from("f32");
    }
    if t == crate::ast::Ty::F64 {
        return String::from("f64");
    }
    if t == crate::ast::Ty::Bool {
        return String::from("bool");
    }
    if t == crate::ast::Ty::Str {
        return String::from("String");
    }
    if t == crate::ast::Ty::U8 {
        return String::from("u8");
    }
    String::from("()")
}

fn canon_container_tag(name: String) -> String {
    let mut n: String = name;
    let b = n.as_bytes();
    let mut last: usize = 0;
    let mut i: usize = 0;
    while i + 1 < b.len() {
        if b[i] == 58 && b[i + 1] == 58 {
            last = i + 2;
        }
        i += 1;
    }
    if last > 0 && last < n.len() {
        n = n[last..].to_string();
    }
    if n == "usize" || n == "isize" || n == "u32" || n == "i8" || n == "i16" || n == "u16" {
        return String::from("i32");
    }
    if n == "u64" {
        return String::from("i64");
    }
    if n == "str" {
        return String::from("String");
    }
    n
}

fn add_container(out: &mut Vec<String>, key: String) {
    let mut i: usize = 0;
    while i < out.len() {
        if out[i] == key {
            return;
        }
        i += 1;
    }
    out.push(key);
}

fn scan_container_types(src: &str) -> Vec<String> {
    let bs = src.as_bytes();
    let n: usize = bs.len();
    let mut out: Vec<String> = Vec::new();
    let mut i: usize = 0;
    while i < n {
        if i + 4 <= n && bs[i] == 86 && bs[i + 1] == 101 && bs[i + 2] == 99 && bs[i + 3] == 60 {
            let mut j: usize = i + 4;
            while j < n && bs[j] == 32 {
                j += 1;
            }
            let mut name: String = String::new();
            while j < n {
                let c: u8 = bs[j];
                if (c >= 65 && c <= 90) || (c >= 97 && c <= 122) || (c >= 48 && c <= 57) || c == 95 || c == 58 {
                    name.push(c as char);
                    j += 1;
                } else {
                    break;
                }
            }
            if (name == "Vec" || name == "Option") && j < n && bs[j] == 60 {
                let mut k2: usize = j + 1;
                while k2 < n && bs[k2] == 32 {
                    k2 += 1;
                }
                let mut inner: String = String::new();
                while k2 < n {
                    let c: u8 = bs[k2];
                    if (c >= 65 && c <= 90) || (c >= 97 && c <= 122) || (c >= 48 && c <= 57) || c == 95 || c == 58 {
                        inner.push(c as char);
                        k2 += 1;
                    } else {
                        break;
                    }
                }
                while k2 < n && bs[k2] == 32 {
                    k2 += 1;
                }
                if !inner.is_empty() && k2 + 1 < n && bs[k2] == 62 {
                    k2 += 1;
                    while k2 < n && bs[k2] == 32 {
                        k2 += 1;
                    }
                    if k2 < n && bs[k2] == 62 {
                        let itag: String = canon_container_tag(inner);
                        if container_scalar(&itag) {
                            if name == "Vec" {
                                add_container(&mut out, format!("vec_@vvec({})", itag));
                                add_container(&mut out, format!("vec_{}", itag));
                            } else {
                                add_container(&mut out, format!("vec___opt_{}", itag));
                                add_container(&mut out, format!("opt_{}", itag));
                            }
                            i = k2 + 1;
                            continue;
                        }
                    }
                }
            }
            while j < n && bs[j] == 32 {
                j += 1;
            }
            if j < n && bs[j] == 62 && !name.is_empty() {
                let tag: String = canon_container_tag(name);
                add_container(&mut out, format!("vec_{}", tag));
                i = j + 1;
                continue;
            }
        }
        if i + 7 <= n && bs[i] == 79 && bs[i + 1] == 112 && bs[i + 2] == 116 && bs[i + 3] == 105 && bs[i + 4] == 111 && bs[i + 5] == 110 && bs[i + 6] == 60 {
            let mut j: usize = i + 7;
            while j < n && bs[j] == 32 {
                j += 1;
            }
            let mut name: String = String::new();
            while j < n {
                let c: u8 = bs[j];
                if (c >= 65 && c <= 90) || (c >= 97 && c <= 122) || (c >= 48 && c <= 57) || c == 95 || c == 58 {
                    name.push(c as char);
                    j += 1;
                } else {
                    break;
                }
            }
            if name == "Vec" && j < n && bs[j] == 60 {
                let mut k2: usize = j + 1;
                while k2 < n && bs[k2] == 32 {
                    k2 += 1;
                }
                let mut inner: String = String::new();
                while k2 < n {
                    let c: u8 = bs[k2];
                    if (c >= 65 && c <= 90) || (c >= 97 && c <= 122) || (c >= 48 && c <= 57) || c == 95 || c == 58 {
                        inner.push(c as char);
                        k2 += 1;
                    } else {
                        break;
                    }
                }
                while k2 < n && bs[k2] == 32 {
                    k2 += 1;
                }
                if !inner.is_empty() && k2 + 1 < n && bs[k2] == 62 {
                    k2 += 1;
                    while k2 < n && bs[k2] == 32 {
                        k2 += 1;
                    }
                    if k2 < n && bs[k2] == 62 {
                        let itag: String = canon_container_tag(inner);
                        if container_scalar(&itag) {
                            add_container(&mut out, format!("opt_@optvec({})", itag));
                            add_container(&mut out, format!("vec_{}", itag));
                            i = k2 + 1;
                            continue;
                        }
                    }
                }
            }
            while j < n && bs[j] == 32 {
                j += 1;
            }
            if j < n && bs[j] == 62 && !name.is_empty() {
                let tag: String = canon_container_tag(name);
                add_container(&mut out, format!("opt_{}", tag));
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn container_exists(containers: &Vec<String>, key: String) -> bool {
    let mut i: usize = 0;
    while i < containers.len() {
        if containers[i] == key {
            return true;
        }
        i += 1;
    }
    false
}

fn container_scalar(tag: &str) -> bool {
    if tag == "i32" || tag == "i64" || tag == "f32" || tag == "f64" || tag == "bool" || tag == "u8" || tag == "String" {
        return true;
    }
    false
}

fn dbg_spec_id(spec: &str) -> String {
    let bs = spec.as_bytes();
    let mut out: String = String::new();
    let mut i: usize = 0;
    while i < bs.len() {
        let b: u8 = bs[i];
        let hi: u8 = b >> 4;
        let lo: u8 = b & 15;
        let mut hc: u8 = 48 + hi;
        if hi >= 10 {
            hc = 87 + hi;
        }
        let mut lc: u8 = 48 + lo;
        if lo >= 10 {
            lc = 87 + lo;
        }
        out.push(hc as char);
        out.push(lc as char);
        i += 1;
    }
    out
}

fn dbg_spec_alt(spec: &str) -> bool {
    let bs = spec.as_bytes();
    if bs.len() == 0 {
        return false;
    }
    let end: usize = bs.len() - 1;
    let mut i: usize = 0;
    if i + 1 < end {
        let b2: u8 = bs[i + 1];
        if b2 == b'<' || b2 == b'>' || b2 == b'^' {
            i += 2;
        }
    }
    if i == 0 && i < end {
        let b0: u8 = bs[i];
        if b0 == b'<' || b0 == b'>' || b0 == b'^' {
            i += 1;
        }
    }
    if i < end && bs[i] == b'+' {
        i += 1;
    } else if i < end && bs[i] == b'-' {
        i += 1;
    }
    i < end && bs[i] == b'#'
}

fn dbg_ph(spec: &str) -> String {
    if spec.len() == 0 {
        return format!("{{:?}}");
    }
    format!("{{:{}}}", spec)
}

fn dbg_slug(name: &str) -> String {
    let bs = name.as_bytes();
    let mut out: String = String::new();
    let mut i: usize = 0;
    while i < bs.len() {
        let c: u8 = bs[i];
        if (c >= 65 && c <= 90) || (c >= 97 && c <= 122) || (c >= 48 && c <= 57) || c == 95 {
            out.push(c as char);
        } else if c == 40 || c == 44 {
            out.push('_');
        }
        i += 1;
    }
    out
}

fn dbg_fn(name: &str, spec: &str) -> String {
    let slug: String = dbg_slug(name);
    if spec.len() == 0 {
        return format!("__dbg_{}", slug);
    }
    format!("__dbg_{}__{}", slug, dbg_spec_id(spec))
}

fn dbgp_fn(name: &str, spec: &str) -> String {
    let slug: String = dbg_slug(name);
    if spec.len() == 0 {
        return format!("__dbgp_{}", slug);
    }
    format!("__dbgp_{}__{}", slug, dbg_spec_id(spec))
}

fn container_helpers(prog: &crate::ast::AstProgram, containers: &Vec<String>, specs: &Vec<String>) -> String {
    let mut out: String = String::new();
    let mut ci: usize = 0;
    while ci < containers.len() {
        let key: String = containers[ci].clone();
        let mut kind: String = String::new();
        let mut tag: String = String::new();
        if key.starts_with("vec_") {
            kind = String::from("vec");
            tag = key[4..].to_string();
        } else if key.starts_with("opt_") {
            kind = String::from("opt");
            tag = key[4..].to_string();
        }
        let mut supported: bool = false;
        let mut named: bool = false;
        let mut vecvec: bool = false;
        let mut inner_ty: String = String::new();
        let mut inner_base: String = String::new();
        let mut ty: String = tag.clone();
        if !tag.is_empty() {
            if container_scalar(&tag) {
                supported = true;
            } else if kind == "vec" && tag.starts_with("@vvec(") && tag.ends_with(")") {
                let inner: String = tag[6..tag.len() - 1].to_string();
                if container_scalar(&inner) {
                    supported = true;
                    vecvec = true;
                    inner_ty = inner.clone();
                    ty = format!("Vec<{}>", inner);
                }
            } else if kind == "opt" && tag.starts_with("@optvec(") && tag.ends_with(")") {
                let inner: String = tag[8..tag.len() - 1].to_string();
                if container_scalar(&inner) {
                    supported = true;
                    named = true;
                    ty = format!("Vec<{}>", inner);
                    inner_base = format!("vec_{}", inner);
                }
            } else if kind == "vec" && tag.starts_with("__opt_") {
                let inner: String = tag[6..].to_string();
                if container_scalar(&inner) {
                    supported = true;
                    named = true;
                    ty = format!("Option<{}>", inner);
                    inner_base = format!("opt_{}", inner);
                }
            } else if dbg_has(prog, tag.clone()) && dbg_named_ok(prog, tag.clone(), 0) {
                supported = true;
                named = true;
                inner_base = ty.clone();
            }
        }
        if supported {
            let base: String = format!("{}_{}", kind, tag);
            let mut k: usize = 0;
            while k <= specs.len() {
                let mut spec: String = String::new();
                if k > 0 {
                    spec = specs[k - 1].clone();
                }
                let alt: bool = dbg_spec_alt(spec.as_str());
                let ph: String = dbg_ph(spec.as_str());
                let cfname: String = dbg_fn(base.as_str(), spec.as_str());
                let pfname: String = dbgp_fn(base.as_str(), spec.as_str());
                if k == 0 || !alt {
                    if kind == "vec" && vecvec {
                        out = format!(
                            "{}fn {}(x: Vec<{}>) -> String {{\n    let mut out: String = String::from(\"[\");\n    let mut i: i32 = 0;\n    while i < x.len() as i32 {{\n        if i > 0 {{\n            out = format!(\"{{}}, \", out);\n        }}\n        out = format!(\"{{}}[\", out);\n        let mut j: i32 = 0;\n        while j < x[i].len() as i32 {{\n            let e: {} = x[i][j];\n            if j > 0 {{\n                out = format!(\"{{}}, \", out);\n            }}\n",
                            out, cfname, ty, inner_ty
                        );
                        let mut ln: String = format!("{}            out = format!(\"{{}}{}", out, ph);
                        ln = format!("{}\", out, e);\n", ln);
                        out = format!(
                            "{}            j = j + 1;\n        }}\n        out = format!(\"{{}}]\", out);\n        i = i + 1;\n    }}\n    out = format!(\"{{}}]\", out);\n    out\n}}\n\n",
                            ln
                        );
                    } else if kind == "vec" {
                        out = format!(
                            "{}fn {}(x: Vec<{}>) -> String {{\n    let mut out: String = String::from(\"[\");\n    let mut i: i32 = 0;\n    while i < x.len() as i32 {{\n        if i > 0 {{\n            out = format!(\"{{}}, \", out);\n        }}\n        let e: {} = x[i];\n",
                            out, cfname, ty, ty
                        );
                        if named {
                            out = format!(
                                "{}        let t: String = {}(e);\n        out = format!(\"{{}}{{}}\", out, t);\n",
                                out, dbg_fn(inner_base.as_str(), spec.as_str())
                            );
                        } else {
                            let mut ln: String = format!("{}        out = format!(\"{{}}{}", out, ph);
                            ln = format!("{}\", out, e);\n", ln);
                            out = ln;
                        }
                        out = format!(
                            "{}        i = i + 1;\n    }}\n    out = format!(\"{{}}]\", out);\n    out\n}}\n\n",
                            out
                        );
                    } else {
                        out = format!(
                            "{}fn {}(x: Option<{}>) -> String {{\n    let mut d: String = String::new();\n    match x {{\n",
                            out, cfname, ty
                        );
                        if named {
                            out = format!(
                                "{}        Some(v) => {{ let t: String = {}(v); d = format!(\"Some({{}})\", t); }},\n",
                                out, dbg_fn(inner_base.as_str(), spec.as_str())
                            );
                        } else {
                            out = format!(
                                "{}        Some(v) => {{ d = format!(\"Some({})\", v); }},\n",
                                out, ph
                            );
                        }
                        out = format!(
                            "{}        None => {{ d = String::from(\"None\"); }},\n    }}\n    d\n}}\n\n",
                            out
                        );
                    }
                }
                if k == 0 || alt {
                    if kind == "vec" && vecvec {
                        out = format!(
                            "{}fn {}(x: Vec<{}>, ind: i32) -> String {{\n    if x.len() == 0 {{\n        return String::from(\"[]\");\n    }}\n    let mut out: String = String::from(\"[\\n\");\n    let mut i: i32 = 0;\n    while i < x.len() as i32 {{\n        if x[i].len() == 0 {{\n            out = format!(\"{{}}{{}}[],\\n\", out, __dbg_pad(ind + 4));\n        }} else {{\n            out = format!(\"{{}}{{}}[\\n\", out, __dbg_pad(ind + 4));\n            let mut j: i32 = 0;\n            while j < x[i].len() as i32 {{\n                let e: {} = x[i][j];\n",
                            out, pfname, ty, inner_ty
                        );
                        let mut ln: String = format!("{}                out = format!(\"{{}}{{}}{}", out, ph);
                        ln = format!("{},\\n\", out, __dbg_pad(ind + 8), e);\n", ln);
                        out = format!(
                            "{}                j = j + 1;\n            }}\n            out = format!(\"{{}}{{}}],\\n\", out, __dbg_pad(ind + 4));\n        }}\n        i = i + 1;\n    }}\n    out = format!(\"{{}}{{}}\", out, __dbg_pad(ind));\n    out.push(']');\n    out\n}}\n\n",
                            ln
                        );
                    } else if kind == "vec" {
                        out = format!(
                            "{}fn {}(x: Vec<{}>, ind: i32) -> String {{\n    if x.len() == 0 {{\n        return String::from(\"[]\");\n    }}\n    let mut out: String = String::from(\"[\\n\");\n    let mut i: i32 = 0;\n    while i < x.len() as i32 {{\n        let e: {} = x[i];\n",
                            out, pfname, ty, ty
                        );
                        if named {
                            out = format!(
                                "{}        let t: String = {}(e, ind + 4);\n        out = format!(\"{{}}{{}}{{}},\\n\", out, __dbg_pad(ind + 4), t);\n",
                                out, dbgp_fn(inner_base.as_str(), spec.as_str())
                            );
                        } else {
                            let mut ln: String = format!("{}        out = format!(\"{{}}{{}}{}", out, ph);
                            ln = format!("{},\\n\", out, __dbg_pad(ind + 4), e);\n", ln);
                            out = ln;
                        }
                        out = format!(
                            "{}        i = i + 1;\n    }}\n    out = format!(\"{{}}{{}}\", out, __dbg_pad(ind));\n    out.push(']');\n    out\n}}\n\n",
                            out
                        );
                    } else {
                        out = format!(
                            "{}fn {}(x: Option<{}>, ind: i32) -> String {{\n    let mut d: String = String::new();\n    match x {{\n",
                            out, pfname, ty
                        );
                        if named {
                            out = format!(
                                "{}        Some(v) => {{ let t: String = {}(v, ind + 4); d = format!(\"Some(\\n{{}}{{}},\\n{{}})\", __dbg_pad(ind + 4), t, __dbg_pad(ind)); }},\n",
                                out, dbgp_fn(inner_base.as_str(), spec.as_str())
                            );
                        } else {
                            let mut s2: String = format!("{}        Some(v) => {{ d = format!(\"Some(\\n{{}}", out);
                            s2 = format!("{}{},\\n{{}})\", __dbg_pad(ind + 4), v, __dbg_pad(ind)); }},\n", s2, ph);
                            out = s2;
                        }
                        out = format!(
                            "{}        None => {{ d = String::from(\"None\"); }},\n    }}\n    d\n}}\n\n",
                            out
                        );
                    }
                }
                k += 1;
            }
        }
        ci += 1;
    }
    out
}

fn dbg_has(prog: &crate::ast::AstProgram, name: String) -> bool {
    let mut i: usize = 0;
    while i < prog.debug_types.len() {
        let d: String = prog.debug_types[i].clone();
        if d == name {
            return true;
        }
        i += 1;
    }
    false
}

fn dbg_struct_pos(prog: &crate::ast::AstProgram, name: String) -> i32 {
    let mut i: usize = 0;
    while i < prog.structs.len() {
        let sd: crate::ast::StructDecl = prog.structs[i].clone();
        if sd.name == name {
            return i as i32;
        }
        i += 1;
    }
    -1
}

fn dbg_enum_pos(prog: &crate::ast::AstProgram, name: String) -> i32 {
    let mut i: usize = 0;
    while i < prog.enums.len() {
        let ed: crate::ast::EnumDecl = prog.enums[i].clone();
        if ed.name == name {
            return i as i32;
        }
        i += 1;
    }
    -1
}

fn dbg_scalar_ok(ft: crate::ast::Ty) -> bool {
    if ft == crate::ast::Ty::I32
        || ft == crate::ast::Ty::I64
        || ft == crate::ast::Ty::F32
        || ft == crate::ast::Ty::F64
        || ft == crate::ast::Ty::Bool
        || ft == crate::ast::Ty::U8
    {
        return true;
    }
    false
}

fn dbg_field_ok(
    prog: &crate::ast::AstProgram,
    ft: crate::ast::Ty,
    cn: String,
    depth: i32,
) -> bool {
    if !cn.is_empty() {
        if cn == "String" {
            return true;
        }
        return dbg_named_ok(prog, cn, depth + 1);
    }
    if dbg_scalar_ok(ft) {
        return true;
    }
    ft == crate::ast::Ty::Str
}

fn dbg_named_ok(prog: &crate::ast::AstProgram, name: String, depth: i32) -> bool {
    if depth > 16 {
        return false;
    }
    if !dbg_has(prog, name.clone()) {
        return false;
    }
    let si: i32 = dbg_struct_pos(prog, name.clone());
    if si >= 0 {
        return dbg_struct_ok(prog, si as usize, depth + 1);
    }
    let ei: i32 = dbg_enum_pos(prog, name);
    if ei >= 0 {
        return dbg_enum_ok(prog, ei as usize, depth + 1);
    }
    false
}

fn dbg_struct_ok(prog: &crate::ast::AstProgram, si: usize, depth: i32) -> bool {
    let sd: crate::ast::StructDecl = prog.structs[si].clone();
    if !sd.tparams.is_empty() {
        return false;
    }
    let mut fi: usize = 0;
    while fi < sd.field_names.len() {
        let fv: crate::ast::Ty = sd.field_vec[fi];
        let fvn: String = sd.field_vec_name[fi].clone();
        if fv != crate::ast::Ty::Unit {
            let mut tag: String = container_ty_name(fv);
            if fv == crate::ast::Ty::Str {
                tag = String::from("String");
            }
            if !container_scalar(&tag) && !(dbg_has(prog, tag.clone()) && dbg_named_ok(prog, tag, depth + 1)) {
                return false;
            }
        } else {
            if !fvn.is_empty() {
                let mut oknest: bool = false;
                if fvn.starts_with("@vvec(") && fvn.ends_with(")") {
                    let inner: String = fvn[6..fvn.len() - 1].to_string();
                    if container_scalar(&inner) {
                        oknest = true;
                    }
                } else if fvn.starts_with("__opt_") {
                    let inner: String = fvn[6..].to_string();
                    if container_scalar(&inner) {
                        oknest = true;
                    }
                }
                if !oknest && !(dbg_has(prog, fvn.clone()) && dbg_named_ok(prog, fvn.clone(), depth + 1)) {
                    return false;
                }
            }
        }
        let fo: crate::ast::Ty = sd.field_opt_elem[fi];
        let on: String = sd.field_opt_name[fi].clone();
        if fv == crate::ast::Ty::Unit && fvn.is_empty() {
            if fo != crate::ast::Ty::Unit {
                if fo == crate::ast::Ty::Str {
                    // ok
                } else {
                    let fot: String = container_ty_name(fo);
                    if !container_scalar(&fot) {
                        return false;
                    }
                }
            } else if !on.is_empty() {
                let mut okon: bool = on == "String";
                if on.starts_with("@optvec(") && on.ends_with(")") {
                    let inner: String = on[8..on.len() - 1].to_string();
                    if container_scalar(&inner) {
                        okon = true;
                    }
                }
                if !okon {
                    return false;
                }
            }
        }
        if fv == crate::ast::Ty::Unit && fvn.is_empty() && fo == crate::ast::Ty::Unit && on.is_empty() {
            let mut cn: String = String::new();
            let co: Option<String> = sd.field_custom[fi].clone();
            if let Some(x) = co {
                cn = x;
            }
            let ft: crate::ast::Ty = sd.field_tys[fi];
            if !dbg_field_ok(prog, ft, cn, depth) {
                return false;
            }
        }
        fi += 1;
    }
    true
}

fn dbg_enum_field_class(
    prog: &crate::ast::AstProgram,
    w: u32,
    vs: crate::ast::Ty,
    vn: &str,
    c0: &Option<String>,
    c1: &Option<String>,
    pty: crate::ast::Ty,
    depth: i32,
) -> String {
    if w == 1 {
        let mut cn: String = String::new();
        if let Some(x) = c0.clone() {
            cn = x;
        }
        if !cn.is_empty() && cn != "String" {
            if dbg_named_ok(prog, cn.clone(), depth + 1) {
                return format!("N:{}", cn);
            }
            return String::from("X");
        }
        if cn == "String" || dbg_scalar_ok(pty) || pty == crate::ast::Ty::Str {
            return String::from("F");
        }
        return String::from("X");
    }
    if w == 2 {
        if vn.starts_with("@onv2(") && vn.ends_with(")") {
            let inner: String = vn[6..vn.len() - 1].to_string();
            if inner == "i32" || inner == "i64" || inner == "f32" || inner == "f64"
                || inner == "bool" || inner == "u8" || inner == "String"
            {
                return format!("C:opt_{}", inner);
            }
            return String::from("X");
        }
        let mut cnn: String = String::new();
        if let Some(x) = c1.clone() {
            cnn = x;
        }
        if !cnn.is_empty() {
            if cnn == "String" {
                return String::from("C:opt_String");
            }
            if dbg_named_ok(prog, cnn.clone(), depth + 1) {
                return format!("C:opt_{}", cnn);
            }
        }
        return String::from("X");
    }
    if w == 3 {
        if vs != crate::ast::Ty::Unit {
            if vs == crate::ast::Ty::Str {
                return String::from("C:vec_String");
            }
            if dbg_scalar_ok(vs) {
                let t: String = container_ty_name(vs);
                return format!("C:vec_{}", t);
            }
            return String::from("X");
        }
        if vn.starts_with("@vvec(") && vn.ends_with(")") {
            let inner: String = vn[6..vn.len() - 1].to_string();
            if container_scalar(&inner) {
                return format!("C:vec_{}", vn);
            }
            return String::from("X");
        }
        if vn.starts_with("__opt_") {
            let inner: String = vn[6..].to_string();
            if container_scalar(&inner) {
                return format!("C:vec_{}", vn);
            }
            return String::from("X");
        }
        if vn.len() > 0 && !vn.starts_with('@') {
            if dbg_named_ok(prog, vn.to_string(), depth + 1) {
                return format!("C:vec_{}", vn);
            }
        }
        return String::from("X");
    }
    if w == 4 {
        if vn.starts_with("@onv(") && vn.ends_with(")") {
            let inner: String = vn[5..vn.len() - 1].to_string();
            if container_scalar(&inner) {
                return format!("C:opt_@optvec({})", inner);
            }
        }
        return String::from("X");
    }
    String::from("X")
}

fn dbg_enum_class_at(
    prog: &crate::ast::AstProgram,
    ptys: &Vec<crate::ast::Ty>,
    cus: &Vec<Option<String>>,
    widths: &Vec<u32>,
    vsc: &Vec<crate::ast::Ty>,
    vnm: &Vec<String>,
    gi: usize,
    ps: usize,
    depth: i32,
) -> String {
    let w: u32 = widths[gi];
    let vs: crate::ast::Ty = vsc[gi];
    let vn: String = vnm[gi].clone();
    let c0: Option<String> = cus[ps].clone();
    let pty: crate::ast::Ty = ptys[ps];
    if w == 2 && ps + 1 < cus.len() {
        let c1v: Option<String> = cus[ps + 1].clone();
        return dbg_enum_field_class(prog, w, vs, vn.as_str(), &c0, &c1v, pty, depth);
    }
    let c1n: Option<String> = None;
    dbg_enum_field_class(prog, w, vs, vn.as_str(), &c0, &c1n, pty, depth)
}

fn dbg_enum_ok(prog: &crate::ast::AstProgram, ei: usize, depth: i32) -> bool {
    let ed: crate::ast::EnumDecl = prog.enums[ei].clone();
    if !ed.tparams.is_empty() {
        return false;
    }
    let offs: Vec<u32> = ed.variant_ptys_off.clone();
    let ptys: Vec<crate::ast::Ty> = ed.variant_ptys_flat.clone();
    let cus: Vec<Option<String>> = ed.variant_custom_flat.clone();
    let vsc: Vec<crate::ast::Ty> = ed.variant_vec_scalar_flat.clone();
    let vnm: Vec<String> = ed.variant_vec_named_flat.clone();
    let voff: Vec<u32> = ed.variant_flat_off.clone();
    let widths: Vec<u32> = ed.variant_widths_flat.clone();
    let noff: Vec<u32> = ed.variant_named_off.clone();
    let nflat: Vec<String> = ed.variant_named_flat.clone();
    let nvar: usize = ed.variant_name_flat.len();
    let mut vi: usize = 0;
    while vi < nvar {
        let p0: u32 = offs[vi];
        let mut p1: u32 = ptys.len() as u32;
        if vi + 1 < offs.len() {
            p1 = offs[vi + 1];
        }
        let f0: u32 = voff[vi];
        let mut f1: u32 = widths.len() as u32;
        if vi + 1 < voff.len() {
            f1 = voff[vi + 1];
        }
        let nf: usize = (f1 - f0) as usize;
        let n0: u32 = noff[vi];
        let mut n1: u32 = nflat.len() as u32;
        if vi + 1 < noff.len() {
            n1 = noff[vi + 1];
        }
        let nn: usize = (n1 - n0) as usize;
        if nn > 0 && nn != nf {
            return false;
        }
        let mut ps: usize = p0 as usize;
        let mut fi: u32 = f0;
        while fi < f1 {
            let gi: usize = fi as usize;
            let w: u32 = widths[gi];
            if ps >= cus.len() || ps + (w as usize) > ptys.len() {
                return false;
            }
            let cls: String = dbg_enum_class_at(
                prog, &ptys, &cus, &widths, &vsc, &vnm, gi, ps, depth,
            );
            if cls == "X" {
                return false;
            }
            ps += w as usize;
            fi += 1;
        }
        if ps != p1 as usize {
            return false;
        }
        vi += 1;
    }
    true
}

pub fn dbg_pad_helper() -> String {
    String::from("fn __dbg_pad(n: i32) -> String {\n    let mut s: String = String::new();\n    let mut i: i32 = 0;\n    while i < n {\n        s.push(' ');\n        i = i + 1;\n    }\n    s\n}\n\n")
}

pub fn dbg_float_helpers() -> String {
    String::from("fn __dbg_float_parts(x: f64, is32: i32, is_dbg: i32) -> String {\n    if x == 0.0 {\n        let mut z: String = String::from(\"0\");\n        if is_dbg == 1 {\n            z = String::from(\"0.0\");\n        }\n        if 1.0 / x < 0.0 {\n            z = format!(\"-{}\", z);\n        }\n        return z;\n    }\n    let mut neg: bool = false;\n    let mut ax: f64 = x;\n    if x < 0.0 {\n        neg = true;\n        ax = 0.0 - x;\n    }\n    if ax >= 9007199254740992.0 {\n        if ax >= 9200000000000000000.0 {\n            if ax >= 1.0e23 {\n                unreachable!();\n            }\n            let mut gv: f64 = 1.0;\n            let mut gd: i32 = 1;\n            while gv <= ax / 10.0 {\n                gv = gv * 10.0;\n                gd = gd + 1;\n            }\n            let mut rest: f64 = ax;\n            let mut digs: Vec<i32> = Vec::new();\n            let mut gi: i32 = 0;\n            while gi < gd {\n                let dg2: i32 = (rest / gv) as i32;\n                digs.push(dg2);\n                rest = rest - (dg2 as f64) * gv;\n                gv = gv / 10.0;\n                gi = gi + 1;\n            }\n            let mut ulpv: f64 = 0.0;\n            if is32 == 1 {\n                let b32b: i32 = f32_bits(ax as f32);\n                let nx32b: f32 = f32::from_bits(b32b + 1);\n                ulpv = nx32b as f64 - ax;\n            } else {\n                let bbb: i64 = f64_bits(ax);\n                let nxb: f64 = f64::from_bits(bbb + 1);\n                ulpv = nxb - ax;\n            }\n            let mmb: i64 = (ax / ulpv) as i64;\n            let meven: bool = mmb % 2 == 0;\n            let halfb: i64 = (ulpv / 2.0) as i64;\n            let mut kacc: i32 = 0;\n            let mut upacc: bool = false;\n            let mut found2: bool = false;\n            let mut bk: i32 = gd - 1;\n            while bk >= 0 && !found2 {\n                let mut diff: i64 = 0;\n                let mut db: bool = false;\n                let mut up: bool = false;\n                if bk > 0 {\n                    let s0: i32 = gd - bk;\n                    let sd: i32 = digs[s0];\n                    if sd > 5 {\n                        up = true;\n                    } else if sd == 5 {\n                        let mut nz: bool = false;\n                        let mut jj1: i32 = s0 + 1;\n                        while jj1 < gd {\n                            if digs[jj1] != 0 {\n                                nz = true;\n                            }\n                            jj1 = jj1 + 1;\n                        }\n                        if nz {\n                            up = true;\n                        } else {\n                            let lp: i32 = digs[s0 - 1];\n                            if lp % 2 != 0 {\n                                up = true;\n                            }\n                        }\n                    }\n                    if bk <= 15 {\n                        let mut sv: i64 = 0;\n                        let mut jj2: i32 = s0;\n                        while jj2 < gd {\n                            sv = sv * 10 + (digs[jj2] as i64);\n                            jj2 = jj2 + 1;\n                        }\n                        let mut dvb: i64 = 1;\n                        let mut jj3: i32 = 0;\n                        while jj3 < bk {\n                            dvb = dvb * 10;\n                            jj3 = jj3 + 1;\n                        }\n                        if up {\n                            diff = dvb - sv;\n                        } else {\n                            diff = sv;\n                        }\n                    } else {\n                        let mut low: i64 = 0;\n                        let mut jj4: i32 = gd - 15;\n                        while jj4 < gd {\n                            low = low * 10 + (digs[jj4] as i64);\n                            jj4 = jj4 + 1;\n                        }\n                        if up {\n                            let mut cv: i64 = 0;\n                            let mut jj5: i32 = gd - 15;\n                            while jj5 < gd {\n                                cv = cv * 10 + (9 - (digs[jj5] as i64));\n                                jj5 = jj5 + 1;\n                            }\n                            let mut all9: bool = true;\n                            let mut jj6: i32 = s0;\n                            while jj6 < gd - 15 {\n                                if digs[jj6] != 9 {\n                                    all9 = false;\n                                }\n                                jj6 = jj6 + 1;\n                            }\n                            if all9 {\n                                diff = cv + 1;\n                                if diff > 1000000000000000 {\n                                    db = true;\n                                }\n                            } else {\n                                db = true;\n                            }\n                        } else {\n                            let mut highz: bool = true;\n                            let mut jj7: i32 = s0;\n                            while jj7 < gd - 15 {\n                                if digs[jj7] != 0 {\n                                    highz = false;\n                                }\n                                jj7 = jj7 + 1;\n                            }\n                            if highz {\n                                diff = low;\n                            } else {\n                                db = true;\n                            }\n                        }\n                    }\n                }\n                let mut ok: bool = false;\n                if !db {\n                    if diff < halfb {\n                        ok = true;\n                    } else if diff == halfb && meven {\n                        ok = true;\n                    }\n                }\n                if ok {\n                    kacc = bk;\n                    upacc = up;\n                    found2 = true;\n                }\n                bk = bk - 1;\n            }\n            if !found2 {\n                unreachable!();\n            }\n            let keep: i32 = gd - kacc;\n            let mut cd: Vec<i32> = Vec::new();\n            let mut jj8: i32 = 0;\n            while jj8 < keep {\n                cd.push(digs[jj8]);\n                jj8 = jj8 + 1;\n            }\n            if upacc {\n                let mut jj9: i32 = keep - 1;\n                let mut done2: bool = false;\n                while jj9 >= 0 && !done2 {\n                    if cd[jj9] == 9 {\n                        cd[jj9] = 0;\n                        jj9 = jj9 - 1;\n                    } else {\n                        cd[jj9] = cd[jj9] + 1;\n                        done2 = true;\n                    }\n                }\n                if !done2 {\n                    cd.push(0);\n                    let mut jj10: i32 = keep;\n                    while jj10 > 0 {\n                        cd[jj10] = cd[jj10 - 1];\n                        jj10 = jj10 - 1;\n                    }\n                    cd[0] = 1;\n                }\n            }\n            let mut out3: String = String::new();\n            if neg {\n                out3.push('-');\n            }\n            let dn3: i32 = cd.len() as i32;\n            if is_dbg == 1 {\n                out3.push((48 + cd[0]) as char);\n                let mut lpos: i32 = dn3 - 1;\n                while lpos > 0 && cd[lpos] == 0 {\n                    lpos = lpos - 1;\n                }\n                let mut jj11: i32 = 1;\n                while jj11 <= lpos {\n                    if jj11 == 1 {\n                        out3.push('.');\n                    }\n                    out3.push((48 + cd[jj11]) as char);\n                    jj11 = jj11 + 1;\n                }\n                let expv2: i32 = dn3 - 1 + kacc;\n                out3 = format!(\"{}e{}\", out3, expv2);\n            } else {\n                let mut jj12: i32 = 0;\n                while jj12 < dn3 {\n                    out3.push((48 + cd[jj12]) as char);\n                    jj12 = jj12 + 1;\n                }\n                let mut z2: i32 = 0;\n                while z2 < kacc {\n                    out3.push('0');\n                    z2 = z2 + 1;\n                }\n            }\n            return out3;\n        }\n        let n: i64 = ax as i64;\n        let mut ulp: i64 = 0;\n        if is32 == 1 {\n            let b32: i32 = f32_bits(ax as f32);\n            let nx32: f32 = f32::from_bits(b32 + 1);\n            ulp = (nx32 as f64 - ax) as i64;\n        } else {\n            let bb: i64 = f64_bits(ax);\n            let nx: f64 = f64::from_bits(bb + 1);\n            ulp = (nx - ax) as i64;\n        }\n        let half: i64 = ulp / 2;\n        let mant_even: bool = (n / ulp) % 2 == 0;\n        let mut dv0: i64 = 1;\n        let mut d: i32 = 1;\n        while dv0 <= n / 10 {\n            dv0 = dv0 * 10;\n            d = d + 1;\n        }\n        let mut fi: i64 = n;\n        let mut k: i32 = 0;\n        let mut found: bool = false;\n        let mut kk: i32 = d - 1;\n        while kk >= 0 && !found {\n            let mut div: i64 = 1;\n            let mut j: i32 = 0;\n            while j < kk {\n                div = div * 10;\n                j = j + 1;\n            }\n            let mut f2: i64 = n / div;\n            let r2: i64 = n - f2 * div;\n            let h2: i64 = div / 2;\n            if r2 > h2 {\n                f2 = f2 + 1;\n            } else if r2 == h2 {\n                if f2 % 2 != 0 {\n                    f2 = f2 + 1;\n                }\n            }\n            let cand: i64 = f2 * div;\n            let mut diff: i64 = cand - n;\n            if diff < 0 {\n                diff = 0 - diff;\n            }\n            let mut ok: bool = false;\n            if diff < half {\n                ok = true;\n            } else if diff == half {\n                if mant_even {\n                    ok = true;\n                }\n            }\n            if ok {\n                fi = f2;\n                k = kk;\n                found = true;\n            }\n            kk = kk - 1;\n        }\n        if !found {\n            unreachable!();\n        }\n        let mut dv: i64 = 1;\n        let mut df: i32 = 1;\n        while dv <= fi / 10 {\n            dv = dv * 10;\n            df = df + 1;\n        }\n        let mut out2: String = String::new();\n        if neg {\n            out2.push('-');\n        }\n        if is_dbg == 1 {\n            out2.push((48 + (fi / dv) as i32) as char);\n            let mut rem: i64 = fi - (fi / dv) * dv;\n            let mut dd: i64 = dv / 10;\n            let mut cnt: i32 = 0;\n            while dd >= 1 {\n                if cnt == 0 {\n                    out2.push('.');\n                }\n                out2.push((48 + (rem / dd) as i32) as char);\n                rem = rem - (rem / dd) * dd;\n                dd = dd / 10;\n                cnt = cnt + 1;\n            }\n            let expv: i32 = df - 1 + k;\n            out2 = format!(\"{}e{}\", out2, expv);\n        } else {\n            let mut v2: i64 = fi;\n            let mut dd2: i64 = dv;\n            while dd2 >= 1 {\n                out2.push((48 + (v2 / dd2) as i32) as char);\n                v2 = v2 - (v2 / dd2) * dd2;\n                dd2 = dd2 / 10;\n            }\n            let mut z: i32 = 0;\n            while z < k {\n                out2.push('0');\n                z = z + 1;\n            }\n        }\n        return out2;\n    }\n    if ax < 0.0001 {\n        let mut sm: String = __wrs_dbgsmall(ax, is32, is_dbg);\n        if neg {\n            sm = format!(\"-{}\", sm);\n        }\n        return sm;\n    }\n    if ax >= 10000000000000000.0 {\n        unreachable!();\n    }\n    let mut p: i32 = 0;\n    let mut m: i64 = 0;\n    let mut found: bool = false;\n    while p <= 16 && !found {\n        let mut sc: f64 = 1.0;\n        let mut k: i32 = 0;\n        while k < p {\n            sc = sc * 10.0;\n            k = k + 1;\n        }\n        let s: f64 = ax * sc;\n        if s < 9007199254740992.0 {\n            let mut fi: i64 = s as i64;\n            let fr: f64 = s - (fi as f64);\n            if fr > 0.5 {\n                fi = fi + 1;\n            } else if fr == 0.5 {\n                if fi % 2 != 0 {\n                    fi = fi + 1;\n                }\n            }\n            let rf: f64 = (fi as f64) / sc;\n            let mut hit: bool = false;\n            if is32 == 1 {\n                let a32: f32 = ax as f32;\n                let r32: f32 = rf as f32;\n                if a32 == r32 {\n                    hit = true;\n                }\n            } else {\n                if rf == ax {\n                    hit = true;\n                }\n            }\n            if hit {\n                found = true;\n                m = fi;\n            }\n        }\n        if !found {\n            p = p + 1;\n        }\n    }\n    if !found {\n        unreachable!();\n    }\n    let mut out: String = String::new();\n    let mut div: i64 = 1;\n    let mut k2: i32 = 0;\n    while k2 < p {\n        div = div * 10;\n        k2 = k2 + 1;\n    }\n    let ip: i64 = m / div;\n    let mut fp: i64 = m % div;\n    if neg {\n        out.push('-');\n    }\n    out = format!(\"{}{}\", out, ip);\n    if p == 0 {\n        if is_dbg == 1 {\n            out.push('.');\n            out.push('0');\n        }\n    } else {\n        out.push('.');\n        let mut dd: i64 = div / 10;\n        while dd >= 1 {\n            let dg: i64 = fp / dd;\n            out.push((48 + dg as i32) as char);\n            fp = fp - dg * dd;\n            dd = dd / 10;\n        }\n    }\n    out\n}\n\nfn __dbg_f64(x: f64) -> String {\n    __dbg_float_parts(x, 0, 1)\n}\n\nfn __dbg_f32(x: f32) -> String {\n    let xd: f64 = x as f64;\n    __dbg_float_parts(xd, 1, 1)\n}\n\nfn __disp_f64(x: f64) -> String {\n    __dbg_float_parts(x, 0, 0)\n}\n\nfn __disp_f32(x: f32) -> String {\n    let xd: f64 = x as f64;\n    __dbg_float_parts(xd, 1, 0)\n}\n\n")
}

pub fn exp_float_helpers() -> String {
    String::from(
        "fn __exp_short(x: f64, is32: i32, upper: i32) -> String {
    if x == 0.0 {
        if 1.0 / x < 0.0 {
            return String::from(\"-0e0\");
        }
        return String::from(\"0e0\");
    }
    let mut neg: bool = false;
    let mut ax: f64 = x;
    if x < 0.0 {
        neg = true;
        ax = 0.0 - x;
    }
    let s: String = __dbg_float_parts(ax, is32, 0);
    let b = s.as_bytes();
    let n: usize = b.len();
    let mut dot: usize = n;
    let mut i: usize = 0;
    while i < n {
        if b[i] == 46 {
            dot = i;
            break;
        }
        i += 1;
    }
    let mut start: usize = 0;
    let mut e: i32 = 0;
    if dot > 0 && b[0] != 48 {
        start = 0;
        e = dot as i32 - 1;
    } else {
        let mut k: usize = dot + 1;
        while k < n && b[k] == 48 {
            k += 1;
        }
        start = k;
        e = 0 - (k as i32 - dot as i32);
    }
    let mut last: usize = 0;
    let mut j0: usize = n;
    while j0 > 0 {
        j0 -= 1;
        if j0 != dot && b[j0] != 48 {
            last = j0;
            break;
        }
    }
    let mut out: String = String::new();
    if neg {
        out.push('-');
    }
    let mut cnt: i32 = 0;
    let mut j: usize = start;
    while j <= last && j < n {
        if j != dot {
            if cnt == 1 {
                out.push('.');
            }
            out.push(b[j] as char);
            cnt += 1;
        }
        j += 1;
    }
    if upper == 1 {
        out.push('E');
    } else {
        out.push('e');
    }
    out = format!(\"{}{}\", out, e);
    out
}

fn __exp_prec(x: f64, p: i32, is32: i32, upper: i32) -> String {
    if p < 0 || p > 15 {
        unreachable!();
    }
    let mut neg: bool = false;
    let mut ax: f64 = x;
    if x < 0.0 {
        neg = true;
        ax = 0.0 - x;
    }
    if x == 0.0 && 1.0 / x < 0.0 {
        neg = true;
    }
    if ax != 0.0 {
        if ax < 0.0001 {
            let mut smp: String = __wrs_precsmall(ax, p, upper);
            if neg {
                smp = format!(\"-{}\", smp);
            }
            return smp;
        }
        if ax >= 1.0e23 {
            unreachable!();
        }
    }
    let mut e: i32 = 0;
    let mut m: f64 = ax;
    while m >= 10.0 {
        m = m / 10.0;
        e = e + 1;
    }
    while m > 0.0 && m < 1.0 {
        m = m * 10.0;
        e = e - 1;
    }
    let mut fi: i64 = 0;
    let mut k: i32 = 0;
    if ax >= 9007199254740992.0 {
        if ax >= 9200000000000000000.0 {
            let mut gv2: f64 = 1.0;
            let mut gd2: i32 = 1;
            while gv2 <= ax / 10.0 {
                gv2 = gv2 * 10.0;
                gd2 = gd2 + 1;
            }
            e = gd2 - 1;
            let mut rest2: f64 = ax;
            let mut digs2: Vec<i32> = Vec::new();
            let mut gi2: i32 = 0;
            while gi2 < gd2 {
                let dgt: i32 = (rest2 / gv2) as i32;
                digs2.push(dgt);
                rest2 = rest2 - (dgt as f64) * gv2;
                gv2 = gv2 / 10.0;
                gi2 = gi2 + 1;
            }
            let keep2: i32 = p + 1;
            let mut upd: bool = false;
            if keep2 < gd2 {
                let dd0: i32 = digs2[keep2];
                if dd0 > 5 {
                    upd = true;
                } else if dd0 == 5 {
                    let mut nz: bool = false;
                    let mut jj1: i32 = keep2 + 1;
                    while jj1 < gd2 {
                        if digs2[jj1] != 0 {
                            nz = true;
                        }
                        jj1 = jj1 + 1;
                    }
                    if nz {
                        upd = true;
                    } else {
                        let lp2: i32 = digs2[keep2 - 1];
                        if lp2 % 2 != 0 {
                            upd = true;
                        }
                    }
                }
            }
            let mut cd: Vec<i32> = Vec::new();
            let mut j2: i32 = 0;
            while j2 < keep2 {
                cd.push(digs2[j2]);
                j2 = j2 + 1;
            }
            let mut ovf: bool = false;
            if upd {
                let mut j3: i32 = keep2 - 1;
                let mut done2: bool = false;
                while j3 >= 0 && !done2 {
                    if cd[j3] == 9 {
                        cd[j3] = 0;
                        j3 = j3 - 1;
                    } else {
                        cd[j3] = cd[j3] + 1;
                        done2 = true;
                    }
                }
                if !done2 {
                    ovf = true;
                }
            }
            let mut outx: String = String::new();
            if neg {
                outx.push('-');
            }
            if ovf {
                outx.push('1');
                if p > 0 {
                    outx.push('.');
                    let mut z0: i32 = 0;
                    while z0 < p {
                        outx.push('0');
                        z0 = z0 + 1;
                    }
                }
                e = e + 1;
            } else {
                outx.push((48 + cd[0]) as char);
                if p > 0 {
                    outx.push('.');
                    let mut j4: i32 = 1;
                    while j4 < keep2 {
                        outx.push((48 + cd[j4]) as char);
                        j4 = j4 + 1;
                    }
                }
            }
            if upper == 1 {
                outx.push('E');
            } else {
                outx.push('e');
            }
            outx = format!(\"{}{}\", outx, e);
            return outx;
        }
        let n: i64 = ax as i64;
        let mut dv: i64 = 1;
        let mut d: i32 = 1;
        while dv <= n / 10 {
            dv = dv * 10;
            d = d + 1;
        }
        e = d - 1;
        let mut div: i64 = 1;
        let mut kk: i32 = 0;
        while kk < d - 1 - p {
            div = div * 10;
            kk = kk + 1;
        }
        fi = n / div;
        let r: i64 = n - fi * div;
        let half: i64 = div / 2;
        if r > half {
            fi = fi + 1;
        } else if r == half {
            if fi % 2 != 0 {
                fi = fi + 1;
            }
        }
    } else {
        let mut sc: f64 = 1.0;
        while k < p {
            sc = sc * 10.0;
            k = k + 1;
        }
        if ax != 0.0 {
            let s2: f64 = m * sc;
            if s2 >= 9007199254740992.0 {
                unreachable!();
            }
            fi = s2 as i64;
            let fr: f64 = s2 - (fi as f64);
            if fr > 0.5 {
                fi = fi + 1;
            } else if fr == 0.5 {
                if fi % 2 != 0 {
                    fi = fi + 1;
                }
            }
        }
    }
    let mut lim: i64 = 1;
    k = 0;
    while k < p {
        lim = lim * 10;
        k = k + 1;
    }
    if fi >= lim * 10 {
        fi = lim;
        e = e + 1;
    }
    let mut out: String = String::new();
    if neg {
        out.push('-');
    }
    let ip: i64 = fi / lim;
    let mut fp: i64 = fi % lim;
    out = format!(\"{}{}\", out, ip);
    if p > 0 {
        out.push('.');
        let mut dd: i64 = lim / 10;
        while dd >= 1 {
            let dg: i64 = fp / dd;
            out.push((48 + dg as i32) as char);
            fp = fp - dg * dd;
            dd = dd / 10;
        }
    }
    if upper == 1 {
        out.push('E');
    } else {
        out.push('e');
    }
    out = format!(\"{}{}\", out, e);
    out
}

fn __exp_f64(x: f64) -> String {
    __exp_short(x, 0, 0)
}

fn __expE_f64(x: f64) -> String {
    __exp_short(x, 0, 1)
}

fn __exp_f32(x: f32) -> String {
    __exp_short(x as f64, 1, 0)
}

fn __expE_f32(x: f32) -> String {
    __exp_short(x as f64, 1, 1)
}

fn __exp_p_f64(x: f64, p: i32) -> String {
    __exp_prec(x, p, 0, 0)
}

fn __exp_pE_f64(x: f64, p: i32) -> String {
    __exp_prec(x, p, 0, 1)
}

fn __exp_p_f32(x: f32, p: i32) -> String {
    __exp_prec(x as f64, p, 1, 0)
}

fn __exp_pE_f32(x: f32, p: i32) -> String {
    __exp_prec(x as f64, p, 1, 1)
}

"
    )
}

pub fn debug_helpers(prog: &crate::ast::AstProgram, containers: &Vec<String>, specs: &Vec<String>) -> String {
    let mut out: String = String::new();
    let mut si: usize = 0;
    while si < prog.structs.len() {
        let sd: crate::ast::StructDecl = prog.structs[si].clone();
        if dbg_has(prog, sd.name.clone()) && dbg_struct_ok(prog, si, 0) {
            let mut k: usize = 0;
            while k <= specs.len() {
                let mut spec: String = String::new();
                if k > 0 {
                    spec = specs[k - 1].clone();
                }
                let alt: bool = dbg_spec_alt(spec.as_str());
                let ph: String = dbg_ph(spec.as_str());
                let cfname: String = dbg_fn(sd.name.as_str(), spec.as_str());
                let pfname: String = dbgp_fn(sd.name.as_str(), spec.as_str());
                if k == 0 || !alt {
                    let mut labels: String = String::new();
                    let mut args: String = String::new();
                    let mut fi: usize = 0;
                    while fi < sd.field_names.len() {
                        if fi > 0 {
                            labels = format!("{}, ", labels);
                            args = format!("{}, ", args);
                        }
                        let fname: String = sd.field_names[fi].clone();
                        labels = format!("{}{}: {}", labels, fname, ph);
                        args = format!("{}x.{}", args, fname);
                        fi += 1;
                    }
                    out = format!(
                        "{}fn {}(x: {}) -> String {{\n    format!(\"{} {{{{ {} }}}}\"\n    , {})\n}}\n\n",
                        out, cfname, sd.name, sd.name, labels, args
                    );
                }
                if k == 0 || alt {
                    let mut pbody: String = format!(
                        "fn {}(x: {}, ind: i32) -> String {{\n    let mut out: String = String::from(\"{} {{\\n\");\n",
                        pfname, sd.name, sd.name
                    );
                    let mut fi2: usize = 0;
                    while fi2 < sd.field_names.len() {
                        let fname: String = sd.field_names[fi2].clone();
                        let mut cn: String = String::new();
                        let co: Option<String> = sd.field_custom[fi2].clone();
                        if let Some(x) = co {
                            cn = x;
                        }
                        let mut ctag: String = String::new();
                        let fv: crate::ast::Ty = sd.field_vec[fi2];
                        let fvn_p: String = sd.field_vec_name[fi2].clone();
                        let fon_p: String = sd.field_opt_name[fi2].clone();
                        if !fvn_p.is_empty() {
                            ctag = format!("vec_{}", fvn_p);
                        } else if fv != crate::ast::Ty::Unit {
                            ctag = format!("vec_{}", container_ty_name(fv));
                        } else {
                            let fo: crate::ast::Ty = sd.field_opt_elem[fi2];
                            if !fon_p.is_empty() {
                                ctag = format!("opt_{}", fon_p);
                            } else if fo != crate::ast::Ty::Unit {
                                ctag = format!("opt_{}", container_ty_name(fo));
                            }
                        }
                        if !ctag.is_empty() && container_exists(containers, ctag.clone()) {
                            pbody = format!(
                                "{}    let v{}: String = {}(x.{}, ind + 4);\n",
                                pbody, fi2, dbgp_fn(ctag.as_str(), spec.as_str()), fname
                            );
                            pbody = format!(
                                "{}    out = format!(\"{{}}{{}}{}: {{}},\\n\", out, __dbg_pad(ind + 4), v{});\n",
                                pbody, fname, fi2
                            );
                        } else if !cn.is_empty() && cn != "String" {
                            pbody = format!(
                                "{}    let v{}: String = {}(x.{}, ind + 4);\n",
                                pbody, fi2, dbgp_fn(cn.as_str(), spec.as_str()), fname
                            );
                            pbody = format!(
                                "{}    out = format!(\"{{}}{{}}{}: {{}},\\n\", out, __dbg_pad(ind + 4), v{});\n",
                                pbody, fname, fi2
                            );
                        } else {
                            let mut ln: String = format!(
                                "{}    out = format!(\"{{}}{{}}{}: ",
                                pbody, fname
                            );
                            ln = format!(
                                "{}{},\\n\", out, __dbg_pad(ind + 4), x.{});\n",
                                ln, ph, fname
                            );
                            pbody = ln;
                        }
                        fi2 += 1;
                    }
                    pbody = format!(
                        "{}    out = format!(\"{{}}{{}}\", out, __dbg_pad(ind));\n    out.push('}}');\n    out\n}}\n\n",
                        pbody
                    );
                    out = format!("{}{}", out, pbody);
                }
                k += 1;
            }
        }
        si += 1;
    }
    let mut ei: usize = 0;
    while ei < prog.enums.len() {
        let ed: crate::ast::EnumDecl = prog.enums[ei].clone();
        if dbg_has(prog, ed.name.clone()) && dbg_enum_ok(prog, ei, 0) {
            let offs: Vec<u32> = ed.variant_ptys_off.clone();
            let noff: Vec<u32> = ed.variant_named_off.clone();
            let nflat: Vec<String> = ed.variant_named_flat.clone();
            let cus: Vec<Option<String>> = ed.variant_custom_flat.clone();
            let ptys: Vec<crate::ast::Ty> = ed.variant_ptys_flat.clone();
            let widths: Vec<u32> = ed.variant_widths_flat.clone();
            let vsc: Vec<crate::ast::Ty> = ed.variant_vec_scalar_flat.clone();
            let vnm: Vec<String> = ed.variant_vec_named_flat.clone();
            let voffs: Vec<u32> = ed.variant_flat_off.clone();
            let nvar: usize = ed.variant_name_flat.len();
            let mut k: usize = 0;
            while k <= specs.len() {
                let mut spec: String = String::new();
                if k > 0 {
                    spec = specs[k - 1].clone();
                }
                let alt: bool = dbg_spec_alt(spec.as_str());
                let ph: String = dbg_ph(spec.as_str());
                let cfname: String = dbg_fn(ed.name.as_str(), spec.as_str());
                let pfname: String = dbgp_fn(ed.name.as_str(), spec.as_str());
                if k == 0 || !alt {
                    let mut arms: String = String::new();
                    let mut vi: usize = 0;
                    while vi < nvar {
                        let vname: String = ed.variant_name_flat[vi].clone();
                        let f0: u32 = voffs[vi];
                        let mut f1: u32 = widths.len() as u32;
                        if vi + 1 < voffs.len() {
                            f1 = voffs[vi + 1];
                        }
                        let nf: usize = (f1 - f0) as usize;
                        let n0: u32 = noff[vi];
                        let mut n1: u32 = nflat.len() as u32;
                        if vi + 1 < noff.len() {
                            n1 = noff[vi + 1];
                        }
                        let nn: usize = (n1 - n0) as usize;
                        if nn == 0 {
                            if nf == 0 {
                                arms = format!(
                                    "{}        {}::{} => {{ d = String::from(\"{}\"); }},\n",
                                    arms, ed.name, vname, vname
                                );
                            } else {
                                let mut binds: String = String::new();
                                let mut args: String = String::new();
                                let mut qm: String = String::new();
                                let mut fi: usize = 0;
                                while fi < nf {
                                    if fi > 0 {
                                        binds = format!("{}, ", binds);
                                        args = format!("{}, ", args);
                                        qm = format!("{}, ", qm);
                                    }
                                    binds = format!("{}a{}", binds, fi);
                                    args = format!("{}a{}", args, fi);
                                    qm = format!("{}{}", qm, ph);
                                    fi += 1;
                                }
                                arms = format!(
                                    "{}        {}::{}({}) => {{ d = format!(\"{}({})\", {}); }},\n",
                                    arms, ed.name, vname, binds, vname, qm, args
                                );
                            }
                        } else {
                            let mut binds: String = String::new();
                            let mut args: String = String::new();
                            let mut labels: String = String::new();
                            let mut fi: usize = 0;
                            while fi < nn {
                                let fname: String = nflat[(n0 as usize) + fi].clone();
                                if fi > 0 {
                                    binds = format!("{}, ", binds);
                                    args = format!("{}, ", args);
                                    labels = format!("{}, ", labels);
                                }
                                binds = format!("{}{}", binds, fname);
                                args = format!("{}{}", args, fname);
                                labels = format!("{}{}: {}", labels, fname, ph);
                                fi += 1;
                            }
                            arms = format!(
                                "{}        {}::{} {{ {} }} => {{ d = format!(\"{} {{{{ {} }}}}\"\n        , {}); }},\n",
                                arms, ed.name, vname, binds, vname, labels, args
                            );
                        }
                        vi += 1;
                    }
                    out = format!(
                        "{}fn {}(x: {}) -> String {{\n    let mut d: String = String::new();\n    match x {{\n{}    }}\n    d\n}}\n\n",
                        out, cfname, ed.name, arms
                    );
                }
                if k == 0 || alt {
                    let mut parms: String = String::new();
                    let mut vj: usize = 0;
                    while vj < nvar {
                        let vname: String = ed.variant_name_flat[vj].clone();
                        let p0: u32 = offs[vj];
                        let f0: u32 = voffs[vj];
                        let mut f1: u32 = widths.len() as u32;
                        if vj + 1 < voffs.len() {
                            f1 = voffs[vj + 1];
                        }
                        let nf: usize = (f1 - f0) as usize;
                        let n0: u32 = noff[vj];
                        let mut n1: u32 = nflat.len() as u32;
                        if vj + 1 < noff.len() {
                            n1 = noff[vj + 1];
                        }
                        let nn: usize = (n1 - n0) as usize;
                        if nn == 0 {
                            if nf == 0 {
                                parms = format!(
                                    "{}        {}::{} => {{ out = String::from(\"{}\"); }},\n",
                                    parms, ed.name, vname, vname
                                );
                            } else {
                                let mut binds: String = String::new();
                                let mut plines: String = String::new();
                                let mut ps: usize = p0 as usize;
                                let mut fi: usize = 0;
                                while fi < nf {
                                    if fi > 0 {
                                        binds = format!("{}, ", binds);
                                    }
                                    binds = format!("{}a{}", binds, fi);
                                    let gi: usize = (f0 as usize) + fi;
                                    let w: u32 = widths[gi];
                                    let cls: String = dbg_enum_class_at(
                                        prog, &ptys, &cus, &widths, &vsc, &vnm, gi, ps, 0,
                                    );
                                    let vexpr: String = format!("a{}", fi);
                                    let mut done: bool = false;
                                    if cls.starts_with("C:") {
                                        let tag: String = cls[2..].to_string();
                                        let hname: String = dbgp_fn(tag.as_str(), spec.as_str());
                                        plines = format!(
                                            "{}            let v{}: String = {}({}, ind + 4);\n",
                                            plines, fi, hname, vexpr
                                        );
                                        plines = format!(
                                            "{}            out = format!(\"{{}}{{}}{{}},\\n\", out, __dbg_pad(ind + 4), v{});\n",
                                            plines, fi
                                        );
                                        done = true;
                                    } else if cls.starts_with("N:") {
                                        let cn: String = cls[2..].to_string();
                                        let hname: String = dbgp_fn(cn.as_str(), spec.as_str());
                                        plines = format!(
                                            "{}            let v{}: String = {}({}, ind + 4);\n",
                                            plines, fi, hname, vexpr
                                        );
                                        plines = format!(
                                            "{}            out = format!(\"{{}}{{}}{{}},\\n\", out, __dbg_pad(ind + 4), v{});\n",
                                            plines, fi
                                        );
                                        done = true;
                                    }
                                    if !done {
                                        let mut ln: String = format!(
                                            "{}            out = format!(\"{{}}{{}}{}",
                                            plines, ph
                                        );
                                        ln = format!(
                                            "{},\\n\", out, __dbg_pad(ind + 4), {});\n",
                                            ln, vexpr
                                        );
                                        plines = ln;
                                    }
                                    ps += w as usize;
                                    fi += 1;
                                }
                                parms = format!(
                                    "{}        {}::{}({}) => {{\n            out = String::from(\"{}(\\n\");\n{}            out = format!(\"{{}}{{}}\", out, __dbg_pad(ind));\n            out.push(')');\n        }},\n",
                                    parms, ed.name, vname, binds, vname, plines
                                );
                            }
                        } else {
                            let mut binds: String = String::new();
                            let mut flines: String = String::new();
                            let mut ps: usize = p0 as usize;
                            let mut fi: usize = 0;
                            while fi < nn {
                                let fname: String = nflat[(n0 as usize) + fi].clone();
                                if fi > 0 {
                                    binds = format!("{}, ", binds);
                                }
                                binds = format!("{}{}", binds, fname);
                                let gi: usize = (f0 as usize) + fi;
                                let w: u32 = widths[gi];
                                let cls: String = dbg_enum_class_at(
                                    prog, &ptys, &cus, &widths, &vsc, &vnm, gi, ps, 0,
                                );
                                let mut done: bool = false;
                                if cls.starts_with("C:") {
                                    let tag: String = cls[2..].to_string();
                                    let hname: String = dbgp_fn(tag.as_str(), spec.as_str());
                                    flines = format!(
                                        "{}            let v{}: String = {}({}, ind + 4);\n",
                                        flines, fi, hname, fname
                                    );
                                    flines = format!(
                                        "{}            out = format!(\"{{}}{{}}{}: {{}},\\n\", out, __dbg_pad(ind + 4), v{});\n",
                                        flines, fname, fi
                                    );
                                    done = true;
                                } else if cls.starts_with("N:") {
                                    let cn: String = cls[2..].to_string();
                                    let hname: String = dbgp_fn(cn.as_str(), spec.as_str());
                                    flines = format!(
                                        "{}            let v{}: String = {}({}, ind + 4);\n",
                                        flines, fi, hname, fname
                                    );
                                    flines = format!(
                                        "{}            out = format!(\"{{}}{{}}{}: {{}},\\n\", out, __dbg_pad(ind + 4), v{});\n",
                                        flines, fname, fi
                                    );
                                    done = true;
                                }
                                if !done {
                                    let mut ln: String = format!(
                                        "{}            out = format!(\"{{}}{{}}{}: ",
                                        flines, fname
                                    );
                                    ln = format!(
                                        "{}{},\\n\", out, __dbg_pad(ind + 4), {});\n",
                                        ln, ph, fname
                                    );
                                    flines = ln;
                                }
                                ps += w as usize;
                                fi += 1;
                            }
                            parms = format!(
                                "{}        {}::{} {{ {} }} => {{\n            out = String::from(\"{} {{\\n\");\n{}            out = format!(\"{{}}{{}}\", out, __dbg_pad(ind));\n            out.push('}}');\n        }},\n",
                                parms, ed.name, vname, binds, vname, flines
                            );
                        }
                        vj += 1;
                    }
                    out = format!(
                        "{}fn {}(x: {}, ind: i32) -> String {{\n    let mut out: String = String::new();\n    match x {{\n{}    }}\n    out\n}}\n\n",
                        out, pfname, ed.name, parms
                    );
                }
                k += 1;
            }
        }
        ei += 1;
    }
    out = format!("{}{}", out, container_helpers(prog, containers, specs));
    out
}

fn span_len_at(src: &str, line: usize, col: usize) -> usize {
    if line == 0 || col == 0 {
        return 0;
    }
    let b = src.as_bytes();
    let mut ln: usize = 1;
    let mut c: usize = 1;
    let mut i: usize = 0;
    while i < b.len() {
        if ln == line && c == col {
            break;
        }
        if ln > line {
            break;
        }
        let ch: u8 = b[i];
        if ch == 10 {
            ln += 1;
            c = 1;
        } else {
            c += 1;
        }
        i += 1;
    }
    if ln != line || c != col || i >= b.len() {
        return 0;
    }
    let mut n: usize = 0;
    let mut j: usize = i;
    while j < b.len() {
        let ch: u8 = b[j];
        let ident = (ch >= 97 && ch <= 122)
            || (ch >= 65 && ch <= 90)
            || (ch >= 48 && ch <= 57)
            || ch == 95;
        if !ident {
            break;
        }
        n += 1;
        j += 1;
    }
    if n > 0 {
        return n;
    }
    if i + 1 < b.len() {
        let c1: u8 = b[i];
        let c2: u8 = b[i + 1];
        let two = (c1 == 61 && c2 == 61)
            || (c1 == 33 && c2 == 61)
            || (c1 == 60 && c2 == 61)
            || (c1 == 62 && c2 == 61)
            || (c1 == 38 && c2 == 38)
            || (c1 == 124 && c2 == 124)
            || (c1 == 60 && c2 == 60)
            || (c1 == 62 && c2 == 62)
            || (c1 == 45 && c2 == 62)
            || (c1 == 61 && c2 == 62)
            || (c1 == 58 && c2 == 58)
            || (c1 == 46 && c2 == 46)
            || (c1 == 43 && c2 == 61)
            || (c1 == 45 && c2 == 61)
            || (c1 == 42 && c2 == 61)
            || (c1 == 47 && c2 == 61)
            || (c1 == 37 && c2 == 61)
            || (c1 == 38 && c2 == 61)
            || (c1 == 124 && c2 == 61)
            || (c1 == 94 && c2 == 61)
            || (c1 == 58 && c2 == 61);
        if two {
            return 2;
        }
    }
    1
}

fn is_ident_b(ch: u8) -> bool {
    (ch >= 97 && ch <= 122) || (ch >= 65 && ch <= 90) || (ch >= 48 && ch <= 57) || ch == 95
}

fn scan_fn_pos(
    src: &str,
    out_names: &mut Vec<String>,
    out_lines: &mut Vec<usize>,
    out_cols: &mut Vec<usize>,
) {
    let b = src.as_bytes();
    let mut ln: usize = 1;
    let mut col: usize = 1;
    let mut i: usize = 0;
    while i < b.len() {
        let ch: u8 = b[i];
        if ch == 102 && i + 1 < b.len() && b[i + 1] == 110 {
            let prev_ok: bool = i == 0 || !is_ident_b(b[i - 1]);
            let mut j: usize = i + 2;
            let mut ws: bool = false;
            while j < b.len() && (b[j] == 32 || b[j] == 9 || b[j] == 10 || b[j] == 13) {
                j += 1;
                ws = true;
            }
            let mut name_ok: bool = false;
            if j < b.len() && is_ident_b(b[j]) && (b[j] < 48 || b[j] > 57) {
                name_ok = true;
            }
            if prev_ok && ws && name_ok {
                let s: usize = j;
                let mut e: usize = j;
                while e < b.len() && is_ident_b(b[e]) {
                    e += 1;
                }
                let nm: String = src[s..e].to_string();
                out_names.push(nm);
                let mut l2: usize = ln;
                let mut c2: usize = col;
                let mut q: usize = i;
                while q < s {
                    if b[q] == 10 {
                        l2 += 1;
                        c2 = 1;
                    } else {
                        c2 += 1;
                    }
                    q += 1;
                }
                out_lines.push(l2);
                out_cols.push(c2);
            }
        }
        if ch == 10 {
            ln += 1;
            col = 1;
        } else {
            col += 1;
        }
        i += 1;
    }
}

fn name_after_marker(msg: &str, marker: &str, names: &Vec<String>) -> i32 {
    let mb = marker.as_bytes();
    let b = msg.as_bytes();
    let mut i: usize = 0;
    while i + mb.len() <= b.len() {
        let mut k: usize = 0;
        let mut ok: bool = true;
        while k < mb.len() {
            if b[i + k] != mb[k] {
                ok = false;
            }
            k += 1;
        }
        if ok {
            let s: usize = i + mb.len();
            let mut j: usize = s;
            while j < b.len() && b[j] != 39 {
                j += 1;
            }
            if j < b.len() {
                let cand: String = msg[s..j].to_string();
                let mut m: usize = 0;
                while m < names.len() {
                    if names[m] == cand {
                        return m as i32;
                    }
                    m += 1;
                }
            }
        }
        i += 1;
    }
    -1
}

fn scan_type_pos(
    src: &str,
    out_names: &mut Vec<String>,
    out_lines: &mut Vec<usize>,
    out_cols: &mut Vec<usize>,
) {
    let b = src.as_bytes();
    let mut ln: usize = 1;
    let mut col: usize = 1;
    let mut i: usize = 0;
    while i < b.len() {
        let mut is_kw: bool = false;
        let mut kwlen: usize = 0;
        if i + 6 < b.len()
            && b[i] == 115
            && b[i + 1] == 116
            && b[i + 2] == 114
            && b[i + 3] == 117
            && b[i + 4] == 99
            && b[i + 5] == 116
            && b[i + 6] == 32
        {
            is_kw = true;
            kwlen = 6;
        }
        if i + 4 < b.len()
            && b[i] == 101
            && b[i + 1] == 110
            && b[i + 2] == 117
            && b[i + 3] == 109
            && b[i + 4] == 32
        {
            is_kw = true;
            kwlen = 4;
        }
        if is_kw {
            let prev_ok: bool = i == 0 || !is_ident_b(b[i - 1]);
            let j: usize = i + kwlen + 1;
            if prev_ok && j < b.len() && is_ident_b(b[j]) && (b[j] < 48 || b[j] > 57) {
                let s: usize = j;
                let mut e: usize = j;
                while e < b.len() && is_ident_b(b[e]) {
                    e += 1;
                }
                let nm: String = src[s..e].to_string();
                out_names.push(nm);
                let mut l2: usize = ln;
                let mut c2: usize = col;
                let mut q: usize = i;
                while q < s {
                    if b[q] == 10 {
                        l2 += 1;
                        c2 = 1;
                    } else {
                        c2 += 1;
                    }
                    q += 1;
                }
                out_lines.push(l2);
                out_cols.push(c2);
            }
        }
        if b[i] == 10 {
            ln += 1;
            col = 1;
        } else {
            col += 1;
        }
        i += 1;
    }
}

fn find_fn_in_msg(msg: &str, names: &Vec<String>) -> i32 {
    let k1: i32 = name_after_marker(msg, "in fn '", names);
    if k1 >= 0 {
        return k1;
    }
    let k2: i32 = name_after_marker(msg, "fn '", names);
    if k2 >= 0 {
        return k2;
    }
    let b = msg.as_bytes();
    let mut i: usize = 0;
    while i < b.len() {
        if b[i] == 39 {
            let s: usize = i + 1;
            let mut j: usize = s;
            while j < b.len() && b[j] != 39 {
                j += 1;
            }
            if j <= b.len() {
                let cand: String = msg[s..j].to_string();
                let mut k: usize = 0;
                while k < names.len() {
                    if names[k] == cand {
                        return k as i32;
                    }
                    k += 1;
                }
            }
            i = j + 1;
            continue;
        }
        i += 1;
    }
    -1
}

fn typecheck_compile_error(
    e: crate::typecheck::TError,
    names: &Vec<String>,
    lines: &Vec<usize>,
    cols: &Vec<usize>,
    tnames: &Vec<String>,
    tlines: &Vec<usize>,
    tcols: &Vec<usize>,
) -> CompileError {
    let k: i32 = find_fn_in_msg(&e.msg, names);
    let mut ln: usize = 0;
    let mut cl: usize = 0;
    let mut le: usize = 0;
    if k >= 0 {
        let ki: usize = k as usize;
        if ki < lines.len() && ki < cols.len() {
            ln = lines[ki];
            cl = cols[ki];
            le = names[ki].len();
        }
    }
    if k < 0 {
        let kt: i32 = name_after_marker(&e.msg, "typ '", tnames);
        if kt >= 0 {
            let ki2: usize = kt as usize;
            if ki2 < tlines.len() && ki2 < tcols.len() {
                ln = tlines[ki2];
                cl = tcols[ki2];
                le = tnames[ki2].len();
            }
        }
    }
    CompileError {
        msg: e.msg,
        line: ln,
        col: cl,
        phase: PHASE_TYPECHECK,
        len: le,
    }
}
pub fn compile(src: &str) -> Result<Vec<u8>, CompileError> {
    let prog = prepare(src).map_err(|e| CompileError {
        len: span_len_at(src, e.line, e.col),
        msg: e.msg,
        line: e.line,
        col: e.col,
        phase: PHASE_PARSE,
    })?;
    if prog.funcs.is_empty() {
        return Err(CompileError {
            msg: "keine funktionen im quellcode".to_string(),
            line: 1,
            col: 1,
            phase: PHASE_COMPILE,
            len: 0,
        });
    }
    let mut fp_names: Vec<String> = Vec::new();
    let mut fp_lines: Vec<usize> = Vec::new();
    let mut fp_cols: Vec<usize> = Vec::new();
    scan_fn_pos(src, &mut fp_names, &mut fp_lines, &mut fp_cols);
    let mut tp_names: Vec<String> = Vec::new();
    let mut tp_lines: Vec<usize> = Vec::new();
    let mut tp_cols: Vec<usize> = Vec::new();
    scan_type_pos(src, &mut tp_names, &mut tp_lines, &mut tp_cols);
    let checked: crate::typecheck::Program =
        crate::typecheck::check(prog).map_err(|e| {
            typecheck_compile_error(
                e,
                &fp_names,
                &fp_lines,
                &fp_cols,
                &tp_names,
                &tp_lines,
                &tp_cols,
            )
        })?;
    let bytes: Vec<u8> = crate::irmit::emit_streamed(&checked).map_err(|e| CompileError {
        msg: e.msg,
        line: 0,
        col: 0,
        phase: PHASE_CODEGEN,
        len: 0,
    })?;
    Ok(bytes)
}

pub fn subset_doc() -> &'static str {
    "\
wasmrustwasm-teilmenge (v0):
- exportierte fns: '#[no_mangle]' + 'pub extern \"C\" fn' / 'pub fn'
- typen: i32, i64, f32, f64, bool (u8/u16/u32/u64/usize/isize gealienisiert auf i32/i64)
- stmts: let/mut, zuweisung '=', if/else, while, loop, break, continue, return, ausdruck
- ausdrucksoperator: arithmetik, compare, bits, &&, ||, unär -/!, 'as' casts
- struct: 'struct Name { feld: ty, ... }', felder skalarer typ, struct-literal als let-init/zuweisung, feld-zugriff 'x.feld' (v0.5)
- enum: 'enum Name { V1, V2(payload-tys...) }', konstruktion 'Name::V(args)', slots: tag(i32)-slot + payload-slots je variante; let-init, komplette enum-zuweisung, copy-by-value (v0.6)
- match: 'match e { Name::V(binds) => {..}, _ => {..} }' — scrutinee: enum-variable, arme als if-kette über tag, binds kopieren payload-slots, '_' erzwungen (v0.6)
- for: 'for v in a..b { .. }' — range-only (int), desugar zu while mit end-snapshot; continue → [v=v+1, continue]
- impl: 'impl Name { fn m(..) }' → flatten zu freien fns 'Name::m', aufruf 'Name::m(args)'; kein self/&self/&mut als receiver (v0.8)
- mod: 'pub mod x;' / 'mod x;' wird toleriert (skip-to-';') — multi-file-union passiert im CompilerBackend (alle src/**/*.rs werden konkatiniert, EIN namespace, v0.9)
- memory: jede emitted wasm hat exported 'memory' (1024 pages, 64 MiB, max) + global $sp + builtin 'alloc(n: i32) -> i32' (16-byte-aligned bump-allocator, fn-idx 0, immer exportiert; eigen-definiertes fn 'alloc' ist verboten); user-fns dadurch ab wasm-fn-idx 1 (v0.10)
    "
}
