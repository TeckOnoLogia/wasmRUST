use std::collections::BTreeSet;

use backend::{BuildOptions, CompileBackend, CompileOutput, Error, GlueMode, Project, Result};

mod sha256;

pub struct CompilerBackend;

impl CompilerBackend {
    pub fn new() -> Self {
        Self
    }
}

impl Default for CompilerBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Default, Clone)]
struct DepInfo {
    name: String,
    package: String,
    version: String,
    path: String,
    optional: bool,
    target: String,
    features: Vec<String>,
    no_default: bool,
}

#[derive(Default, Clone)]
struct FeatDef {
    name: String,
    items: Vec<String>,
}

#[derive(Default)]
struct ManifestInfo {
    members: Vec<String>,
    default_members: Vec<String>,
    deps: Vec<DepInfo>,
    features: Vec<FeatDef>,
    package_name: String,
    lib_path: String,
    bin_path: String,
}

fn quoted_after(line: &str, key: &str) -> Option<String> {
    let k = line.find(key)?;
    let rest = &line[k + key.len()..];
    let start = rest.find('"')?;
    let after = &rest[start + 1..];
    let end = after.find('"')?;
    Some(after[..end].to_string())
}

fn quoted_list(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest: &str = text;
    while let Some(i) = rest.find('"') {
        let after = &rest[i + 1..];
        match after.find('"') {
            Some(j) => {
                out.push(after[..j].to_string());
                rest = &after[j + 1..];
            }
            None => break,
        }
    }
    out
}

fn parse_members(text: &str, out: &mut Vec<String>) {
    for m in quoted_list(text) {
        out.push(m);
    }
}

pub fn expand_members(project: &Project, members: &Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for m in members.iter() {
        let pat: &str = m;
        if !pat.contains('*') {
            if !out.iter().any(|x| x == pat) {
                out.push(pat.to_string());
            }
            continue;
        }
        let mut prefix: String = String::new();
        if let Some(pos) = pat.rfind('/') {
            prefix = pat[..pos].to_string();
        }
        let mut hits: BTreeSet<String> = BTreeSet::new();
        for (k, _) in project.iter() {
            if !k.ends_with("/Cargo.toml") {
                continue;
            }
            let dir: &str = &k[..k.len() - "/Cargo.toml".len()];
            if dir.is_empty() || dir.contains('*') {
                continue;
            }
            if prefix.is_empty() {
                if dir.contains('/') {
                    continue;
                }
            } else {
                if !dir.starts_with(&prefix) || dir.len() == prefix.len() {
                    continue;
                }
                let rest: &str = &dir[prefix.len()..];
                if !rest.starts_with('/') {
                    continue;
                }
                let tail: &str = &rest[1..];
                if tail.is_empty() || tail.contains('/') {
                    continue;
                }
            }
            hits.insert(dir.to_string());
        }
        for h in hits.into_iter() {
            if !out.iter().any(|x| *x == h) {
                out.push(h);
            }
        }
    }
    out
}

fn value_balanced(s: &str) -> bool {
    let mut braces: i32 = 0;
    let mut brackets: i32 = 0;
    for ch in s.chars() {
        match ch {
            '{' => braces += 1,
            '}' => braces -= 1,
            '[' => brackets += 1,
            ']' => brackets -= 1,
            _ => {}
        }
    }
    braces <= 0 && brackets <= 0
}

fn dep_section_target(section: &str) -> Option<String> {
    if section == "dependencies"
        || section == "dev-dependencies"
        || section == "build-dependencies"
    {
        return Some(String::new());
    }
    if let Some(pre) = section.strip_suffix(".dependencies") {
        if let Some(t) = pre.strip_prefix("target.") {
            return Some(t.to_string());
        }
    }
    None
}

fn dep_entry_target(section: &str) -> Option<String> {
    if section.starts_with("dependencies.") {
        return Some(String::new());
    }
    if let Some(rest) = section.strip_prefix("target.") {
        if let Some(pos) = rest.find(".dependencies.") {
            return Some(rest[..pos].to_string());
        }
    }
    None
}

fn entry_key(line: &str) -> String {
    match line.find('=') {
        Some(eq) => line[..eq].trim().to_string(),
        None => String::new(),
    }
}

fn parse_dep_line(line: &str, name: &str, target: &str, deps: &mut Vec<DepInfo>) {
    if name.is_empty() {
        return;
    }
    let mut d: DepInfo = DepInfo::default();
    d.name = name.to_string();
    d.target = target.to_string();
    if let Some(p) = quoted_after(line, "path") {
        d.path = p;
    }
    if let Some(p) = quoted_after(line, "package") {
        d.package = p;
    }
    if let Some(v) = quoted_after(line, "version") {
        d.version = v;
    } else if let Some(eq) = line.find('=') {
        let rest: &str = line[eq + 1..].trim();
        if rest.starts_with('"') {
            if let Some(end) = rest[1..].find('"') {
                d.version = rest[1..1 + end].to_string();
            }
        }
    }
    if line.contains("optional = true") {
        d.optional = true;
    }
    if line.contains("default-features = false") {
        d.no_default = true;
    }
    if let Some(fpos) = line.find("features") {
        let rest: &str = &line[fpos..];
        for f in quoted_list(rest) {
            d.features.push(f);
        }
    }
    deps.push(d);
}

fn parse_feat_line(line: &str, feats: &mut Vec<FeatDef>) {
    if let Some(eq) = line.find('=') {
        let name: String = line[..eq].trim().to_string();
        if name.is_empty() {
            return;
        }
        let mut items: Vec<String> = Vec::new();
        for q in quoted_list(&line[eq + 1..]) {
            items.push(q);
        }
        feats.push(FeatDef { name, items });
    }
}

fn manifest_info(text: &str) -> ManifestInfo {
    let mut info = ManifestInfo::default();
    let mut section = String::new();
    let mut buf = String::new();
    let mut in_array = false;
    let mut ws_key = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if in_array {
            buf.push(' ');
            buf.push_str(line);
            if line.contains(']') {
                if section == "workspace" {
                    if ws_key == "default-members" {
                        parse_members(&buf, &mut info.default_members);
                    } else {
                        parse_members(&buf, &mut info.members);
                    }
                } else if section == "features" {
                    parse_feat_line(&buf, &mut info.features);
                }
                in_array = false;
            }
            continue;
        }
        if line.starts_with("[[") && line.ends_with("]]") {
            section = format!("[[{}]]", &line[2..line.len() - 2].trim());
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_string();
            continue;
        }
        if section == "package" {
            if let Some(eq) = line.find('=') {
                if line[..eq].trim() == "name" {
                    if let Some(v) = quoted_after(line, "name") {
                        info.package_name = v;
                    }
                }
            }
            continue;
        }
        if section == "lib" {
            if let Some(eq) = line.find('=') {
                if line[..eq].trim() == "path" {
                    if let Some(v) = quoted_after(line, "path") {
                        info.lib_path = v;
                    }
                }
            }
            continue;
        }
        if section == "[[bin]]" {
            if let Some(eq) = line.find('=') {
                if line[..eq].trim() == "path" && info.bin_path.is_empty() {
                    if let Some(v) = quoted_after(line, "path") {
                        info.bin_path = v;
                    }
                }
            }
            continue;
        }
        if section == "workspace"
            && (line.starts_with("members") || line.starts_with("default-members"))
        {
            if let Some(eq) = line.find('=') {
                let key = line[..eq].trim().to_string();
                ws_key = key;
                let value = line[eq + 1..].trim();
                buf = value.to_string();
                if value.contains(']') {
                    if ws_key == "default-members" {
                        parse_members(value, &mut info.default_members);
                    } else {
                        parse_members(value, &mut info.members);
                    }
                } else {
                    in_array = true;
                }
            }
            continue;
        }
        if section == "features" {
            if let Some(eq) = line.find('=') {
                let value = line[eq + 1..].trim();
                if value_balanced(value) {
                    parse_feat_line(line, &mut info.features);
                } else {
                    buf = line.to_string();
                    in_array = true;
                }
            }
            continue;
        }
        if let Some(target) = dep_section_target(&section) {
            if line.contains('=') {
                let key: String = entry_key(line);
                if value_balanced(line) {
                    parse_dep_line(line, &key, &target, &mut info.deps);
                    continue;
                }
                buf = line.to_string();
            } else if !buf.is_empty() {
                buf.push(' ');
                buf.push_str(line);
            }
            if !buf.is_empty() && value_balanced(&buf) {
                let key: String = entry_key(&buf);
                let entry: String = buf.clone();
                buf.clear();
                parse_dep_line(&entry, &key, &target, &mut info.deps);
            }
            continue;
        }
        if let Some(target) = dep_entry_target(&section) {
            if !buf.is_empty() {
                buf.push(' ');
                buf.push_str(line);
            } else {
                buf = line.to_string();
            }
            if value_balanced(&buf) {
                let entry: String = buf.clone();
                buf.clear();
                let mut nm: String = section.clone();
                if let Some(pos) = nm.rfind('.') {
                    nm = nm[pos + 1..].to_string();
                }
                parse_dep_line(&entry, &nm, &target, &mut info.deps);
            }
            continue;
        }
    }
    info
}

fn feat_items(info: &ManifestInfo, name: &str) -> Vec<String> {
    let mut i: usize = 0;
    while i < info.features.len() {
        if info.features[i].name == name {
            return info.features[i].items.clone();
        }
        i += 1;
    }
    Vec::new()
}

fn push_unique(v: &mut Vec<String>, s: String) {
    let mut i: usize = 0;
    while i < v.len() {
        if v[i] == s {
            return;
        }
        i += 1;
    }
    v.push(s);
}

fn crate_module_name(name: &str) -> String {
    let mut out: String = String::new();
    for c in name.chars() {
        if c == '-' {
            out.push('_');
        } else {
            out.push(c);
        }
    }
    out
}

fn crate_feat(crate_module: &str, feat: &str) -> String {
    if crate_module.is_empty() {
        return feat.to_string();
    }
    let mut m: String = String::new();
    for c in crate_module.chars() {
        if c.is_ascii_alphanumeric() || c == '_' {
            m.push(c);
        } else {
            m.push('_');
        }
    }
    format!("__crate_{m}__{feat}")
}

fn rewrite_cfg_feature_names(attr: &str, crate_module: &str) -> String {
    if crate_module.is_empty() {
        return attr.to_string();
    }
    let mut out: String = String::new();
    let mut rest: &str = attr;
    loop {
        let pos = match rest.find("feature") {
            Some(p) => p,
            None => {
                out.push_str(rest);
                break;
            }
        };
        out.push_str(&rest[..pos]);
        let after: &str = &rest[pos..];
        let b: &[u8] = after.as_bytes();
        let mut j: usize = 7;
        while j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
            j += 1;
        }
        if j >= b.len() || b[j] != b'=' {
            out.push_str(&after[..7]);
            rest = &after[7..];
            continue;
        }
        j += 1;
        while j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
            j += 1;
        }
        if j >= b.len() || b[j] != b'"' {
            out.push_str(&after[..7]);
            rest = &after[7..];
            continue;
        }
        let start: usize = j + 1;
        let end: usize = match after[start..].find('"') {
            Some(e) => start + e,
            None => {
                out.push_str(rest);
                break;
            }
        };
        let feat: &str = &after[start..end];
        out.push_str("feature = \"");
        out.push_str(&crate_feat(crate_module, feat));
        out.push('"');
        rest = &after[end + 1..];
    }
    out
}

fn rewrite_cfg_features(text: &str, crate_module: &str) -> String {
    if crate_module.is_empty() || !text.contains("#[cfg") {
        return text.to_string();
    }
    let b: &[u8] = text.as_bytes();
    let mut out: String = String::with_capacity(text.len());
    let mut i: usize = 0;
    while i < b.len() {
        if b[i] == b'#' && i + 1 < b.len() && b[i + 1] == b'[' {
            let sub: &str = &text[i..];
            if sub.starts_with("#[cfg") {
                if let Some(end) = attr_end(sub) {
                    let attr: &str = &sub[..end];
                    out.push_str(&rewrite_cfg_feature_names(attr, crate_module));
                    i += end;
                    continue;
                }
            }
        }
        let ch: char = match text[i..].chars().next() {
            Some(c) => c,
            None => break,
        };
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn dep_feature_extras(info: &ManifestInfo, active: &Vec<String>, dep: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut i: usize = 0;
    while i < active.len() {
        for it in feat_items(info, &active[i]) {
            if let Some(pos) = it.find('/') {
                let base_raw: String = it[..pos].trim().to_string();
                let base: String = base_raw.trim_end_matches('?').to_string();
                if base == dep {
                    let f: String = it[pos + 1..].trim().to_string();
                    if !f.is_empty() {
                        push_unique(&mut out, f);
                    }
                }
            }
        }
        i += 1;
    }
    out
}

fn features_active(info: &ManifestInfo, wanted: &Vec<String>) -> Vec<String> {
    let mut act: Vec<String> = Vec::new();
    for w in wanted.iter() {
        push_unique(&mut act, w.clone());
    }
    let mut i: usize = 0;
    while i < act.len() {
        let nm: String = act[i].clone();
        for it in feat_items(info, &nm) {
            if it.starts_with("dep:") {
                continue;
            }
            if let Some(pos) = it.find('/') {
                let base_raw: String = it[..pos].trim().to_string();
                let weak: bool = base_raw.ends_with('?');
                let base: String = base_raw.trim_end_matches('?').to_string();
                if !base.is_empty() && !weak {
                    push_unique(&mut act, base);
                }
                continue;
            }
            push_unique(&mut act, it.clone());
        }
        i += 1;
    }
    act
}

fn validate_features(info: &ManifestInfo, manifest_path: &str) -> Result<()> {
    let mut fi: usize = 0;
    while fi < info.features.len() {
        let feat: &FeatDef = &info.features[fi];
        let mut ii: usize = 0;
        while ii < feat.items.len() {
            let it: &String = &feat.items[ii];
            ii += 1;
            if let Some(rest) = it.strip_prefix("dep:") {
                let name: &str = rest.trim();
                match info.deps.iter().find(|d| d.name == name) {
                    Some(d) if d.optional => {}
                    Some(_) => {
                        return Err(Error::Other(format!(
                            "wasmrustwasm-backend: {manifest_path}: feature '{}' nutzt 'dep:{name}', aber '{name}' ist nicht optional",
                            feat.name
                        )));
                    }
                    None => {
                        return Err(Error::Other(format!(
                            "wasmrustwasm-backend: {manifest_path}: feature '{}' nutzt 'dep:{name}', aber abhängigkeit '{name}' fehlt",
                            feat.name
                        )));
                    }
                }
                continue;
            }
            if let Some(pos) = it.find('/') {
                let base_raw: &str = it[..pos].trim();
                let weak: bool = base_raw.ends_with('?');
                let base: &str = base_raw.trim_end_matches('?');
                match info.deps.iter().find(|d| d.name == base) {
                    Some(d) => {
                        if weak && !d.optional {
                            return Err(Error::Other(format!(
                                "wasmrustwasm-backend: {manifest_path}: feature '{}' nutzt '{base}?/{}', aber '{base}' ist nicht optional",
                                feat.name,
                                &it[pos + 1..]
                            )));
                        }
                    }
                    None => {
                        return Err(Error::Other(format!(
                            "wasmrustwasm-backend: {manifest_path}: feature '{}' nutzt '{base}/{}', aber abhängigkeit '{base}' fehlt",
                            feat.name,
                            &it[pos + 1..]
                        )));
                    }
                }
            }
        }
        fi += 1;
    }
    Ok(())
}

fn dep_is_active(info: &ManifestInfo, d: &DepInfo, active: &Vec<String>) -> bool {
    if !target_active(&d.target) {
        return false;
    }
    if !d.optional {
        return true;
    }
    let mut i: usize = 0;
    while i < active.len() {
        for it in feat_items(info, &active[i]) {
            if it == format!("dep:{}", d.name) {
                return true;
            }
        }
        i += 1;
    }
    let mut j: usize = 0;
    while j < active.len() {
        if active[j] == d.name {
            return true;
        }
        j += 1;
    }
    false
}

fn group_inner<'a>(t: &'a str, name: &str) -> Option<&'a str> {
    if let Some(rest) = t.strip_prefix(name) {
        if rest.starts_with('(') && rest.ends_with(')') {
            return Some(&rest[1..rest.len() - 1]);
        }
    }
    None
}

fn split_top(s: &str, sep: char) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut depth: i32 = 0;
    let mut cur: String = String::new();
    for ch in s.chars() {
        match ch {
            '(' => {
                depth += 1;
                cur.push(ch);
            }
            ')' => {
                depth -= 1;
                cur.push(ch);
            }
            c if c == sep && depth == 0 => {
                out.push(cur.trim().to_string());
                cur = String::new();
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn cfg_kv(key: &str, val: &str) -> bool {
    match key {
        "target_arch" => val == "wasm32",
        "target_os" => val == "unknown",
        "target_family" => val == "wasm",
        "target_pointer_width" => val == "32",
        "target_endian" => val == "little",
        _ => false,
    }
}

fn cfg_expr(s: &str) -> bool {
    let t: &str = s.trim();
    if let Some(inner) = group_inner(t, "all") {
        for part in split_top(inner, ',') {
            if !cfg_expr(&part) {
                return false;
            }
        }
        return true;
    }
    if let Some(inner) = group_inner(t, "any") {
        for part in split_top(inner, ',') {
            if cfg_expr(&part) {
                return true;
            }
        }
        return false;
    }
    if let Some(inner) = group_inner(t, "not") {
        return !cfg_expr(inner);
    }
    if t == "unix" || t == "windows" || t == "test" || t == "debug_assertions" {
        return false;
    }
    if let Some(eq) = t.find('=') {
        let key: &str = t[..eq].trim().trim_matches('\'').trim_matches('"');
        let val: &str = t[eq + 1..].trim().trim_matches('\'').trim_matches('"');
        return cfg_kv(key, val);
    }
    false
}

pub fn target_active(target: &str) -> bool {
    let t: &str = target.trim().trim_matches('\'').trim_matches('"');
    if t.is_empty() {
        return true;
    }
    if t.starts_with("cfg(") && t.ends_with(')') {
        return cfg_expr(&t[4..t.len() - 1]);
    }
    t == "wasm32-unknown-unknown"
}

pub fn config_vendor_dirs(project: &Project) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut ci: usize = 0;
    while ci < 2 {
        let key: &str = if ci == 0 {
            ".cargo/config.toml"
        } else {
            ".cargo/config"
        };
        ci += 1;
        let bytes = match project.get(key) {
            Some(b) => b,
            None => continue,
        };
        let text = String::from_utf8_lossy(bytes);
        let mut section: String = String::new();
        for raw in text.lines() {
            let line: &str = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                section = line[1..line.len() - 1].trim().to_string();
                continue;
            }
            if !section.starts_with("source.") {
                continue;
            }
            if let Some(eq) = line.find('=') {
                if line[..eq].trim() == "directory" {
                    if let Some(v) = quoted_after(line, "directory") {
                        push_unique(&mut out, v);
                    }
                }
            }
        }
    }
    out
}

fn read_checksum_string(bytes: &[u8], i: &mut usize) -> Option<String> {
    if bytes.get(*i) != Some(&b'"') {
        return None;
    }
    *i += 1;
    let mut out: String = String::new();
    while *i < bytes.len() {
        let c: u8 = bytes[*i];
        *i += 1;
        if c == b'"' {
            return Some(out);
        }
        if c == b'\\' {
            let e: u8 = *bytes.get(*i)?;
            *i += 1;
            let ch: char = match e {
                b'"' => '"',
                b'\\' => '\\',
                b'n' => '\n',
                b'r' => '\r',
                b't' => '\t',
                _ => e as char,
            };
            out.push(ch);
        } else {
            out.push(c as char);
        }
    }
    None
}

fn checksum_entries(text: &str) -> Vec<(String, String)> {
    let bytes: &[u8] = text.as_bytes();
    let mut out: Vec<(String, String)> = Vec::new();
    let files_pos: usize = match text.find("\"files\"") {
        Some(p) => p + 7,
        None => return out,
    };
    let mut i: usize = files_pos;
    while i < bytes.len() && bytes[i] != b'{' {
        i += 1;
    }
    if i >= bytes.len() {
        return out;
    }
    i += 1;
    loop {
        while i < bytes.len()
            && (bytes[i] == b' '
                || bytes[i] == b'\n'
                || bytes[i] == b'\r'
                || bytes[i] == b'\t'
                || bytes[i] == b',')
        {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'}' {
            break;
        }
        let key: String = match read_checksum_string(bytes, &mut i) {
            Some(s) => s,
            None => break,
        };
        while i < bytes.len() && bytes[i] != b':' {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        i += 1;
        while i < bytes.len() && bytes[i] != b'"' {
            i += 1;
        }
        let val: String = match read_checksum_string(bytes, &mut i) {
            Some(s) => s,
            None => break,
        };
        out.push((key, val));
    }
    out
}

#[derive(Clone, Default)]
struct LockPkg {
    name: String,
    version: String,
    checksum: String,
}

fn lock_packages(project: &Project) -> Result<Vec<LockPkg>> {
    let bytes = match project.get("Cargo.lock") {
        Some(b) => b,
        None => return Ok(Vec::new()),
    };
    let text: String = String::from_utf8_lossy(bytes).to_string();
    let value: toml::Value = toml::from_str(&text)
        .map_err(|e| Error::Other(format!("lockfile: Cargo.lock: {e}")))?;
    let list = match value.get("package").and_then(|p| p.as_array()) {
        Some(a) => a,
        None => return Ok(Vec::new()),
    };
    let mut out: Vec<LockPkg> = Vec::new();
    for p in list {
        let mut lk: LockPkg = LockPkg::default();
        if let Some(n) = p.get("name").and_then(|v| v.as_str()) {
            lk.name = n.to_string();
        }
        if let Some(v) = p.get("version").and_then(|v| v.as_str()) {
            lk.version = v.to_string();
        }
        if let Some(c) = p.get("checksum").and_then(|v| v.as_str()) {
            lk.checksum = c.to_string();
        }
        if !lk.name.is_empty() {
            out.push(lk);
        }
    }
    Ok(out)
}

fn vendor_package_version(project: &Project, dir: &str) -> Option<String> {
    let key: String = format!("{dir}/Cargo.toml");
    let bytes = project.get(&key)?;
    let text: String = String::from_utf8_lossy(bytes).to_string();
    let value: toml::Value = toml::from_str(&text).ok()?;
    value
        .get("package")?
        .get("version")?
        .as_str()
        .map(|s| s.to_string())
}

fn vendor_package_checksum(project: &Project, dir: &str) -> Option<String> {
    let key: String = format!("{dir}/.cargo-checksum.json");
    let bytes = project.get(&key)?;
    let text: String = String::from_utf8_lossy(bytes).to_string();
    let bytes2: &[u8] = text.as_bytes();
    let pos: usize = text.find("\"package\"")? + 9;
    let mut i: usize = pos;
    while i < bytes2.len() && bytes2[i] != b':' {
        i += 1;
    }
    if i >= bytes2.len() {
        return None;
    }
    i += 1;
    while i < bytes2.len() && bytes2[i] != b'"' {
        i += 1;
    }
    read_checksum_string(bytes2, &mut i)
}

fn verify_vendor_dir(project: &Project, dir: &str, d: &DepInfo) -> Result<()> {
    let key: String = format!("{dir}/.cargo-checksum.json");
    let bytes = match project.get(&key) {
        Some(b) => b,
        None => return Ok(()),
    };
    let text: String = String::from_utf8_lossy(bytes).to_string();
    let entries: Vec<(String, String)> = checksum_entries(&text);
    if entries.is_empty() {
        return Err(Error::Other(format!(
            "vendor-checksum: '{key}' enthaelt keine files"
        )));
    }
    for (rel, want) in entries {
        let path: String = format!("{dir}/{rel}");
        let data = match project.get(&path) {
            Some(b) => b,
            None => {
                return Err(Error::Other(format!(
                    "vendor-checksum: '{path}' fehlt (in '{key}')"
                )))
            }
        };
        let got: String = sha256::hex(data);
        if !got.eq_ignore_ascii_case(&want) {
            return Err(Error::Other(format!(
                "vendor-checksum: '{path}' stimmt nicht (erwartet {want}, erhalten {got})"
            )));
        }
    }
    let pkg_name: String = if d.package.is_empty() {
        d.name.clone()
    } else {
        d.package.clone()
    };
    let locks: Vec<LockPkg> = lock_packages(project)?;
    let mut li: usize = 0;
    while li < locks.len() {
        if locks[li].name == pkg_name {
            if let Some(vv) = vendor_package_version(project, dir) {
                if !locks[li].version.is_empty() && vv != locks[li].version {
                    return Err(Error::Other(format!(
                        "lockfile: '{pkg_name}' version {vv} != Cargo.lock {} (in '{dir}')",
                        locks[li].version
                    )));
                }
            }
            if !locks[li].checksum.is_empty() {
                if let Some(vc) = vendor_package_checksum(project, dir) {
                    if !vc.eq_ignore_ascii_case(&locks[li].checksum) {
                        return Err(Error::Other(format!(
                            "lockfile: '{pkg_name}' checksum {} != Cargo.lock {} (in '{dir}')",
                            vc, locks[li].checksum
                        )));
                    }
                }
            }
            break;
        }
        li += 1;
    }
    Ok(())
}

fn vendor_candidate(
    project: &Project,
    dir: &str,
    d: &DepInfo,
    out: &mut Vec<String>,
) -> Result<bool> {
    if project.contains_key(&format!("{dir}/Cargo.toml")) {
        verify_vendor_dir(project, dir, d)?;
        out.push(dir.to_string());
        return Ok(true);
    }
    Ok(false)
}

fn dep_dir_candidates(
    project: &Project,
    dir: &str,
    d: &DepInfo,
    vendor_dirs: &Vec<String>,
) -> Result<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    if !d.path.is_empty() {
        out.push(join_rel(dir, &d.path)?);
        return Ok(out);
    }
    let dep_name: &str = if d.package.is_empty() {
        &d.name
    } else {
        &d.package
    };
    let mut vi: usize = 0;
    while vi < vendor_dirs.len() {
        let cand: String = join_dir(&vendor_dirs[vi], dep_name);
        vi += 1;
        if vendor_candidate(project, &cand, d, &mut out)? {
            return Ok(out);
        }
    }
    let root_vendor: String = join_dir("vendor", dep_name);
    if vendor_candidate(project, &root_vendor, d, &mut out)? {
        return Ok(out);
    }
    if !dir.is_empty() {
        let local: String = join_dir(&join_dir(dir, "vendor"), dep_name);
        if vendor_candidate(project, &local, d, &mut out)? {
            return Ok(out);
        }
    }
    Ok(out)
}

fn join_rel(base: &str, rel: &str) -> Result<String> {
    let mut parts: Vec<&str> = Vec::new();
    for c in base.split('/') {
        if !c.is_empty() && c != "." {
            parts.push(c);
        }
    }
    for c in rel.split('/') {
        if c.is_empty() || c == "." {
            continue;
        }
        if c == ".." {
            if parts.pop().is_none() {
                return Err(Error::Other(format!(
                    "wasmrustwasm-backend: pfad verlässt projektwurzel: {rel}"
                )));
            }
            continue;
        }
        parts.push(c);
    }
    Ok(parts.join("/"))
}

fn join_dir(base: &str, name: &str) -> String {
    if base.is_empty() {
        name.to_string()
    } else {
        format!("{base}/{name}")
    }
}

#[derive(Clone)]
struct ModDecl {
    name: String,
    path_attr: String,
    claim_path: String,
}

#[derive(Clone)]
struct ModFile {
    path: String,
    module: String,
    crate_module: String,
}

fn path_attr_value(t: &str) -> String {
    let q = match t.find('"') {
        Some(i) => i,
        None => return String::new(),
    };
    let rest = &t[q + 1..];
    let e = match rest.find('"') {
        Some(i) => i,
        None => return String::new(),
    };
    rest[..e].to_string()
}

fn strip_path_attrs(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut i: usize = 0;
    while i < b.len() {
        if b[i] == b'"' {
            out.push('"');
            i += 1;
            while i < b.len() {
                let c = b[i];
                out.push(c as char);
                i += 1;
                if c == b'\\' && i < b.len() {
                    out.push(b[i] as char);
                    i += 1;
                    continue;
                }
                if c == b'"' {
                    break;
                }
            }
            continue;
        }
        if b[i] == b'\'' {
            if i + 1 < b.len() && b[i + 1] == b'\\' {
                out.push('\'');
                out.push('\\');
                i += 2;
                while i < b.len() {
                    let c = b[i];
                    out.push(c as char);
                    i += 1;
                    if c == b'\'' {
                        break;
                    }
                }
                continue;
            }
            if i + 2 < b.len() && b[i + 2] == b'\'' {
                out.push(b[i] as char);
                out.push(b[i + 1] as char);
                out.push(b[i + 2] as char);
                i += 3;
                continue;
            }
            out.push('\'');
            i += 1;
            continue;
        }
        if b[i] == b'/' && i + 1 < b.len() && b[i + 1] == b'/' {
            while i < b.len() && b[i] != b'\n' {
                out.push(b[i] as char);
                i += 1;
            }
            continue;
        }
        if b[i] == b'/' && i + 1 < b.len() && b[i + 1] == b'*' {
            out.push('/');
            out.push('*');
            i += 2;
            while i < b.len() {
                if b[i] == b'*' && i + 1 < b.len() && b[i + 1] == b'/' {
                    out.push('*');
                    out.push('/');
                    i += 2;
                    break;
                }
                out.push(b[i] as char);
                i += 1;
            }
            continue;
        }
        if b[i] == b'#' {
            let mut strip_here: bool = false;
            let mut attr_len: usize = 0;
            if text[i..].starts_with("#[path") {
                if let Some(e) = attr_end(&text[i..]) {
                    strip_here = true;
                    attr_len = e;
                }
            } else if text[i..].starts_with("#[cfg_attr") {
                if let Some(e) = attr_end(&text[i..]) {
                    let at: &str = &text[i..i + e];
                    if path_value_in(at).is_some() {
                        strip_here = true;
                        attr_len = e;
                    }
                }
            }
            if strip_here {
                let k: usize = i + attr_len;
                while i < k && i < b.len() {
                    if b[i] == b'\n' {
                        out.push('\n');
                    } else {
                        out.push(' ');
                    }
                    i += 1;
                }
                continue;
            }
        }
        out.push(b[i] as char);
        i += 1;
    }
    out
}

fn mod_name_ok(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn cfg_top_split(s: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur: String = String::new();
    let mut depth: i32 = 0;
    let mut in_str: bool = false;
    for c in s.chars() {
        if in_str {
            cur.push(c);
            if c == '"' {
                in_str = false;
            }
            continue;
        }
        if c == '"' {
            in_str = true;
            cur.push(c);
            continue;
        }
        if c == '(' {
            depth += 1;
            cur.push(c);
            continue;
        }
        if c == ')' {
            depth -= 1;
            cur.push(c);
            continue;
        }
        if c == ',' && depth == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
            continue;
        }
        cur.push(c);
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}

fn quoted_in(s: &str) -> Option<String> {
    let q = s.find('"')?;
    let rest = &s[q + 1..];
    let e = rest.find('"')?;
    Some(rest[..e].to_string())
}

fn cfg_feature_eval(pred: &str, active: &Vec<String>) -> Result<bool> {
    let p = pred.trim();
    if let Some(rest) = p.strip_prefix("not(") {
        if let Some(inner) = rest.strip_suffix(')') {
            return Ok(!cfg_feature_eval(inner, active)?);
        }
    }
    if let Some(rest) = p.strip_prefix("all(") {
        if let Some(inner) = rest.strip_suffix(')') {
            for part in cfg_top_split(inner) {
                if !cfg_feature_eval(&part, active)? {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
    }
    if let Some(rest) = p.strip_prefix("any(") {
        if let Some(inner) = rest.strip_suffix(')') {
            for part in cfg_top_split(inner) {
                if cfg_feature_eval(&part, active)? {
                    return Ok(true);
                }
            }
            return Ok(false);
        }
    }
    if p == "test" {
        return Ok(false);
    }
    if let Some(rest) = p.strip_prefix("feature") {
        let r = rest.trim_start();
        if let Some(r2) = r.strip_prefix('=') {
            if let Some(nm) = quoted_in(r2) {
                return Ok(active.iter().any(|a| a == &nm));
            }
        }
    }
    Err(Error::Other(format!(
        "wasmrustwasm-backend: cfg-prädikat '{p}' auf modul-attributen nicht unterstützt (nur feature/not/all/any/test)"
    )))
}

fn attr_end(t: &str) -> Option<usize> {
    let b = t.as_bytes();
    let mut i: usize = 0;
    let mut in_str: bool = false;
    while i < b.len() {
        let c = b[i];
        if in_str {
            if c == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if c == b'"' {
            in_str = true;
            i += 1;
            continue;
        }
        if c == b']' {
            return Some(i + 1);
        }
        i += 1;
    }
    None
}

fn cfg_attr_parts(t: &str) -> Result<(String, String)> {
    let open = match t.find('(') {
        Some(i) => i,
        None => {
            return Err(Error::Other(String::from(
                "wasmrustwasm-backend: cfg_attr ohne '('",
            )));
        }
    };
    let b = t.as_bytes();
    let mut depth: i32 = 1;
    let mut i: usize = open + 1;
    let mut in_str: bool = false;
    while i < b.len() {
        let c = b[i];
        if in_str {
            if c == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if c == b'"' {
            in_str = true;
            i += 1;
            continue;
        }
        if c == b'(' {
            depth += 1;
        } else if c == b')' {
            depth -= 1;
            if depth == 0 {
                break;
            }
        }
        i += 1;
    }
    if depth != 0 {
        return Err(Error::Other(String::from(
            "wasmrustwasm-backend: cfg_attr ohne schließende ')'",
        )));
    }
    let body: &str = &t[open + 1..i];
    let parts: Vec<String> = cfg_top_split(body);
    if parts.is_empty() {
        return Err(Error::Other(String::from(
            "wasmrustwasm-backend: cfg_attr ohne prädikat",
        )));
    }
    let pred: String = parts[0].clone();
    let mut inner: String = String::new();
    let mut k: usize = 1;
    while k < parts.len() {
        if k > 1 {
            inner.push(',');
        }
        inner.push_str(&parts[k]);
        k += 1;
    }
    Ok((pred, inner))
}

fn path_value_in(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut i: usize = 0;
    let mut in_str: bool = false;
    while i < b.len() {
        let c = b[i];
        if in_str {
            if c == b'"' {
                in_str = false;
            }
            i += 1;
            continue;
        }
        if c == b'"' {
            in_str = true;
            i += 1;
            continue;
        }
        if c == b'p' && s[i..].starts_with("path") {
            let mut j: usize = i + 4;
            while j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
                j += 1;
            }
            if j < b.len() && b[j] == b'=' {
                j += 1;
                while j < b.len() && (b[j] == b' ' || b[j] == b'\t') {
                    j += 1;
                }
                if j < b.len() && b[j] == b'"' {
                    return quoted_in(&s[j..]);
                }
            }
        }
        i += 1;
    }
    None
}

fn mod_decls(text: &str, active: &Vec<String>) -> Result<Vec<ModDecl>> {
    let mut out: Vec<ModDecl> = Vec::new();
    let mut pending: String = String::new();
    let mut claim_pending: String = String::new();
    for line in text.lines() {
        let mut t: &str = line.trim();
        let mut attr_line: bool = false;
        let mut cfg_no_path: bool = false;
        if t.starts_with("#[path") {
            attr_line = true;
            let val = path_attr_value(t);
            claim_pending = val.clone();
            match attr_end(t) {
                Some(e) => {
                    t = t[e..].trim();
                    pending = val;
                }
                None => {
                    pending = val;
                    continue;
                }
            }
        } else if t.starts_with("#[cfg_attr") {
            attr_line = true;
            let (pred, inner) = cfg_attr_parts(t)?;
            let keep: bool = cfg_feature_eval(&pred, active)?;
            match path_value_in(&inner) {
                Some(pv) => {
                    claim_pending = pv.clone();
                    if keep {
                        pending = pv;
                    } else {
                        pending = String::new();
                    }
                }
                None => {
                    cfg_no_path = true;
                }
            }
            match attr_end(t) {
                Some(e) => {
                    t = t[e..].trim();
                }
                None => {
                    continue;
                }
            }
        } else if t.starts_with("#[") {
            continue;
        } else if t.is_empty() || t.starts_with("//") {
            continue;
        }
        if attr_line && t.is_empty() {
            continue;
        }
        if t.starts_with("pub(") {
            match t.find(") ") {
                Some(e) => {
                    t = &t[e + 2..];
                }
                None => {
                    continue;
                }
            }
        } else if t.starts_with("pub ") {
            t = &t[4..];
        }
        if !t.starts_with("mod ") {
            if !attr_line || !cfg_no_path {
                pending.clear();
            }
            continue;
        }
        let rest = t[4..].trim();
        if !rest.ends_with(';') {
            pending.clear();
            continue;
        }
        let name = rest[..rest.len() - 1].trim();
        if mod_name_ok(name) {
            out.push(ModDecl {
                name: name.to_string(),
                path_attr: pending.clone(),
                claim_path: claim_pending.clone(),
            });
        }
        pending.clear();
        claim_pending.clear();
    }
    Ok(out)
}

fn file_dir(path: &str) -> String {
    match path.rfind('/') {
        Some(i) => path[..i].to_string(),
        None => String::new(),
    }
}

fn module_base(path: &str) -> String {
    if path.ends_with("/mod.rs") {
        return path[..path.len() - "/mod.rs".len()].to_string();
    }
    let cut = match path.rfind('/') {
        Some(i) => i,
        None => 0,
    };
    let parent = &path[..cut];
    let file = &path[cut + 1..];
    let stem = match file.strip_suffix(".rs") {
        Some(v) => v,
        None => file,
    };
    if stem == "lib" || stem == "main" {
        return parent.to_string();
    }
    if parent.is_empty() {
        stem.to_string()
    } else {
        format!("{parent}/{stem}")
    }
}

fn visit_module(
    path: &str,
    module: &str,
    base: &str,
    crate_module: &str,
    project: &Project,
    seen: &mut BTreeSet<String>,
    order: &mut Vec<ModFile>,
    active: &Vec<String>,
    claimed: &mut BTreeSet<String>,
) -> Result<()> {
    if !project.contains_key(path) || seen.contains(path) {
        return Ok(());
    }
    seen.insert(path.to_string());
    order.push(ModFile {
        path: path.to_string(),
        module: module.to_string(),
        crate_module: crate_module.to_string(),
    });
    let text = match std::str::from_utf8(&project[path]) {
        Ok(t) => t,
        Err(_) => return Ok(()),
    };
    let dir = file_dir(path);
    for d in mod_decls(text, active)? {
        let mut child: String = d.name.clone();
        if !module.is_empty() {
            child = format!("{module}::{}", d.name);
        }
        let cb: String = format!("{base}/{}", d.name);
        let cand_rs: String = format!("{cb}.rs");
        let cand_mod: String = format!("{cb}/mod.rs");
        claimed.insert(cand_rs.clone());
        claimed.insert(cand_mod.clone());
        if !d.claim_path.is_empty() {
            if let Ok(cp) = join_rel(&dir, &d.claim_path) {
                claimed.insert(cp);
            }
        }
        if !d.path_attr.is_empty() {
            if let Ok(joined) = join_rel(&dir, &d.path_attr) {
                claimed.insert(joined.clone());
                let b2: String = file_dir(&joined);
                visit_module(
                    &joined,
                    &child,
                    &b2,
                    crate_module,
                    project,
                    seen,
                    order,
                    active,
                    claimed,
                )?;
            }
            continue;
        }
        visit_module(
            &cand_rs,
            &child,
            &cb,
            crate_module,
            project,
            seen,
            order,
            active,
            claimed,
        )?;
        visit_module(
            &cand_mod,
            &child,
            &cb,
            crate_module,
            project,
            seen,
            order,
            active,
            claimed,
        )?;
    }
    Ok(())
}

fn crate_source(
    project: &Project,
    dir: &str,
    crate_module: &str,
    stack: &mut Vec<String>,
    seen: &mut BTreeSet<String>,
    order: &mut Vec<ModFile>,
    wanted: &Vec<String>,
    all_feats: &mut Vec<String>,
    vendor_dirs: &Vec<String>,
) -> Result<()> {
    if stack.iter().any(|d| d == dir) {
        return Err(Error::Other(format!(
            "wasmrustwasm-backend: zyklische pfad-abhängigkeit bei '{dir}'"
        )));
    }
    let manifest_path = join_dir(dir, "Cargo.toml");
    let text = match project.get(&manifest_path) {
        Some(bytes) => std::str::from_utf8(bytes)
            .map_err(|e| {
                Error::Other(format!(
                    "wasmrustwasm-backend: {manifest_path} ist kein utf-8: {e}"
                ))
            })?
            .to_string(),
        None => String::new(),
    };
    stack.push(dir.to_string());
    let info = manifest_info(&text);
    validate_features(&info, &manifest_path)?;
    let active: Vec<String> = features_active(&info, wanted);
    for nm in active.iter() {
        if nm != "default" {
            push_unique(all_feats, crate_feat(crate_module, nm));
        }
    }
    let mut di: usize = 0;
    while di < info.deps.len() {
        let d: DepInfo = info.deps[di].clone();
        di += 1;
        if !dep_is_active(&info, &d, &active) {
            continue;
        }
        let cands: Vec<String> = dep_dir_candidates(project, dir, &d, vendor_dirs)?;
        if cands.is_empty() {
            continue;
        }
        let dep_dir: String = cands[0].clone();
        let dep_manifest: String = join_dir(&dep_dir, "Cargo.toml");
        let dep_text: String = project
            .get(&dep_manifest)
            .map(|b| String::from_utf8_lossy(b).to_string())
            .unwrap_or_default();
        let dep_info: ManifestInfo = manifest_info(&dep_text);
        let expected_name: &str = if d.package.is_empty() {
            &d.name
        } else {
            &d.package
        };
        if !dep_info.package_name.is_empty() && dep_info.package_name != expected_name {
            return Err(Error::Other(format!(
                "wasmrustwasm-backend: abhängigkeit '{}': package.name '{}' passt nicht zu '{}' (package = \"{}\" angeben)",
                d.name, dep_info.package_name, expected_name, dep_info.package_name
            )));
        }
        let dep_lib_name: String = if dep_info.lib_path.is_empty() {
            String::from("src/lib.rs")
        } else {
            dep_info.lib_path.clone()
        };
        let lib_path: String = join_dir(&dep_dir, &dep_lib_name);
        if !project.contains_key(&lib_path) {
            return Err(Error::Other(format!(
                "wasmrustwasm-backend: {dep_dir}: {dep_lib_name} fehlt (abhängigkeit '{}')",
                d.name
            )));
        }
        let mut dwanted: Vec<String> = d.features.clone();
        for f in dep_feature_extras(&info, &active, &d.name).iter() {
            push_unique(&mut dwanted, f.clone());
        }
        if !d.no_default {
            dwanted.push(String::from("default"));
        }
        let dep_module: String = crate_module_name(&d.name);
        crate_source(
            project,
            &dep_dir,
            &dep_module,
            stack,
            seen,
            order,
            &dwanted,
            all_feats,
            vendor_dirs,
        )?;
    }
    let mut claimed: BTreeSet<String> = BTreeSet::new();
    let lib_name: String = if info.lib_path.is_empty() {
        String::from("src/lib.rs")
    } else {
        info.lib_path.clone()
    };
    let bin_name: String = if info.bin_path.is_empty() {
        String::from("src/main.rs")
    } else {
        info.bin_path.clone()
    };
    let lib = join_dir(dir, &lib_name);
    let main_rs = join_dir(dir, &bin_name);
    if project.contains_key(&lib) {
        visit_module(
            &lib,
            crate_module,
            &module_base(&lib),
            crate_module,
            project,
            seen,
            order,
            &active,
            &mut claimed,
        )?;
    } else if project.contains_key(&main_rs) {
        visit_module(
            &main_rs,
            crate_module,
            &module_base(&main_rs),
            crate_module,
            project,
            seen,
            order,
            &active,
            &mut claimed,
        )?;
    } else if dir.is_empty() {
        return Err(Error::Other(format!(
            "wasmrustwasm-backend: weder {lib_name} noch {bin_name} vorhanden"
        )));
    } else {
        return Err(Error::Other(format!(
            "wasmrustwasm-backend: {dir}: weder {lib_name} noch {bin_name} vorhanden"
        )));
    }
    stack.pop();
    Ok(())
}

pub fn project_source_opts(project: &Project, extra: &Vec<String>) -> Result<String> {
    project_source_opts_profile(project, extra, true)
}

pub fn project_source_opts_profile(
    project: &Project,
    extra: &Vec<String>,
    release: bool,
) -> Result<String> {
    let root_manifest = match project.get("Cargo.toml") {
        Some(b) => String::from_utf8_lossy(b).to_string(),
        None => String::new(),
    };
    let root_info = manifest_info(&root_manifest);
    let root_lib_name: String = if root_info.lib_path.is_empty() {
        String::from("src/lib.rs")
    } else {
        root_info.lib_path.clone()
    };
    let root_bin_name: String = if root_info.bin_path.is_empty() {
        String::from("src/main.rs")
    } else {
        root_info.bin_path.clone()
    };
    let root_lib: String = join_dir("", &root_lib_name);
    let root_bin: String = join_dir("", &root_bin_name);
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut order: Vec<ModFile> = Vec::new();
    let mut stack: Vec<String> = Vec::new();
    let mut all_feats: Vec<String> = Vec::new();
    let vendor_dirs: Vec<String> = config_vendor_dirs(project);
    let mut root_wanted: Vec<String> = vec![String::from("default")];
    for e in extra.iter() {
        root_wanted.push(e.clone());
    }
    if root_info.members.is_empty() && root_info.default_members.is_empty() {
        crate_source(
            project,
            "",
            "",
            &mut stack,
            &mut seen,
            &mut order,
            &root_wanted,
            &mut all_feats,
            &vendor_dirs,
        )?;
    } else {
        let mut want_members: Vec<String> = root_info.members.clone();
        if !root_info.default_members.is_empty() {
            want_members = root_info.default_members.clone();
        }
        let member_list: Vec<String> = expand_members(project, &want_members);
        for m in member_list.iter() {
            let dir = join_rel("", m)?;
            let mmanifest = join_dir(&dir, "Cargo.toml");
            let minfo = project
                .get(&mmanifest)
                .map(|b| manifest_info(&String::from_utf8_lossy(b)))
                .unwrap_or_default();
            let mname: String = crate_module_name(if minfo.package_name.is_empty() {
                dir.rsplit('/').next().unwrap_or(&dir)
            } else {
                &minfo.package_name
            });
            crate_source(
                project,
                &dir,
                &mname,
                &mut stack,
                &mut seen,
                &mut order,
                &root_wanted,
                &mut all_feats,
                &vendor_dirs,
            )?;
        }
        if project.contains_key(&root_lib) || project.contains_key(&root_bin) {
            crate_source(
                project,
                "",
                "",
                &mut stack,
                &mut seen,
                &mut order,
                &root_wanted,
                &mut all_feats,
                &vendor_dirs,
            )?;
        }
    }
    if order.is_empty() {
        return Err(Error::Other(
            "wasmrustwasm-backend: keine .rs-dateien unter src/ gefunden".into(),
        ));
    }
    let mut inc_names: Vec<String> = Vec::new();
    let mut inc_datas: Vec<u8> = Vec::new();
    let mut inc_offs: Vec<u32> = Vec::new();
    let mut inc_lens: Vec<u32> = Vec::new();
    for (k, v) in project.iter() {
        inc_names.push(k.clone());
        inc_offs.push(inc_datas.len() as u32);
        inc_lens.push(v.len() as u32);
        for b in v.iter() {
            inc_datas.push(*b);
        }
    }
    let incs: compiler::IncFiles = compiler::IncFiles {
        names: inc_names,
        datas: inc_datas,
        offs: inc_offs,
        lens: inc_lens,
    };
    let mut src = String::new();
    let feats: Vec<String> = all_feats.clone();
    if !feats.is_empty() {
        src.push_str("#[features(\"");
        let mut fi: usize = 0;
        while fi < feats.len() {
            if fi > 0 {
                src.push_str("\",\"");
            }
            src.push_str(&feats[fi]);
            fi += 1;
        }
        src.push_str("\")]\n");
    }
    if backend::profile_debug_assertions(&root_manifest, release)
        .map_err(|e| Error::Other(format!("wasmrustwasm-backend: {e}")))?
    {
        src.push_str("#[profile(debug_assertions)]\n");
    }
    let mut file_no: u32 = 0;
    for mf in order.iter() {
        let path: String = mf.path.clone();
        let mstem: String = mf.module.clone();
        let bytes = &project[path.as_str()];
        let text = std::str::from_utf8(bytes).map_err(|e| {
            Error::Other(format!("wasmrustwasm-backend: {path} ist kein utf-8: {e}"))
        })?;
        let mut bdir: String = String::new();
        if let Some(ci) = path.rfind('/') {
            bdir = path[..ci].to_string();
        }
        let tag: String = format!("{file_no}");
        let expanded: String = compiler::expand_includes(text, &bdir, &incs, &tag)
            .map_err(|m| Error::Other(format!("wasmrustwasm-backend: {path}: {m}")))?;
        let text: &str = expanded.as_str();
        let clean: String = rewrite_cfg_features(&strip_path_attrs(text), &mf.crate_module);
        file_no += 1;
        src.push_str(&format!("use \"{mstem}\";\n"));
        src.push_str(&clean);
        src.push('\n');
    }
    if order.iter().all(|mf| mf.path != root_lib)
        && order.iter().any(|mf| mf.path == root_bin)
    {
        src.push_str("\n#[no_mangle]\npub extern \"C\" fn __main_entry() {\n    main();\n}\n");
    }
    Ok(src)
}

pub fn project_source(project: &Project) -> Result<String> {
    project_source_opts(project, &Vec::new())
}

pub fn compile_project_opts(project: &Project, extra: &Vec<String>) -> Result<Vec<u8>> {
    compile_project_opts_profile(project, extra, true)
}

pub fn compile_project_opts_profile(
    project: &Project,
    extra: &Vec<String>,
    release: bool,
) -> Result<Vec<u8>> {
    let src = project_source_opts_profile(project, extra, release)?;
    compiler::compile(&src).map_err(|e| Error::Compiler {
        msg: e.msg,
        line: e.line,
        col: e.col,
        phase: compiler::phase_name(e.phase).to_string(),
        len: e.len,
    })
}

pub fn compile_project(project: &Project) -> Result<Vec<u8>> {
    compile_project_opts(project, &Vec::new())
}

impl CompileBackend for CompilerBackend {
    fn build(&self, project: &Project, opts: &BuildOptions) -> Result<CompileOutput> {
        if opts.glue_mode != GlueMode::Minimal {
            return Err(Error::Other(
                "wasmrustwasm-backend: glue mode nicht unterstütz in v0 (nur minimal)".into(),
            ));
        }
        let wasm = compile_project_opts_profile(project, &opts.features, opts.release)?;
        let out = gluegen::glue(&wasm, opts, None)?;
        Ok(out)
    }
}
