use crate::ast::{
    Arm, BinOp, ConstDecl, EnumDecl, Expr, FuncDecl, MArm, MatchCallArm, MatchPat, OptTy, Param,
    PayloadTy, AstProgram, NO_EXPR, Stmt, StructDecl, StaticMutDecl, Ty, TypeVis, UnOp, opt_from,
    parse_type_name, ImportDecl,
};
use crate::lexer::{Kw, LexError, LexOut, Punct, Tok, TokPos, lex_with_flag};

fn suffix_ty(o: OptTy) -> Ty {
    match opt_from(o) {
        Some(t) => t,
        None => Ty::Unit,
    }
}

#[derive(Debug)]
pub struct ParseError {
    pub msg: String,
    pub line: usize,
    pub col: usize,
}

fn split_block_tail(b: &mut Vec<Stmt>, out: &mut Expr) -> bool {
    let mut found: bool = false;
    let n: usize = b.len();
    if n > 0 {
        let s: Stmt = b[n - 1].clone();
        match s {
            Stmt::Tail { expr: e } => {
                *out = *e;
                found = true;
                drop_last(b);
            }
            _ => {}
        }
    }
    found
}

fn take_arm_tail(b: &mut Vec<Stmt>, val: &mut Option<Expr>) {
    if b.is_empty() {
        return;
    }
    let last = b[b.len() - 1].clone();
    if let Stmt::Tail { expr } = last {
        *val = Some(*expr);
        drop_last(b);
    }
}

fn inspect_wrap_true(ob: Expr) -> Expr {
    let mut stmts: Vec<Stmt> = Vec::new();
    if let Expr::Block { body: bs } = &ob {
        stmts = bs.clone();
    } else {
        stmts.push(Stmt::Expr { expr: Box::new(ob) });
    }
    if stmts.len() > 0 {
        let mut te: Expr = Expr::Unreachable;
        let has_t: bool = split_last_tail(&stmts, &mut te);
        if has_t {
            stmts.truncate(stmts.len() - 1);
            stmts.push(Stmt::Expr { expr: Box::new(te) });
        }
    }
    stmts.push(Stmt::Tail { expr: Box::new(Expr::BoolLit(true)) });
    Expr::Block { body: stmts }
}

fn drop_last(b: &mut Vec<Stmt>) {
    let n: usize = b.len();
    if n == 0 {
        return;
    }
    let mut nb: Vec<Stmt> = Vec::new();
    let mut i: usize = 0;
    while i + 1 < n {
        nb.push(b[i].clone());
        i += 1;
    }
    *b = nb;
}

fn split_last_tail(b: &Vec<Stmt>, out: &mut Expr) -> bool {
    let n: usize = b.len();
    if n == 0 {
        return false;
    }
    let s: Stmt = b[n - 1].clone();
    if let Stmt::Tail { expr: e } = s {
        *out = *e;
        return true;
    }
    false
}

fn block_diverges(b: &mut Vec<Stmt>) -> bool {
    let mut out: bool = false;
    let n: usize = b.len();
    if n > 0 {
        let s: Stmt = b[n - 1].clone();
        match s {
            Stmt::Return { .. } => {
                out = true;
            }
            Stmt::Break => {
                out = true;
            }
            Stmt::Continue => {
                out = true;
            }
            _ => {}
        }
    }
    out
}

fn opt_expr(has: bool, e: Expr) -> Option<Expr> {
    if has {
        return Some(e);
    }
    None
}

fn mk_match_arm(
    variant: String,
    binds: Vec<String>,
    body: Vec<Stmt>,
    val: Option<Expr>,
) -> MArm {
    MArm {
        at_bind: String::new(),
        variant,
        inner: None,
        binds,
        guard: None,
        body,
        val,
    }
}

fn one_marm(v: MArm) -> Vec<MArm> {
    let mut out: Vec<MArm> = Vec::new();
    out.push(v);
    out
}

fn one_mcall(v: MatchCallArm) -> Vec<MatchCallArm> {
    let mut out: Vec<MatchCallArm> = Vec::new();
    out.push(v);
    out
}

fn prim_const_lit(
    prim: &str,
    name: &str,
    num: &mut i64,
    fnum: &mut f64,
    ty: &mut Ty,
    is_f: &mut bool,
    has: &mut bool,
) {
    *has = false;
    *is_f = false;
    *ty = Ty::Unit;
    *num = 0;
    *fnum = 0.0;
    if prim == "i32" {
        if name == "MAX" {
            *num = 2147483647;
            *ty = Ty::I32;
            *has = true;
        } else if name == "MIN" {
            *num = -2147483648;
            *ty = Ty::I32;
            *has = true;
        }
        return;
    }
    if prim == "i64" {
        if name == "MAX" {
            *num = 9223372036854775807;
            *ty = Ty::I64;
            *has = true;
        } else if name == "MIN" {
            *num = -9223372036854775807 - 1;
            *ty = Ty::I64;
            *has = true;
        }
        return;
    }
    if prim == "f32" || prim == "f64" {
        let is32: bool = prim == "f32";
        *ty = Ty::F64;
        if is32 {
            *ty = Ty::F32;
        }
        *is_f = true;
        if name == "MAX" {
            *fnum = 1.7976931348623157e308;
            if is32 {
                *fnum = 3.4028234663852886e38;
            }
            *has = true;
        } else if name == "MIN" {
            *fnum = -1.7976931348623157e308;
            if is32 {
                *fnum = -3.4028234663852886e38;
            }
            *has = true;
        } else if name == "EPSILON" {
            *fnum = 2.220446049250313e-16;
            if is32 {
                *fnum = 1.1920928955078125e-7;
            }
            *has = true;
        } else if name == "MIN_POSITIVE" {
            *fnum = 2.2250738585072014e-308;
            if is32 {
                *fnum = 1.1754943508222875e-38;
            }
            *has = true;
        }
    }
}

fn one_stmt_vec(v: Stmt) -> Vec<Stmt> {
    let mut out: Vec<Stmt> = Vec::new();
    out.push(v);
    out
}

fn two_arm_match(
    scrutinee: String,
    field: Option<String>,
    then_arm: Arm,
    else_arm: Arm,
) -> Stmt {
    let mut arms: Vec<Arm> = Vec::new();
    arms.push(then_arm);
    arms.push(else_arm);
    Stmt::Match {
        scrutinee,
        field,
        arms,
    }
}

fn mk_iflet_match(
    scrutinee: String,
    field: Option<String>,
    vname: String,
    binds: Vec<String>,
    inner: Vec<Stmt>,
    else_body: Vec<Stmt>,
) -> Stmt {
    two_arm_match(
        scrutinee,
        field,
        Arm {
            at_bind: String::new(),
            variant: Some(vname),
            inner: None,
            guard: None,
            binds,
            body: inner,
        },
        Arm {
            at_bind: String::new(),
            variant: None,
            inner: None,
            guard: None,
            binds: Vec::new(),
            body: else_body,
        },
    )
}

fn mk_match_e(
    scrutinee: String,
    field: Option<String>,
    arm: MArm,
    wild: MArm,
) -> Expr {
    let mut arms_v: Vec<MArm> = Vec::new();
    arms_v.push(arm);
    Expr::MatchE {
        scrutinee,
        field,
        arms: arms_v,
        wild: one_marm(wild),
    }
}

fn feat_quoted(t: &String) -> String {
    let b = t.as_bytes();
    let mut out: String = String::new();
    let mut inq: bool = false;
    let mut i: usize = 0;
    while i < b.len() {
        if b[i] == 34 {
            inq = !inq;
        } else if inq {
            out.push(b[i] as char);
        }
        i += 1;
    }
    out
}

fn feat_has(feats: &Vec<String>, nm: &String) -> bool {
    let mut i: usize = 0;
    while i < feats.len() {
        if feats[i] == *nm {
            return true;
        }
        i += 1;
    }
    false
}

fn parse_features_attr(t: &String) -> Vec<String> {
    let b = t.as_bytes();
    let mut out: Vec<String> = Vec::new();
    let mut cur: String = String::new();
    let mut inq: bool = false;
    let mut i: usize = 0;
    while i < b.len() {
        if b[i] == 34 {
            if inq {
                let seg: String = cur.clone();
                let mut st: usize = 0;
                let sb = seg.as_bytes();
                let mut j: usize = 0;
                while j <= sb.len() {
                    if j == sb.len() || sb[j] == b',' {
                        let one: String = seg[st..j].trim().to_string();
                        if !one.is_empty() {
                            out.push(one);
                        }
                        st = j + 1;
                    }
                    j += 1;
                }
                cur = String::new();
            }
            inq = !inq;
        } else if inq {
            cur.push(b[i] as char);
        }
        i += 1;
    }
    out
}

fn c_size_align_name(nm: &str) -> (u8, u8) {
    if nm == "u8" || nm == "i8" {
        return (1, 1);
    }
    if nm == "u16" || nm == "i16" {
        return (2, 2);
    }
    if nm == "i32"
        || nm == "u32"
        || nm == "f32"
        || nm == "bool"
        || nm == "char"
        || nm == "usize"
        || nm == "isize"
        || nm == "str"
    {
        return (4, 4);
    }
    if nm == "i64" || nm == "u64" || nm == "f64" {
        return (8, 8);
    }
    (0, 0)
}

fn link_import_module(attr: &String) -> String {
    let b = attr.as_bytes();
    let mut start: usize = 0;
    let key: &str = "wasm_import_module";
    let kb = key.as_bytes();
    let mut i: usize = 0;
    while i + kb.len() <= b.len() {
        let mut eq: bool = true;
        let mut j: usize = 0;
        while j < kb.len() {
            if b[i + j] != kb[j] {
                eq = false;
            }
            j += 1;
        }
        if eq {
            start = i + kb.len();
        }
        i += 1;
    }
    let mut q: usize = start;
    while q < b.len() {
        if b[q] == b'"' {
            let mut j: usize = q + 1;
            let mut out: String = String::new();
            while j < b.len() && b[j] != b'"' {
                out.push(b[j] as char);
                j += 1;
            }
            return out;
        }
        q += 1;
    }
    String::new()
}

fn validate_repr_attr(attr: &String, nfields: usize) -> Result<(), ParseError> {
    if !attr.starts_with("repr(") || !attr.ends_with(")") {
        return Ok(());
    }
    let inner: String = attr[5..attr.len() - 1].to_string();
    let parts: Vec<String> = split_top_commas(&inner);
    let mut has_align: bool = false;
    let mut has_packed: bool = false;
    let mut has_transparent: bool = false;
    for pv in parts.into_iter() {
        let t: String = pv.trim().to_string();
        let mut is_align: bool = t.starts_with("align(") && t.ends_with(")");
        let mut is_packed_n: bool = t.starts_with("packed(") && t.ends_with(")");
        if t == "packed" {
            has_packed = true;
        }
        if t == "transparent" {
            has_transparent = true;
        }
        let mut numtxt: String = String::new();
        if is_align {
            numtxt = t[6..t.len() - 1].to_string();
            has_align = true;
        }
        if is_packed_n {
            numtxt = t[7..t.len() - 1].to_string();
            has_packed = true;
        }
        if is_align || is_packed_n {
            let nb = numtxt.as_bytes();
            let mut v: i64 = 0;
            let mut okn: bool = nb.len() > 0;
            let mut ni: usize = 0;
            while ni < nb.len() {
                if nb[ni] < 48 || nb[ni] > 57 {
                    okn = false;
                } else {
                    v = v * 10 + (nb[ni] - 48) as i64;
                }
                ni += 1;
            }
            if !okn || v <= 0 || (v & (v - 1)) != 0 {
                return Err(ParseError {
                    msg: String::from(
                        "repr(align/packed) muss eine zweierpotenz > 0 sein (E0589)",
                    ),
                    line: 1,
                    col: 1,
                });
            }
            is_align = false;
            is_packed_n = false;
        }
    }
    if has_packed && has_align {
        return Err(ParseError {
            msg: String::from(
                "conflicting packed and align: repr(packed) und repr(align) sind nicht kombinierbar",
            ),
            line: 1,
            col: 1,
        });
    }
    if has_transparent && nfields > 1 {
        return Err(ParseError {
            msg: String::from(
                "repr(transparent) erlaubt hoechstens ein feld (E0690)",
            ),
            line: 1,
            col: 1,
        });
    }
    Ok(())
}

fn attr_ignorable(t: &String) -> bool {
    if t.starts_with("allow(")
        || t.starts_with("warn(")
        || t.starts_with("deny(")
        || t.starts_with("forbid(")
        || t.starts_with("expect(")
    {
        return true;
    }
    if t == "doc" || t.starts_with("doc(") || t.starts_with("doc =") {
        return true;
    }
    if t == "must_use" || t.starts_with("must_use(") {
        return true;
    }
    if t == "inline" || t.starts_with("inline(") {
        return true;
    }
    if t == "cold" || t == "track_caller" || t == "non_exhaustive" {
        return true;
    }
    if t.starts_with("deprecated") {
        return true;
    }
    if t.starts_with("repr(") {
        return true;
    }
    if t == "rustfmt::skip" || t == "rustfmt::skip::macros" {
        return true;
    }
    false
}

fn cfg_item_keep_f(t: String, feats: &Vec<String>) -> bool {
    if t.starts_with("cfg(") && t.ends_with(")") {
        let n: usize = t.len();
        let pred: String = t[4..n - 1].to_string();
        return cfg_pred_keep(&pred, feats);
    }
    cfg_item_keep(t)
}

fn split_top_commas(s: &String) -> Vec<String> {
    let bs = s.as_bytes();
    let mut out: Vec<String> = Vec::new();
    let mut depth: i32 = 0;
    let mut start: usize = 0;
    let mut i: usize = 0;
    while i < bs.len() {
        let c: u8 = bs[i];
        if c == b'(' || c == b'[' || c == b'{' {
            depth += 1;
        } else if c == b')' || c == b']' || c == b'}' {
            depth -= 1;
        } else if c == b',' && depth == 0 {
            out.push(s[start..i].trim().to_string());
            start = i + 1;
        }
        i += 1;
    }
    out.push(s[start..].trim().to_string());
    out
}

fn cfg_pred_keep(pred: &String, feats: &Vec<String>) -> bool {
    let p: String = pred.trim().to_string();
    if p.starts_with("all(") && p.ends_with(")") {
        let n: usize = p.len();
        let inner: String = p[4..n - 1].to_string();
        let parts: Vec<String> = split_top_commas(&inner);
        let mut i: usize = 0;
        while i < parts.len() {
            let sub: String = parts[i].clone();
            if !sub.is_empty() {
                if !cfg_pred_keep(&sub, feats) {
                    return false;
                }
            }
            i += 1;
        }
        return true;
    }
    if p.starts_with("any(") && p.ends_with(")") {
        let n: usize = p.len();
        let inner: String = p[4..n - 1].to_string();
        let parts: Vec<String> = split_top_commas(&inner);
        let mut i: usize = 0;
        while i < parts.len() {
            let sub: String = parts[i].clone();
            if !sub.is_empty() {
                if cfg_pred_keep(&sub, feats) {
                    return true;
                }
            }
            i += 1;
        }
        return false;
    }
    if p.starts_with("not(") && p.ends_with(")") {
        let n: usize = p.len();
        let inner: String = p[4..n - 1].to_string();
        return !cfg_pred_keep(&inner, feats);
    }
    if p == "test" {
        return false;
    }
    if p == "debug_assertions" {
        return feat_has(feats, &String::from("\u{1}debug_assertions"));
    }
    if p == "unix" || p == "windows" {
        return false;
    }
    if p.starts_with("feature") {
        let nm: String = feat_quoted(&p);
        return feat_has(feats, &nm);
    }
    if p.starts_with("target_arch")
        || p.starts_with("target_os")
        || p.starts_with("target_family")
        || p.starts_with("target_pointer_width")
        || p.starts_with("target_endian")
        || p.starts_with("target_vendor")
        || p.starts_with("target_env")
    {
        let kv: String = p.replace(" ", "");
        if kv == "target_arch=\"wasm32\"" {
            return true;
        }
        if kv == "target_os=\"unknown\"" {
            return true;
        }
        if kv == "target_family=\"wasm\"" {
            return true;
        }
        if kv == "target_pointer_width=\"32\"" {
            return true;
        }
        if kv == "target_endian=\"little\"" {
            return true;
        }
        if kv == "target_vendor=\"unknown\"" {
            return true;
        }
        if kv == "target_env=\"\"" {
            return true;
        }
        return false;
    }
    false
}

fn cfg_attr_keep(t: &String, feats: &Vec<String>, out_attr: &mut String) -> bool {
    *out_attr = String::new();
    if !t.starts_with("cfg_attr(") || !t.ends_with(")") {
        return true;
    }
    let n: usize = t.len();
    let inner: String = t[9..n - 1].to_string();
    let bs = inner.as_bytes();
    let mut depth: i32 = 0;
    let mut comma: usize = bs.len();
    let mut i: usize = 0;
    while i < bs.len() {
        let c: u8 = bs[i];
        if c == b'(' || c == b'[' || c == b'{' {
            depth += 1;
        } else if c == b')' || c == b']' || c == b'}' {
            depth -= 1;
        } else if c == b',' && depth == 0 {
            comma = i;
            break;
        }
        i += 1;
    }
    if comma >= bs.len() {
        return true;
    }
    let pred: String = inner[0..comma].trim().to_string();
    let attr: String = inner[comma + 1..].trim().to_string();
    let keep: bool = cfg_pred_keep(&pred, feats);
    if keep {
        *out_attr = attr;
    }
    keep
}

fn attr_effective_keeps(t: &String, feats: &Vec<String>) -> bool {
    if t.starts_with("cfg(") && t.ends_with(")") {
        return cfg_item_keep_f(t.clone(), feats);
    }
    if t.starts_with("cfg_attr(") {
        let mut eff: String = String::new();
        let applied: bool = cfg_attr_keep(t, feats, &mut eff);
        if !applied {
            return true;
        }
        let parts: Vec<String> = split_top_commas(&eff);
        let mut i: usize = 0;
        while i < parts.len() {
            let p: String = parts[i].clone();
            if !p.is_empty() && p.starts_with("cfg(") && p.ends_with(")") {
                if !cfg_item_keep_f(p, feats) {
                    return false;
                }
            }
            i += 1;
        }
        return true;
    }
    true
}

#[derive(Clone)]
struct MacroRule {
    params: Vec<String>,
    pat: Vec<TokPos>,
    body: Vec<TokPos>,
    rep: u32,
    rep_plus: bool,
    rep_param: String,
    frags: Vec<String>,
    rep_frag: String,
    nested: bool,
    n_param: String,
    n_inner_sep: u32,
    n_outer_sep: u32,
    n_body_pre: Vec<TokPos>,
    n_body_inner: Vec<TokPos>,
    n_body_post: Vec<TokPos>,
    n_body_inner_sep: u32,
    n_body_outer_sep: u32,
}

struct MacroSplit {
    flat: Vec<TokPos>,
    off: Vec<u32>,
    argc: usize,
}

#[derive(Clone)]
struct MacroDef {
    name: String,
    rules: Vec<MacroRule>,
}

fn tok_ident(t: &Tok) -> String {
    if let Tok::Ident(s) = t {
        return s.clone();
    }
    String::new()
}

fn tok_is_punct(t: &Tok, p: Punct) -> bool {
    if let Tok::Punct(q) = t {
        return *q == p;
    }
    false
}

fn tok_continues_block_expr(t: &Tok) -> bool {
    if let Tok::Punct(p) = t {
        if *p == Punct::Plus
            || *p == Punct::Minus
            || *p == Punct::Star
            || *p == Punct::Slash
            || *p == Punct::Percent
            || *p == Punct::Eq
            || *p == Punct::Ne
            || *p == Punct::Lt
            || *p == Punct::Gt
            || *p == Punct::Le
            || *p == Punct::Ge
            || *p == Punct::AndAnd
            || *p == Punct::OrOr
            || *p == Punct::Amp
            || *p == Punct::Pipe
            || *p == Punct::Caret
            || *p == Punct::Shl
            || *p == Punct::Shr
            || *p == Punct::Dot
            || *p == Punct::Question
            || *p == Punct::LBracket
            || *p == Punct::LParen
        {
            return true;
        }
        return false;
    }
    if let Tok::Kw(k) = t {
        if *k == Kw::As {
            return true;
        }
    }
    false
}

fn macro_builtin(nm: &String) -> bool {
    crate::lexer::is_builtin_macro(nm)
}

fn macro_def_idx(defs: &Vec<MacroDef>, nm: &String) -> i32 {
    let mut i: usize = 0;
    while i < defs.len() {
        let d: MacroDef = defs[i].clone();
        if d.name == *nm {
            return i as i32;
        }
        i += 1;
    }
    -1
}

struct MacroMatch {
    flat: Vec<TokPos>,
    off: Vec<u32>,
    argc: usize,
}

fn macro_match_rep_rule(rule: &MacroRule, arg_toks: &Vec<TokPos>) -> Option<MacroMatch> {
    if rule.rep == 0 || !rule.params.is_empty() || rule.pat.is_empty() {
        return None;
    }
    let pn: usize = rule.pat.len();
    let mut i0: i32 = -1;
    let mut i: usize = 0;
    while i + 1 < pn {
        let t0: TokPos = rule.pat[i].clone();
        if tok_is_punct(&t0.tok, Punct::Dollar) {
            let t1: TokPos = rule.pat[i + 1].clone();
            if tok_is_punct(&t1.tok, Punct::LParen) {
                i0 = i as i32;
                break;
            }
        }
        i += 1;
    }
    if i0 < 0 {
        return None;
    }
    let pre_end: usize = i0 as usize;
    let mut pi: usize = 0;
    while pi < pre_end {
        let tp: TokPos = rule.pat[pi].clone();
        if tok_is_punct(&tp.tok, Punct::Dollar) {
            return None;
        }
        pi += 1;
    }
    let mut depth: i32 = 1;
    let mut j: usize = pre_end + 2;
    let mut rp: i32 = -1;
    while j < pn {
        let tj: TokPos = rule.pat[j].clone();
        if tok_is_punct(&tj.tok, Punct::Dollar) && j + 1 < pn {
            let tn: TokPos = rule.pat[j + 1].clone();
            if tok_is_punct(&tn.tok, Punct::LParen) {
                return None;
            }
        }
        let mut op: bool = false;
        let mut cl: bool = false;
        if let Tok::Punct(p0) = tj.tok {
            if p0 == Punct::LParen || p0 == Punct::LBracket || p0 == Punct::LBrace {
                op = true;
            } else if p0 == Punct::RParen || p0 == Punct::RBracket || p0 == Punct::RBrace {
                cl = true;
            }
        }
        if op {
            depth += 1;
        }
        if cl {
            depth -= 1;
            if depth == 0 {
                rp = j as i32;
                break;
            }
        }
        j += 1;
    }
    if rp < 0 {
        return None;
    }
    let rpi: usize = rp as usize;
    let mut kind_i: usize = rpi + 1;
    let mut semi: bool = false;
    if kind_i < pn {
        let ts: TokPos = rule.pat[kind_i].clone();
        if tok_is_punct(&ts.tok, Punct::Comma) {
            kind_i += 1;
        } else if tok_is_punct(&ts.tok, Punct::Semicolon) {
            semi = true;
            kind_i += 1;
        }
    }
    if kind_i >= pn {
        return None;
    }
    let tk: TokPos = rule.pat[kind_i].clone();
    let mut star_ok: bool = false;
    let mut plus_ok: bool = false;
    if tok_is_punct(&tk.tok, Punct::Star) {
        star_ok = true;
    }
    if tok_is_punct(&tk.tok, Punct::Plus) {
        plus_ok = true;
    }
    if !star_ok && !plus_ok {
        return None;
    }
    if kind_i + 1 != pn {
        return None;
    }
    let mut ai: usize = 0;
    let mut pi2: usize = 0;
    while pi2 < pre_end {
        if ai >= arg_toks.len() {
            return None;
        }
        let pa: TokPos = rule.pat[pi2].clone();
        let aa: TokPos = arg_toks[ai].clone();
        if !macro_tok_same(&pa.tok, &aa.tok) {
            return None;
        }
        ai += 1;
        pi2 += 1;
    }
    let mut rest: Vec<TokPos> = Vec::new();
    while ai < arg_toks.len() {
        rest.push(arg_toks[ai].clone());
        ai += 1;
    }
    let msp: MacroSplit = macro_split_args(&rest, semi);
    if plus_ok && msp.off.is_empty() {
        return None;
    }
    let margc: usize = msp.off.len();
    Some(MacroMatch {
        flat: msp.flat,
        off: msp.off,
        argc: margc,
    })
}

fn macro_tok_is(t: &Tok, p: Punct) -> bool {
    if let Tok::Punct(q) = t {
        if *q == p {
            return true;
        }
    }
    false
}

fn macro_tok_same(a: &Tok, b: &Tok) -> bool {
    match a {
        Tok::Punct(x) => match b {
            Tok::Punct(y) => *x == *y,
            _ => false,
        },
        Tok::Ident(x) => match b {
            Tok::Ident(y) => x == y,
            _ => false,
        },
        Tok::Kw(x) => match b {
            Tok::Kw(y) => *x == *y,
            _ => false,
        },
        Tok::Int(x, _) => match b {
            Tok::Int(y, _) => *x == *y,
            _ => false,
        },
        Tok::Float(x, _) => match b {
            Tok::Float(y, _) => *x == *y,
            _ => false,
        },
        Tok::Str(x) => match b {
            Tok::Str(y) => x == y,
            _ => false,
        },
        Tok::Attr(x) => match b {
            Tok::Attr(y) => x == y,
            _ => false,
        },
    }
}

fn macro_match_rule(rule: &MacroRule, arg_toks: &Vec<TokPos>) -> Option<MacroMatch> {
    if rule.rep != 0 {
        return macro_match_rep_rule(rule, arg_toks);
    }
    if rule.pat.is_empty() {
        return None;
    }
    let mut ai: usize = 0;
    let mut pi: usize = 0;
    let mut flat: Vec<TokPos> = Vec::new();
    let mut off: Vec<u32> = Vec::new();
    while pi < rule.pat.len() {
        let mut is_param: bool = false;
        let ptp0: TokPos = rule.pat[pi].clone();
        if macro_tok_is(&ptp0.tok, Punct::Dollar) {
            is_param = true;
        }
        if is_param {
            if pi + 1 >= rule.pat.len() {
                return None;
            }
            let ntp: TokPos = rule.pat[pi + 1].clone();
            let nt: String = tok_ident(&ntp.tok);
            if nt.is_empty() {
                return None;
            }
            let mut pnext: usize = pi + 2;
            let mut frag: String = String::new();
            if pnext + 1 < rule.pat.len() {
                let mut is_col: bool = false;
                let pcol: TokPos = rule.pat[pnext].clone();
                if macro_tok_is(&pcol.tok, Punct::Colon) {
                    is_col = true;
                }
                if is_col {
                    let fkp: TokPos = rule.pat[pnext + 1].clone();
                    frag = tok_ident(&fkp.tok);
                    pnext += 2;
                }
            }
            let mut term_p: Punct = Punct::Semicolon;
            let mut has_term: bool = false;
            if pnext < rule.pat.len() {
                let tpn0: TokPos = rule.pat[pnext].clone();
                if let Tok::Punct(p0) = tpn0.tok {
                    term_p = p0;
                    has_term = true;
                } else {
                    return None;
                }
            }
            let s0: u32 = flat.len() as u32;
            let mut d: i32 = 0;
            let mut found: bool = false;
            while ai < arg_toks.len() {
                let at: TokPos = arg_toks[ai].clone();
                if d == 0 && has_term {
                    if let Tok::Punct(ap) = at.tok {
                        if ap == term_p {
                            found = true;
                            break;
                        }
                    }
                }
                if let Tok::Punct(p) = at.tok {
                    if p == Punct::LParen || p == Punct::LBracket || p == Punct::LBrace {
                        d += 1;
                    } else if p == Punct::RParen || p == Punct::RBracket || p == Punct::RBrace {
                        d -= 1;
                    }
                }
                flat.push(at);
                ai += 1;
            }
            if has_term && !found {
                return None;
            }
            if !frag.is_empty() && !macro_frag_ok(&frag, &flat, s0, flat.len() as u32) {
                return None;
            }
            off.push(s0);
            if found {
                ai += 1;
            }
            pi = pnext;
            if found {
                pi += 1;
            }
            continue;
        }
        if ai >= arg_toks.len() {
            return None;
        }
        let pa0: TokPos = rule.pat[pi].clone();
        let aa0: TokPos = arg_toks[ai].clone();
        if !macro_tok_same(&pa0.tok, &aa0.tok) {
            return None;
        }
        ai += 1;
        pi += 1;
    }
    if ai != arg_toks.len() {
        return None;
    }
    let margc: usize = off.len();
    Some(MacroMatch { flat, off, argc: margc })
}

fn macro_rule_idx(d: &MacroDef, argc: usize, semi: bool) -> i32 {
    let mut i: usize = 0;
    while i < d.rules.len() {
        let r: &MacroRule = &d.rules[i];
        let mut lit_prefix: bool = false;
        let mut pk: usize = 0;
        while pk + 1 < r.pat.len() {
            let pt: TokPos = r.pat[pk].clone();
            if tok_is_punct(&pt.tok, Punct::Dollar) {
                let pn: TokPos = r.pat[pk + 1].clone();
                if tok_is_punct(&pn.tok, Punct::LParen) {
                    break;
                }
            }
            lit_prefix = true;
            pk += 1;
        }
        if lit_prefix && r.params.is_empty() && r.rep != 0 {
            i += 1;
            continue;
        }
        if r.rep != 0 {
            let mut sep_ok: bool = true;
            if argc > r.params.len() {
                if semi {
                    if r.rep == 1 {
                        sep_ok = false;
                    }
                } else if r.rep == 2 {
                    sep_ok = false;
                }
            }
            let mut arity_ok: bool = argc >= r.params.len();
            if r.rep_plus {
                arity_ok = argc > r.params.len();
            }
            if sep_ok && arity_ok {
                return i as i32;
            }
        } else if r.params.len() == argc {
            return i as i32;
        }
        i += 1;
    }
    -1
}

fn macro_param_pos(rule: &MacroRule, name: &String) -> i32 {
    let mut i: usize = 0;
    while i < rule.params.len() {
        if rule.params[i] == *name {
            return i as i32;
        }
        i += 1;
    }
    -1
}

fn macro_split_args(arg_toks: &Vec<TokPos>, semi: bool) -> MacroSplit {
    let mut flat: Vec<TokPos> = Vec::new();
    let mut off: Vec<u32> = Vec::new();
    let mut argc: usize = 0;
    let mut cur: Vec<TokPos> = Vec::new();
    let mut d: i32 = 0;
    let mut i: usize = 0;
    while i < arg_toks.len() {
        let tt: TokPos = arg_toks[i].clone();
        let mut is_open: bool = false;
        if tok_is_punct(&tt.tok, Punct::LParen)
            || tok_is_punct(&tt.tok, Punct::LBracket)
            || tok_is_punct(&tt.tok, Punct::LBrace)
        {
            is_open = true;
        }
        let mut is_close: bool = false;
        if tok_is_punct(&tt.tok, Punct::RParen)
            || tok_is_punct(&tt.tok, Punct::RBracket)
            || tok_is_punct(&tt.tok, Punct::RBrace)
        {
            is_close = true;
        }
        if is_open {
            d += 1;
            cur.push(tt);
            i += 1;
            continue;
        }
        if is_close {
            d -= 1;
            cur.push(tt);
            i += 1;
            continue;
        }
        let mut is_sep: bool = false;
        if d == 0 {
            if semi {
                if tok_is_punct(&tt.tok, Punct::Semicolon) {
                    is_sep = true;
                }
            } else if tok_is_punct(&tt.tok, Punct::Comma) {
                is_sep = true;
            }
        }
        if is_sep {
            off.push(flat.len() as u32);
            let mut q: usize = 0;
            while q < cur.len() {
                flat.push(cur[q].clone());
                q += 1;
            }
            argc += 1;
            cur.truncate(0);
            i += 1;
            continue;
        }
        cur.push(tt);
        i += 1;
    }
    if cur.len() > 0 {
        off.push(flat.len() as u32);
        let mut q: usize = 0;
        while q < cur.len() {
            flat.push(cur[q].clone());
            q += 1;
        }
        argc += 1;
    }
    MacroSplit {
        flat,
        off,
        argc,
    }
}

fn macro_arg_span(ag_off: &Vec<u32>, ag_flat_len: usize, i: usize) -> (u32, u32) {
    let mut s0: u32 = ag_flat_len as u32;
    let mut e0: u32 = ag_flat_len as u32;
    if i < ag_off.len() {
        s0 = ag_off[i];
        if i + 1 < ag_off.len() {
            e0 = ag_off[i + 1];
        }
    }
    (s0, e0)
}

fn macro_push_arg(ag_flat: &Vec<TokPos>, s0: u32, e0: u32, out: &mut Vec<TokPos>) {
    let mut i: usize = s0 as usize;
    while i < e0 as usize {
        out.push(ag_flat[i].clone());
        i += 1;
    }
}

fn macro_push_arg_frag(
    frag: &String,
    ag_flat: &Vec<TokPos>,
    ag_off: &Vec<u32>,
    ai: usize,
    line: usize,
    col: usize,
    out: &mut Vec<TokPos>,
) {
    let (s0, e0) = macro_arg_span(ag_off, ag_flat.len(), ai);
    let mut wrap: bool = false;
    if *frag == "expr" {
        let mut d: i32 = 0;
        let mut qi: usize = s0 as usize;
        while qi < e0 as usize {
            let qt: TokPos = ag_flat[qi].clone();
            let mut is_open: bool = false;
            let mut is_close: bool = false;
            if let Tok::Punct(p0) = qt.tok {
                if p0 == Punct::LParen || p0 == Punct::LBracket || p0 == Punct::LBrace {
                    is_open = true;
                } else if p0 == Punct::RParen
                    || p0 == Punct::RBracket
                    || p0 == Punct::RBrace
                {
                    is_close = true;
                } else if d == 0
                    && (p0 == Punct::Plus
                        || p0 == Punct::Minus
                        || p0 == Punct::Star
                        || p0 == Punct::Slash
                        || p0 == Punct::Percent
                        || p0 == Punct::Eq
                        || p0 == Punct::Ne
                        || p0 == Punct::Lt
                        || p0 == Punct::Gt
                        || p0 == Punct::Le
                        || p0 == Punct::Ge
                        || p0 == Punct::AndAnd
                        || p0 == Punct::OrOr
                        || p0 == Punct::Amp
                        || p0 == Punct::Pipe
                        || p0 == Punct::Caret
                        || p0 == Punct::Shl
                        || p0 == Punct::Shr
                        || p0 == Punct::Not)
                {
                    wrap = true;
                }
            }
            if is_open {
                d += 1;
            }
            if is_close {
                d -= 1;
            }
            qi += 1;
        }
    }
    if wrap {
        out.push(TokPos {
            tok: Tok::Punct(Punct::LParen),
            line,
            col,
        });
    }
    macro_push_arg(ag_flat, s0, e0, out);
    if wrap {
        out.push(TokPos {
            tok: Tok::Punct(Punct::RParen),
            line,
            col,
        });
    }
}

fn macro_frag_supported(f: &str) -> bool {
    if f == "ident"
        || f == "expr"
        || f == "literal"
        || f == "ty"
        || f == "path"
        || f == "tt"
        || f == "pat"
        || f == "pat_param"
        || f == "stmt"
        || f == "block"
        || f == "item"
    {
        return true;
    }
    false
}

fn macro_span_balanced(ag_flat: &Vec<TokPos>, s0: u32, e0: u32) -> bool {
    let mut d: i32 = 0;
    let mut i: usize = s0 as usize;
    while i < e0 as usize {
        let tp: TokPos = ag_flat[i].clone();
        let t: Tok = tp.tok;
        let mut is_o: bool = false;
        let mut is_c: bool = false;
        if tok_is_punct(&t, Punct::LParen)
            || tok_is_punct(&t, Punct::LBracket)
            || tok_is_punct(&t, Punct::LBrace)
        {
            is_o = true;
        }
        if tok_is_punct(&t, Punct::RParen)
            || tok_is_punct(&t, Punct::RBracket)
            || tok_is_punct(&t, Punct::RBrace)
        {
            is_c = true;
        }
        if is_o {
            d += 1;
        }
        if is_c {
            d -= 1;
            if d < 0 {
                return false;
            }
        }
        i += 1;
    }
    d == 0
}

fn macro_frag_ok(f: &str, ag_flat: &Vec<TokPos>, s0: u32, e0: u32) -> bool {
    if s0 >= e0 {
        return false;
    }
    if f == "tt" {
        return true;
    }
    if f == "ident" {
        if e0 != s0 + 1 {
            return false;
        }
        let tp: TokPos = ag_flat[s0 as usize].clone();
        if let Tok::Ident(nm) = &tp.tok {
            if !nm.is_empty() {
                return true;
            }
        }
        return false;
    }
    if f == "literal" {
        if e0 != s0 + 1 {
            return false;
        }
        let tp2: TokPos = ag_flat[s0 as usize].clone();
        let t2: Tok = tp2.tok;
        if let Tok::Int(_, _) = t2 {
            return true;
        }
        if let Tok::Float(_, _) = t2 {
            return true;
        }
        if let Tok::Str(_) = t2 {
            return true;
        }
        if let Tok::Ident(nm2) = &t2 {
            if nm2 == "true" || nm2 == "false" {
                return true;
            }
        }
        return false;
    }
    if f == "path" {
        let mut expect_id: bool = true;
        let mut i: usize = s0 as usize;
        while i < e0 as usize {
            let tp3: TokPos = ag_flat[i].clone();
            let t3: Tok = tp3.tok;
            if expect_id {
                let mut id_ok: bool = false;
                if let Tok::Ident(_) = &t3 {
                    id_ok = true;
                }
                if !id_ok {
                    return false;
                }
            } else {
                if !tok_is_punct(&t3, Punct::PathSep) {
                    return false;
                }
            }
            expect_id = !expect_id;
            i += 1;
        }
        return !expect_id;
    }
    macro_span_balanced(ag_flat, s0, e0)
}

fn macro_validate_frags(
    rule: &MacroRule,
    ag_flat: &Vec<TokPos>,
    ag_off: &Vec<u32>,
    argc: usize,
    nm: &str,
    line: usize,
    col: usize,
) -> Result<(), ParseError> {
    let mut i: usize = 0;
    while i < rule.params.len() {
        let f0: String = rule.frags[i].clone();
        if !macro_frag_supported(&f0) {
            return Err(ParseError {
                msg: format!(
                    "makro '{}': fragment ':{}' wird nicht unterstützt (nur ident, expr, literal, ty, path, tt, pat, stmt, block, item)",
                    nm, f0
                ),
                line: line,
                col: col,
            });
        }
        let (s0, e0) = macro_arg_span(ag_off, ag_flat.len(), i);
        if !macro_frag_ok(&f0, ag_flat, s0, e0) {
            return Err(ParseError {
                msg: format!(
                    "makro '{}': argument {} passt nicht zu ':{}'",
                    nm,
                    i + 1,
                    f0
                ),
                line: line,
                col: col,
            });
        }
        i += 1;
    }
    if rule.rep != 0 {
        let fr: String = rule.rep_frag.clone();
        if !macro_frag_supported(&fr) {
            return Err(ParseError {
                msg: format!(
                    "makro '{}': fragment ':{}' wird nicht unterstützt (nur ident, expr, literal, ty, path, tt, pat, stmt, block, item)",
                    nm, fr
                ),
                line: line,
                col: col,
            });
        }
        let mut j: usize = rule.params.len();
        while j < argc {
            let (s0, e0) = macro_arg_span(ag_off, ag_flat.len(), j);
            if !macro_frag_ok(&fr, ag_flat, s0, e0) {
                return Err(ParseError {
                    msg: format!(
                        "makro '{}': argument {} passt nicht zu ':{}' (repetition)",
                        nm,
                        j + 1,
                        fr
                    ),
                    line: line,
                    col: col,
                });
            }
            j += 1;
        }
    }
    Ok(())
}

fn macro_ren_add(out: &mut Vec<String>, nm: String) {
    let mut i: usize = 0;
    while i < out.len() {
        if out[i] == nm {
            return;
        }
        i += 1;
    }
    out.push(nm);
}

fn macro_binder_next_ok(tp: &TokPos) -> bool {
    let mut ok: bool = false;
    if tok_is_punct(&tp.tok, Punct::Colon) || tok_is_punct(&tp.tok, Punct::Assign) {
        ok = true;
    }
    if tok_is_punct(&tp.tok, Punct::Semicolon) {
        ok = true;
    }
    if let Tok::Kw(k0) = &tp.tok {
        if *k0 == Kw::In {
            ok = true;
        }
    }
    ok
}

fn macro_body_binders(rule: &MacroRule) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let bn: usize = rule.body.len();
    let mut i: usize = 0;
    while i < bn {
        let tp: TokPos = rule.body[i].clone();
        let mut is_let: bool = false;
        let mut is_for: bool = false;
        if let Tok::Kw(k0) = &tp.tok {
            if *k0 == Kw::Let {
                is_let = true;
            }
            if *k0 == Kw::For {
                is_for = true;
            }
        }
        if is_let {
            let mut j: usize = i + 1;
            let mut is_mut: bool = false;
            if j < bn {
                let tm: TokPos = rule.body[j].clone();
                if let Tok::Kw(km) = &tm.tok {
                    if *km == Kw::Mut {
                        is_mut = true;
                    }
                }
            }
            if is_mut {
                j += 1;
            }
            if j < bn {
                let tn: TokPos = rule.body[j].clone();
                if let Tok::Ident(nm) = &tn.tok {
                    if !nm.is_empty() && j + 1 < bn {
                        let nx: TokPos = rule.body[j + 1].clone();
                        if macro_binder_next_ok(&nx) {
                            let n2: String = nm.clone();
                            macro_ren_add(&mut out, n2);
                        }
                    }
                }
            }
        }
        if is_for && i + 2 < bn {
            let tn2: TokPos = rule.body[i + 1].clone();
            if let Tok::Ident(nm2) = &tn2.tok {
                if !nm2.is_empty() {
                    let nx2: TokPos = rule.body[i + 2].clone();
                    if macro_binder_next_ok(&nx2) {
                        let n3: String = nm2.clone();
                        macro_ren_add(&mut out, n3);
                    }
                }
            }
        }
        i += 1;
    }
    out
}

fn macro_pat_binders(
    rule: &MacroRule,
    inv: i32,
    ps: usize,
    pe: usize,
    body_end: usize,
    sc_from: &mut Vec<String>,
    sc_to: &mut Vec<String>,
    sc_start: &mut Vec<usize>,
    sc_end: &mut Vec<usize>,
    sc_bpos: &mut Vec<usize>,
) {
    let bn: usize = rule.body.len();
    let mut p: usize = ps;
    let mut bd: i32 = 0;
    while p < pe {
        let tp: TokPos = rule.body[p].clone();
        if tok_is_punct(&tp.tok, Punct::LBrace) {
            bd += 1;
            p += 1;
            continue;
        }
        if tok_is_punct(&tp.tok, Punct::RBrace) {
            bd -= 1;
            p += 1;
            continue;
        }
        let mut nm: String = String::new();
        if let Tok::Ident(n0) = &tp.tok {
            nm = n0.clone();
        }
        if nm.is_empty() || nm == "_" {
            p += 1;
            continue;
        }
        if nm == "None" || nm == "true" || nm == "false" {
            p += 1;
            continue;
        }
        let mut skip: bool = false;
        let mut prev_colon: bool = false;
        if p > 0 {
            let pv: TokPos = rule.body[p - 1].clone();
            if tok_is_punct(&pv.tok, Punct::PathSep) || tok_is_punct(&pv.tok, Punct::Dollar) {
                skip = true;
            }
            if tok_is_punct(&pv.tok, Punct::Colon) {
                prev_colon = true;
            }
        }
        if p + 1 < bn {
            let nx: TokPos = rule.body[p + 1].clone();
            if tok_is_punct(&nx.tok, Punct::PathSep)
                || tok_is_punct(&nx.tok, Punct::Colon)
                || tok_is_punct(&nx.tok, Punct::LParen)
                || tok_is_punct(&nx.tok, Punct::LBrace)
            {
                skip = true;
            }
            if bd > 0 && !prev_colon {
                if tok_is_punct(&nx.tok, Punct::Comma) || tok_is_punct(&nx.tok, Punct::RBrace) {
                    skip = true;
                }
            }
        }
        if bd > 0 && !prev_colon {
            if p + 1 < bn {
                let nx2: TokPos = rule.body[p + 1].clone();
                if tok_is_punct(&nx2.tok, Punct::Comma) || tok_is_punct(&nx2.tok, Punct::RBrace) {
                    skip = true;
                }
            }
        }
        if !skip {
            let tq: String = format!("\u{1}p{}_{}", inv, nm);
            sc_from.push(nm);
            sc_to.push(tq);
            sc_start.push(p);
            sc_end.push(body_end);
            sc_bpos.push(p);
        }
        p += 1;
    }
}

fn macro_iflet_scopes(
    rule: &MacroRule,
    inv: i32,
    sc_from: &mut Vec<String>,
    sc_to: &mut Vec<String>,
    sc_start: &mut Vec<usize>,
    sc_end: &mut Vec<usize>,
    sc_bpos: &mut Vec<usize>,
) {
    let bn: usize = rule.body.len();
    let mut i: usize = 0;
    while i + 1 < bn {
        let t0: TokPos = rule.body[i].clone();
        let mut is_iw: bool = false;
        if let Tok::Kw(k0) = &t0.tok {
            if *k0 == Kw::If || *k0 == Kw::While {
                is_iw = true;
            }
        }
        if !is_iw {
            i += 1;
            continue;
        }
        let t1: TokPos = rule.body[i + 1].clone();
        let mut is_let: bool = false;
        if let Tok::Kw(k1) = &t1.tok {
            if *k1 == Kw::Let {
                is_let = true;
            }
        }
        if !is_let {
            i += 1;
            continue;
        }
        let mut d: i32 = 0;
        let mut eq: i32 = -1;
        let mut j: usize = i + 2;
        while j < bn {
            let tj: TokPos = rule.body[j].clone();
            if tok_is_punct(&tj.tok, Punct::LParen) || tok_is_punct(&tj.tok, Punct::LBracket) {
                d += 1;
            }
            if tok_is_punct(&tj.tok, Punct::RParen) || tok_is_punct(&tj.tok, Punct::RBracket) {
                if d == 0 {
                    break;
                }
                d -= 1;
            }
            if tok_is_punct(&tj.tok, Punct::LBrace) || tok_is_punct(&tj.tok, Punct::RBrace) {
                break;
            }
            if d == 0 && tok_is_punct(&tj.tok, Punct::Assign) {
                eq = j as i32;
                break;
            }
            j += 1;
        }
        if eq < 0 {
            i += 1;
            continue;
        }
        let eqi: usize = eq as usize;
        let mut d2: i32 = 0;
        let mut lb: i32 = -1;
        let mut m: usize = eqi + 1;
        while m < bn {
            let tm: TokPos = rule.body[m].clone();
            if tok_is_punct(&tm.tok, Punct::LParen) || tok_is_punct(&tm.tok, Punct::LBracket) {
                d2 += 1;
            }
            if tok_is_punct(&tm.tok, Punct::RParen) || tok_is_punct(&tm.tok, Punct::RBracket) {
                if d2 == 0 {
                    break;
                }
                d2 -= 1;
            }
            if d2 == 0 && tok_is_punct(&tm.tok, Punct::LBrace) {
                lb = m as i32;
                break;
            }
            if d2 == 0 && tok_is_punct(&tm.tok, Punct::Semicolon) {
                break;
            }
            m += 1;
        }
        if lb < 0 {
            i += 1;
            continue;
        }
        let lbi: usize = lb as usize;
        let mut dd: i32 = 0;
        let mut rbi: usize = bn;
        let mut q: usize = lbi;
        while q < bn {
            let tq: TokPos = rule.body[q].clone();
            if tok_is_punct(&tq.tok, Punct::LBrace) {
                dd += 1;
            }
            if tok_is_punct(&tq.tok, Punct::RBrace) {
                dd -= 1;
                if dd == 0 {
                    rbi = q;
                    break;
                }
            }
            q += 1;
        }
        let bend: usize = rbi;
        macro_pat_binders(rule, inv, i + 2, eqi, bend, sc_from, sc_to, sc_start, sc_end, sc_bpos);
        i += 1;
    }
}

fn macro_match_scopes(
    rule: &MacroRule,
    inv: i32,
    sc_from: &mut Vec<String>,
    sc_to: &mut Vec<String>,
    sc_start: &mut Vec<usize>,
    sc_end: &mut Vec<usize>,
    sc_bpos: &mut Vec<usize>,
) {
    let bn: usize = rule.body.len();
    let mut i: usize = 0;
    while i < bn {
        let t0: TokPos = rule.body[i].clone();
        let mut is_m: bool = false;
        if let Tok::Kw(k0) = &t0.tok {
            if *k0 == Kw::Match {
                is_m = true;
            }
        }
        if !is_m {
            i += 1;
            continue;
        }
        let mut d: i32 = 0;
        let mut lb: i32 = -1;
        let mut m: usize = i + 1;
        while m < bn {
            let tm: TokPos = rule.body[m].clone();
            if tok_is_punct(&tm.tok, Punct::LParen) || tok_is_punct(&tm.tok, Punct::LBracket) {
                d += 1;
            }
            if tok_is_punct(&tm.tok, Punct::RParen) || tok_is_punct(&tm.tok, Punct::RBracket) {
                if d == 0 {
                    break;
                }
                d -= 1;
            }
            if d == 0 && tok_is_punct(&tm.tok, Punct::LBrace) {
                lb = m as i32;
                break;
            }
            if d == 0 && tok_is_punct(&tm.tok, Punct::Semicolon) {
                break;
            }
            m += 1;
        }
        if lb < 0 {
            i += 1;
            continue;
        }
        let lbi: usize = lb as usize;
        let mut dd: i32 = 0;
        let mut rbi: usize = bn;
        let mut q: usize = lbi;
        while q < bn {
            let tq: TokPos = rule.body[q].clone();
            if tok_is_punct(&tq.tok, Punct::LBrace) {
                dd += 1;
            }
            if tok_is_punct(&tq.tok, Punct::RBrace) {
                dd -= 1;
                if dd == 0 {
                    rbi = q;
                    break;
                }
            }
            q += 1;
        }
        if rbi == bn {
            i += 1;
            continue;
        }
        let mut am: usize = lbi + 1;
        while am < rbi {
            let ta: TokPos = rule.body[am].clone();
            if tok_is_punct(&ta.tok, Punct::Comma) || tok_is_punct(&ta.tok, Punct::Semicolon) {
                am += 1;
                continue;
            }
            let mut pd: i32 = 0;
            let mut ar: i32 = -1;
            let mut j: usize = am;
            while j < rbi {
                let tj: TokPos = rule.body[j].clone();
                if tok_is_punct(&tj.tok, Punct::LParen)
                    || tok_is_punct(&tj.tok, Punct::LBracket)
                    || tok_is_punct(&tj.tok, Punct::LBrace)
                {
                    pd += 1;
                }
                if tok_is_punct(&tj.tok, Punct::RParen)
                    || tok_is_punct(&tj.tok, Punct::RBracket)
                    || tok_is_punct(&tj.tok, Punct::RBrace)
                {
                    if pd == 0 {
                        break;
                    }
                    pd -= 1;
                }
                if pd == 0 && tok_is_punct(&tj.tok, Punct::FatArrow) {
                    ar = j as i32;
                    break;
                }
                j += 1;
            }
            if ar < 0 {
                break;
            }
            let ari: usize = ar as usize;
            let mut pe: usize = ari;
            let mut gd: i32 = 0;
            let mut g: usize = am;
            while g < ari {
                let tg: TokPos = rule.body[g].clone();
                if tok_is_punct(&tg.tok, Punct::LParen)
                    || tok_is_punct(&tg.tok, Punct::LBracket)
                    || tok_is_punct(&tg.tok, Punct::LBrace)
                {
                    gd += 1;
                }
                if tok_is_punct(&tg.tok, Punct::RParen)
                    || tok_is_punct(&tg.tok, Punct::RBracket)
                    || tok_is_punct(&tg.tok, Punct::RBrace)
                {
                    gd -= 1;
                }
                let mut is_guard: bool = false;
                if let Tok::Kw(kg) = &tg.tok {
                    if *kg == Kw::If {
                        is_guard = true;
                    }
                }
                if gd == 0 && is_guard {
                    pe = g;
                    break;
                }
                g += 1;
            }
            let bs: usize = ari + 1;
            let mut be: usize = rbi;
            if bs < rbi {
                let tb: TokPos = rule.body[bs].clone();
                if tok_is_punct(&tb.tok, Punct::LBrace) {
                    let mut bd: i32 = 0;
                    let mut k: usize = bs;
                    while k < rbi {
                        let tk: TokPos = rule.body[k].clone();
                        if tok_is_punct(&tk.tok, Punct::LBrace) {
                            bd += 1;
                        }
                        if tok_is_punct(&tk.tok, Punct::RBrace) {
                            bd -= 1;
                            if bd == 0 {
                                be = k + 1;
                                break;
                            }
                        }
                        k += 1;
                    }
                } else {
                    let mut bd: i32 = 0;
                    let mut k: usize = bs;
                    while k < rbi {
                        let tk: TokPos = rule.body[k].clone();
                        if tok_is_punct(&tk.tok, Punct::LParen)
                            || tok_is_punct(&tk.tok, Punct::LBracket)
                            || tok_is_punct(&tk.tok, Punct::LBrace)
                        {
                            bd += 1;
                        }
                        if tok_is_punct(&tk.tok, Punct::RParen)
                            || tok_is_punct(&tk.tok, Punct::RBracket)
                            || tok_is_punct(&tk.tok, Punct::RBrace)
                        {
                            if bd == 0 {
                                break;
                            }
                            bd -= 1;
                        }
                        if bd == 0 && tok_is_punct(&tk.tok, Punct::Comma) {
                            break;
                        }
                        k += 1;
                    }
                    be = k;
                }
            }
            macro_pat_binders(rule, inv, am, pe, be, sc_from, sc_to, sc_start, sc_end, sc_bpos);
            am = be;
            if am < rbi {
                let tc: TokPos = rule.body[am].clone();
                if tok_is_punct(&tc.tok, Punct::Comma) {
                    am += 1;
                }
            }
        }
        i += 1;
    }
}

fn macro_closure_scopes(
    rule: &MacroRule,
    inv: i32,
    sc_from: &mut Vec<String>,
    sc_to: &mut Vec<String>,
    sc_start: &mut Vec<usize>,
    sc_end: &mut Vec<usize>,
    sc_bpos: &mut Vec<usize>,
) {
    let bn: usize = rule.body.len();
    let mut i: usize = 0;
    while i < bn {
        let tp: TokPos = rule.body[i].clone();
        if !tok_is_punct(&tp.tok, Punct::Pipe) {
            i += 1;
            continue;
        }
        let mut ctx_ok: bool = false;
        if i == 0 {
            ctx_ok = true;
        } else {
            let pv: TokPos = rule.body[i - 1].clone();
            if tok_is_punct(&pv.tok, Punct::LParen)
                || tok_is_punct(&pv.tok, Punct::Comma)
                || tok_is_punct(&pv.tok, Punct::Assign)
                || tok_is_punct(&pv.tok, Punct::LBrace)
                || tok_is_punct(&pv.tok, Punct::Semicolon)
                || tok_is_punct(&pv.tok, Punct::FatArrow)
            {
                ctx_ok = true;
            }
            if let Tok::Ident(nm) = &pv.tok {
                if nm == "return" || nm == "move" {
                    ctx_ok = true;
                }
            }
        }
        if !ctx_ok {
            i += 1;
            continue;
        }
        let mut d: i32 = 0;
        let mut j: usize = i + 1;
        let mut close: i32 = -1;
        while j < bn {
            let tj: TokPos = rule.body[j].clone();
            if tok_is_punct(&tj.tok, Punct::LParen)
                || tok_is_punct(&tj.tok, Punct::LBracket)
                || tok_is_punct(&tj.tok, Punct::LBrace)
            {
                d += 1;
            }
            if tok_is_punct(&tj.tok, Punct::RParen)
                || tok_is_punct(&tj.tok, Punct::RBracket)
                || tok_is_punct(&tj.tok, Punct::RBrace)
            {
                d -= 1;
                if d < 0 {
                    break;
                }
            }
            if d == 0 && tok_is_punct(&tj.tok, Punct::Pipe) {
                close = j as i32;
                break;
            }
            j += 1;
        }
        if close < 0 {
            i += 1;
            continue;
        }
        let cidx: usize = close as usize;
        let mut bend: usize = bn;
        if cidx + 1 < bn {
            let tb: TokPos = rule.body[cidx + 1].clone();
            if tok_is_punct(&tb.tok, Punct::LBrace) {
                let mut dd: i32 = 0;
                let mut m: usize = cidx + 1;
                while m < bn {
                    let tm: TokPos = rule.body[m].clone();
                    if tok_is_punct(&tm.tok, Punct::LBrace) {
                        dd += 1;
                    }
                    if tok_is_punct(&tm.tok, Punct::RBrace) {
                        dd -= 1;
                        if dd == 0 {
                            bend = m + 1;
                            break;
                        }
                    }
                    m += 1;
                }
            } else {
                let mut dd: i32 = 0;
                let mut m: usize = cidx + 1;
                while m < bn {
                    let tm: TokPos = rule.body[m].clone();
                    if tok_is_punct(&tm.tok, Punct::LParen)
                        || tok_is_punct(&tm.tok, Punct::LBracket)
                        || tok_is_punct(&tm.tok, Punct::LBrace)
                    {
                        dd += 1;
                    }
                    if tok_is_punct(&tm.tok, Punct::RParen)
                        || tok_is_punct(&tm.tok, Punct::RBracket)
                        || tok_is_punct(&tm.tok, Punct::RBrace)
                    {
                        if dd == 0 {
                            break;
                        }
                        dd -= 1;
                    }
                    if dd == 0
                        && (tok_is_punct(&tm.tok, Punct::Comma)
                            || tok_is_punct(&tm.tok, Punct::Semicolon))
                    {
                        break;
                    }
                    m += 1;
                }
                bend = m;
            }
        }
        let mut p: usize = i + 1;
        let mut pd: i32 = 0;
        let mut after_colon: bool = false;
        while p < cidx {
            let tp2: TokPos = rule.body[p].clone();
            if tok_is_punct(&tp2.tok, Punct::LParen) || tok_is_punct(&tp2.tok, Punct::LBracket) {
                pd += 1;
            }
            if tok_is_punct(&tp2.tok, Punct::RParen) || tok_is_punct(&tp2.tok, Punct::RBracket) {
                pd -= 1;
            }
            if pd == 0 && tok_is_punct(&tp2.tok, Punct::Colon) {
                after_colon = true;
            }
            if pd == 0 && tok_is_punct(&tp2.tok, Punct::Comma) {
                after_colon = false;
            }
            let mut nm2: String = String::new();
            if let Tok::Ident(nq) = &tp2.tok {
                nm2 = nq.clone();
            }
            if !after_colon && !nm2.is_empty() && nm2 != "_" {
                let tq: String = format!("\u{1}c{}_{}", inv, nm2);
                sc_from.push(nm2);
                sc_to.push(tq);
                sc_start.push(p);
                sc_end.push(bend);
                sc_bpos.push(p);
            }
            p += 1;
        }
        i = cidx + 1;
    }
}

fn macro_rbrace_is_struct(rule: &MacroRule, i: usize) -> bool {
    let mut d: i32 = 0;
    let mut j: usize = i;
    loop {
        if j == 0 {
            return false;
        }
        j -= 1;
        let t: TokPos = rule.body[j].clone();
        if tok_is_punct(&t.tok, Punct::RBrace) {
            d += 1;
        } else if tok_is_punct(&t.tok, Punct::LBrace) {
            if d == 0 {
                if j == 0 {
                    return false;
                }
                let pv: TokPos = rule.body[j - 1].clone();
                if let Tok::Ident(_) = &pv.tok {
                    return true;
                }
                return false;
            }
            d -= 1;
        }
    }
}

fn macro_body_rename(rule: &MacroRule, inv: i32) -> Vec<TokPos> {
    let from: Vec<String> = macro_body_binders(rule);
    let mut to: Vec<String> = Vec::new();
    let mut rj: usize = 0;
    while rj < from.len() {
        let nm0: String = from[rj].clone();
        to.push(format!("\u{1}h{}_{}", inv, nm0));
        rj += 1;
    }
    let mut sc_from: Vec<String> = Vec::new();
    let mut sc_to: Vec<String> = Vec::new();
    let mut sc_start: Vec<usize> = Vec::new();
    let mut sc_end: Vec<usize> = Vec::new();
    let mut sc_bpos: Vec<usize> = Vec::new();
    macro_closure_scopes(
        rule, inv, &mut sc_from, &mut sc_to, &mut sc_start, &mut sc_end, &mut sc_bpos,
    );
    macro_iflet_scopes(
        rule, inv, &mut sc_from, &mut sc_to, &mut sc_start, &mut sc_end, &mut sc_bpos,
    );
    macro_match_scopes(
        rule, inv, &mut sc_from, &mut sc_to, &mut sc_start, &mut sc_end, &mut sc_bpos,
    );
    let bn: usize = rule.body.len();
    let mut out: Vec<TokPos> = Vec::with_capacity(bn);
    let mut i: usize = 0;
    while i < bn {
        let tp: TokPos = rule.body[i].clone();
        let mut nm: String = String::new();
        if let Tok::Ident(n0) = &tp.tok {
            nm = n0.clone();
        }
        let mut sbidx: i32 = -1;
        let mut sk: usize = 0;
        while sk < sc_bpos.len() {
            if sc_bpos[sk] == i {
                sbidx = sk as i32;
            }
            sk += 1;
        }
        if sbidx >= 0 {
            let repb: String = sc_to[sbidx as usize].clone();
            let mut nb: TokPos = tp.clone();
            nb.tok = Tok::Ident(repb);
            out.push(nb);
            i += 1;
            continue;
        }
        if !nm.is_empty() {
            let mut chosen: i32 = -1;
            let mut k2: usize = 0;
            while k2 < sc_from.len() {
                if sc_from[k2] == nm && i >= sc_start[k2] && i < sc_end[k2] {
                    chosen = k2 as i32;
                }
                k2 += 1;
            }
            if chosen >= 0 {
                let mut skip2: bool = false;
                if i > 0 {
                    let pvd2: TokPos = rule.body[i - 1].clone();
                    if tok_is_punct(&pvd2.tok, Punct::Dollar)
                        || tok_is_punct(&pvd2.tok, Punct::Dot)
                        || tok_is_punct(&pvd2.tok, Punct::PathSep)
                    {
                        skip2 = true;
                    }
                }
                if i + 1 < bn {
                    let nxd2: TokPos = rule.body[i + 1].clone();
                    if tok_is_punct(&nxd2.tok, Punct::Colon) {
                        skip2 = true;
                    }
                }
                if !skip2 {
                    let repc: String = sc_to[chosen as usize].clone();
                    let mut nc: TokPos = tp.clone();
                    nc.tok = Tok::Ident(repc);
                    out.push(nc);
                    i += 1;
                    continue;
                }
            }
        }
        let mut idx: i32 = -1;
        if !nm.is_empty() {
            let mut fi: usize = 0;
            while fi < from.len() {
                if from[fi] == nm {
                    idx = fi as i32;
                }
                fi += 1;
            }
        }
        if idx < 0 {
            out.push(tp);
            i += 1;
            continue;
        }
        let mut is_binder: bool = false;
        if i > 0 {
            let pv: TokPos = rule.body[i - 1].clone();
            if let Tok::Kw(k1) = &pv.tok {
                if *k1 == Kw::Let || *k1 == Kw::For {
                    is_binder = true;
                }
                if *k1 == Kw::Mut && i > 1 {
                    let pp: TokPos = rule.body[i - 2].clone();
                    if let Tok::Kw(k2) = &pp.tok {
                        if *k2 == Kw::Let {
                            is_binder = true;
                        }
                    }
                }
            }
        }
        let mut skip: bool = false;
        if !is_binder {
            if i > 0 {
                let pv2: TokPos = rule.body[i - 1].clone();
                if tok_is_punct(&pv2.tok, Punct::Dot) || tok_is_punct(&pv2.tok, Punct::PathSep) {
                    skip = true;
                }
            }
            if i + 1 < bn {
                let nx: TokPos = rule.body[i + 1].clone();
                if tok_is_punct(&nx.tok, Punct::Colon)
                    || tok_is_punct(&nx.tok, Punct::Comma)
                {
                    skip = true;
                }
                if tok_is_punct(&nx.tok, Punct::RBrace) && macro_rbrace_is_struct(rule, i) {
                    skip = true;
                }
            }
        }
        if skip {
            out.push(tp);
        } else {
            let rep: String = to[idx as usize].clone();
            let mut nt: TokPos = tp.clone();
            nt.tok = Tok::Ident(rep);
            out.push(nt);
        }
        i += 1;
    }
    out
}

fn macro_expand_body(
    rule: &MacroRule,
    ag_flat: &Vec<TokPos>,
    ag_off: &Vec<u32>,
    argc: usize,
    inv: i32,
    res: &mut Vec<TokPos>,
) -> Result<(), ParseError> {
    let body_r: Vec<TokPos> = macro_body_rename(rule, inv);
    let bn: usize = body_r.len();
    let mut bi: usize = 0;
    while bi < bn {
        let bt: TokPos = body_r[bi].clone();
        if tok_is_punct(&bt.tok, Punct::Dollar) && bi + 1 < bn {
            let tpb: TokPos = body_r[bi + 1].clone();
            let nmpb: String = tok_ident(&tpb.tok);
            if nmpb == "crate" {
                bi += 2;
                if bi < bn {
                    let tns: TokPos = body_r[bi].clone();
                    if tok_is_punct(&tns.tok, Punct::PathSep) {
                        bi += 1;
                    }
                }
                continue;
            }
            if tok_is_punct(&tpb.tok, Punct::LParen) {
                if rule.rep == 0 {
                    return Err(ParseError {
                        msg: String::from("macro_rules!: repetition im rumpf ohne muster-repetition"),
                        line: bt.line,
                        col: bt.col,
                    });
                }
                let mut gd: i32 = 0;
                let mut gc: usize = bi + 1;
                let mut g_end: usize = bi + 1;
                while gc < bn {
                    let tg: TokPos = body_r[gc].clone();
                    if tok_is_punct(&tg.tok, Punct::LParen) {
                        gd += 1;
                        gc += 1;
                        continue;
                    }
                    if tok_is_punct(&tg.tok, Punct::RParen) {
                        gd -= 1;
                        if gd == 0 {
                            g_end = gc;
                            break;
                        }
                        gc += 1;
                        continue;
                    }
                    gc += 1;
                }
                if gd != 0 {
                    return Err(ParseError {
                        msg: String::from("macro_rules!: rumpf-repetition ohne ')'"),
                        line: bt.line,
                        col: bt.col,
                    });
                }
                let mut q: usize = g_end + 1;
                let mut sep_emit: Vec<TokPos> = Vec::new();
                if q < bn {
                    let ts: TokPos = body_r[q].clone();
                    if tok_is_punct(&ts.tok, Punct::Comma) {
                        sep_emit.push(ts);
                        q += 1;
                    } else if tok_is_punct(&ts.tok, Punct::Semicolon) {
                        sep_emit.push(ts);
                        q += 1;
                    }
                }
                if q >= bn {
                    return Err(ParseError {
                        msg: String::from("macro_rules!: rumpf-repetition braucht '*'"),
                        line: bt.line,
                        col: bt.col,
                    });
                }
                let ts2: TokPos = body_r[q].clone();
                if !tok_is_punct(&ts2.tok, Punct::Star)
                    && !tok_is_punct(&ts2.tok, Punct::Plus)
                {
                    return Err(ParseError {
                        msg: String::from("macro_rules!: rumpf-repetition braucht '*' oder '+'"),
                        line: ts2.line,
                        col: ts2.col,
                    });
                }
                let nfixed: usize = rule.params.len();
                let mut j: usize = nfixed;
                while j < argc {
                    if j > nfixed {
                        let mut si: usize = 0;
                        while si < sep_emit.len() {
                            res.push(sep_emit[si].clone());
                            si += 1;
                        }
                    }
                    let mut ti: usize = bi + 2;
                    while ti < g_end {
                        let it: TokPos = body_r[ti].clone();
                        if tok_is_punct(&it.tok, Punct::Dollar) && ti + 1 < g_end {
                            let ip: TokPos = body_r[ti + 1].clone();
                            let nm: String = tok_ident(&ip.tok);
                            if !nm.is_empty() {
                                if nm == rule.rep_param {
                                    let rf: String = rule.rep_frag.clone();
                                    macro_push_arg_frag(&rf, ag_flat, ag_off, j, it.line, it.col, res);
                                    ti += 2;
                                    continue;
                                }
                                let fp: i32 = macro_param_pos(rule, &nm);
                                if fp >= 0 {
                                    let ff: String = rule.frags[fp as usize].clone();
                                    macro_push_arg_frag(
                                        &ff,
                                        ag_flat,
                                        ag_off,
                                        fp as usize,
                                        it.line,
                                        it.col,
                                        res,
                                    );
                                    ti += 2;
                                    continue;
                                }
                            }
                        }
                        res.push(it);
                        ti += 1;
                    }
                    j += 1;
                }
                bi = q + 1;
                continue;
            }
            let pn: String = tok_ident(&tpb.tok);
            let pi: i32 = macro_param_pos(rule, &pn);
            if pi >= 0 {
                let pf: String = rule.frags[pi as usize].clone();
                macro_push_arg_frag(&pf, ag_flat, ag_off, pi as usize, bt.line, bt.col, res);
                bi += 2;
                continue;
            }
        }
        res.push(bt);
        bi += 1;
    }
    Ok(())
}

fn delim_open(kind: u32) -> Punct {
    if kind == 1 {
        return Punct::LParen;
    }
    if kind == 2 {
        return Punct::LBracket;
    }
    Punct::LBrace
}

fn delim_close(kind: u32) -> Punct {
    if kind == 1 {
        return Punct::RParen;
    }
    if kind == 2 {
        return Punct::RBracket;
    }
    Punct::RBrace
}

fn macro_delim_kind(t: &Tok) -> u32 {
    if tok_is_punct(t, Punct::LParen) {
        return 1;
    }
    if tok_is_punct(t, Punct::LBracket) {
        return 2;
    }
    if tok_is_punct(t, Punct::LBrace) {
        return 3;
    }
    0
}

fn macro_delim_delta(t: &Tok) -> i32 {
    if tok_is_punct(t, Punct::LParen)
        || tok_is_punct(t, Punct::LBracket)
        || tok_is_punct(t, Punct::LBrace)
    {
        return 1;
    }
    if tok_is_punct(t, Punct::RParen)
        || tok_is_punct(t, Punct::RBracket)
        || tok_is_punct(t, Punct::RBrace)
    {
        return -1;
    }
    0
}

fn macro_find_close(toks: &Vec<TokPos>, open_idx: usize) -> i32 {
    let n: usize = toks.len();
    if open_idx >= n {
        return -1;
    }
    let mut depth: i32 = 1;
    let mut i: usize = open_idx + 1;
    while i < n {
        let tp: TokPos = toks[i].clone();
        depth += macro_delim_delta(&tp.tok);
        if depth == 0 {
            return i as i32;
        }
        i += 1;
    }
    -1
}

fn macro_nested_pat_shape(
    toks: &Vec<TokPos>,
    start: usize,
    outer_close: usize,
    p_out: &mut String,
    isep_out: &mut u32,
) -> bool {
    if start + 6 >= toks.len() {
        return false;
    }
    let t0: TokPos = toks[start].clone();
    let t1: TokPos = toks[start + 1].clone();
    if !tok_is_punct(&t0.tok, Punct::Dollar) || !tok_is_punct(&t1.tok, Punct::LParen) {
        return false;
    }
    let ic: i32 = macro_find_close(toks, start + 1);
    if ic < 0 {
        return false;
    }
    let inner_close: usize = ic as usize;
    if inner_close != start + 6 {
        return false;
    }
    let td0: TokPos = toks[start + 2].clone();
    if !tok_is_punct(&td0.tok, Punct::Dollar) {
        return false;
    }
    let t3: TokPos = toks[start + 3].clone();
    let pn: String = tok_ident(&t3.tok);
    let tc: TokPos = toks[start + 4].clone();
    let t5: TokPos = toks[start + 5].clone();
    let fk: String = tok_ident(&t5.tok);
    if pn.is_empty() || !tok_is_punct(&tc.tok, Punct::Colon) || fk.is_empty() {
        return false;
    }
    let mut q: usize = inner_close + 1;
    let mut isep: u32 = 3;
    if q < outer_close {
        let ts: TokPos = toks[q].clone();
        if tok_is_punct(&ts.tok, Punct::Comma) {
            isep = 1;
            q += 1;
        } else if tok_is_punct(&ts.tok, Punct::Semicolon) {
            isep = 2;
            q += 1;
        }
    }
    if q + 1 != outer_close {
        return false;
    }
    let tq: TokPos = toks[q].clone();
    if !tok_is_punct(&tq.tok, Punct::Star) && !tok_is_punct(&tq.tok, Punct::Plus) {
        return false;
    }
    *p_out = pn;
    *isep_out = isep;
    true
}

fn macro_nested_body_shape(
    body: &Vec<TokPos>,
    pre_out: &mut Vec<TokPos>,
    inner_out: &mut Vec<TokPos>,
    post_out: &mut Vec<TokPos>,
    isep_out: &mut u32,
    osep_out: &mut u32,
    pname_out: &mut String,
) -> bool {
    let bn: usize = body.len();
    let mut outer: usize = 0;
    let mut have_outer: bool = false;
    let mut i: usize = 0;
    while i + 1 < bn {
        let td: TokPos = body[i].clone();
        let tl: TokPos = body[i + 1].clone();
        if tok_is_punct(&td.tok, Punct::Dollar) && tok_is_punct(&tl.tok, Punct::LParen) {
            outer = i;
            have_outer = true;
            break;
        }
        i += 1;
    }
    if !have_outer {
        return false;
    }
    let oc: i32 = macro_find_close(body, outer + 1);
    if oc < 0 {
        return false;
    }
    let outer_close: usize = oc as usize;
    let mut inner: usize = 0;
    let mut have_inner: bool = false;
    let mut k: usize = outer + 2;
    while k + 1 < outer_close {
        let td: TokPos = body[k].clone();
        let tl: TokPos = body[k + 1].clone();
        if tok_is_punct(&td.tok, Punct::Dollar) && tok_is_punct(&tl.tok, Punct::LParen) {
            inner = k;
            have_inner = true;
            break;
        }
        k += 1;
    }
    if !have_inner {
        return false;
    }
    let ic: i32 = macro_find_close(body, inner + 1);
    if ic < 0 {
        return false;
    }
    let inner_close: usize = ic as usize;
    if inner_close <= inner + 2 || inner_close >= outer_close {
        return false;
    }
    let mut q: usize = inner_close + 1;
    let mut isep: u32 = 3;
    if q < outer_close {
        let ts: TokPos = body[q].clone();
        if tok_is_punct(&ts.tok, Punct::Comma) {
            isep = 1;
            q += 1;
        } else if tok_is_punct(&ts.tok, Punct::Semicolon) {
            isep = 2;
            q += 1;
        }
    }
    if q + 1 != outer_close {
        return false;
    }
    let tq: TokPos = body[q].clone();
    if !tok_is_punct(&tq.tok, Punct::Star) && !tok_is_punct(&tq.tok, Punct::Plus) {
        return false;
    }
    let mut q2: usize = outer_close + 1;
    let mut osep: u32 = 3;
    if q2 < bn {
        let ts2: TokPos = body[q2].clone();
        if tok_is_punct(&ts2.tok, Punct::Comma) {
            osep = 1;
            q2 += 1;
        } else if tok_is_punct(&ts2.tok, Punct::Semicolon) {
            osep = 2;
            q2 += 1;
        }
    }
    if q2 >= bn {
        return false;
    }
    let tq2: TokPos = body[q2].clone();
    if !tok_is_punct(&tq2.tok, Punct::Star) && !tok_is_punct(&tq2.tok, Punct::Plus) {
        return false;
    }
    q2 += 1;
    let mut pn: String = String::new();
    let mut z: usize = inner + 2;
    while z + 1 < inner_close {
        let td: TokPos = body[z].clone();
        if tok_is_punct(&td.tok, Punct::Dollar) {
            let tn1: TokPos = body[z + 1].clone();
            let nm: String = tok_ident(&tn1.tok);
            if !nm.is_empty() && pn.is_empty() {
                pn = nm;
            }
        }
        z += 1;
    }
    if pn.is_empty() {
        return false;
    }
    pre_out.clear();
    inner_out.clear();
    post_out.clear();
    let mut a: usize = 0;
    while a < outer {
        pre_out.push(body[a].clone());
        a += 1;
    }
    let mut b: usize = inner + 2;
    while b < inner_close {
        inner_out.push(body[b].clone());
        b += 1;
    }
    let mut c: usize = q2;
    while c < bn {
        post_out.push(body[c].clone());
        c += 1;
    }
    *isep_out = isep;
    *osep_out = osep;
    *pname_out = pn;
    true
}

fn macro_split_range(
    toks: &Vec<TokPos>,
    start: usize,
    end: usize,
    sep: u32,
    oflat: &mut Vec<TokPos>,
    ooff: &mut Vec<u32>,
) {
    oflat.clear();
    ooff.clear();
    ooff.push(0);
    let mut depth: i32 = 0;
    let mut i: usize = start;
    while i < end {
        let tp: TokPos = toks[i].clone();
        let mut is_sep: bool = false;
        if depth == 0 && sep == 1 && tok_is_punct(&tp.tok, Punct::Comma) {
            is_sep = true;
        }
        if depth == 0 && sep == 2 && tok_is_punct(&tp.tok, Punct::Semicolon) {
            is_sep = true;
        }
        if is_sep {
            ooff.push(oflat.len() as u32);
            i += 1;
            continue;
        }
        depth += macro_delim_delta(&tp.tok);
        oflat.push(tp);
        i += 1;
    }
}

fn macro_nested_sep_tok(sep: u32) -> TokPos {
    let mut p: Punct = Punct::Comma;
    if sep == 2 {
        p = Punct::Semicolon;
    }
    TokPos {
        tok: Tok::Punct(p),
        line: 1,
        col: 1,
    }
}

fn macro_nested_subst_range(
    body: &Vec<TokPos>,
    pname: &String,
    item_flat: &Vec<TokPos>,
    s0: usize,
    e0: usize,
    out: &mut Vec<TokPos>,
) {
    let bn: usize = body.len();
    let mut i: usize = 0;
    while i < bn {
        let tp: TokPos = body[i].clone();
        if i + 1 < bn && tok_is_punct(&tp.tok, Punct::Dollar) {
            let tn2: TokPos = body[i + 1].clone();
            let nm: String = tok_ident(&tn2.tok);
            if nm == *pname {
                let mut j: usize = s0;
                while j < e0 {
                    out.push(item_flat[j].clone());
                    j += 1;
                }
                i += 2;
                continue;
            }
        }
        out.push(tp);
        i += 1;
    }
}

fn macro_expand_nested_rule(rule: &MacroRule, args: &Vec<TokPos>, out: &mut Vec<TokPos>) -> bool {
    if !rule.nested {
        return false;
    }
    let mut gflat: Vec<TokPos> = Vec::new();
    let mut goff: Vec<u32> = Vec::new();
    macro_split_range(args, 0, args.len(), rule.n_outer_sep, &mut gflat, &mut goff);
    if goff.is_empty() {
        return false;
    }
    let mut pi: usize = 0;
    while pi < rule.n_body_pre.len() {
        out.push(rule.n_body_pre[pi].clone());
        pi += 1;
    }
    let ng: usize = goff.len();
    let mut gi: usize = 0;
    while gi < ng {
        let gs: usize = goff[gi] as usize;
        let mut ge: usize = gflat.len();
        if gi + 1 < ng {
            ge = goff[gi + 1] as usize;
        }
        if ge <= gs {
            return false;
        }
        let mut iflat: Vec<TokPos> = Vec::new();
        let mut ioff: Vec<u32> = Vec::new();
        macro_split_range(&gflat, gs, ge, rule.n_inner_sep, &mut iflat, &mut ioff);
        let ni: usize = ioff.len();
        let mut ii: usize = 0;
        while ii < ni {
            let is0: usize = ioff[ii] as usize;
            let mut ie: usize = iflat.len();
            if ii + 1 < ni {
                ie = ioff[ii + 1] as usize;
            }
            if ie <= is0 {
                return false;
            }
            macro_nested_subst_range(
                &rule.n_body_inner,
                &rule.n_param,
                &iflat,
                is0,
                ie,
                out,
            );
            if ii + 1 < ni && rule.n_body_inner_sep != 3 {
                let sp: TokPos = macro_nested_sep_tok(rule.n_body_inner_sep);
                out.push(sp);
            }
            ii += 1;
        }
        if gi + 1 < ng && rule.n_body_outer_sep != 3 {
            let sp2: TokPos = macro_nested_sep_tok(rule.n_body_outer_sep);
            out.push(sp2);
        }
        gi += 1;
    }
    let mut po: usize = 0;
    while po < rule.n_body_post.len() {
        out.push(rule.n_body_post[po].clone());
        po += 1;
    }
    true
}

fn expand_macros(toks: Vec<TokPos>) -> Result<Vec<TokPos>, ParseError> {
    let n: usize = toks.len();
    let mut defs: Vec<MacroDef> = Vec::new();
    let mut raw: Vec<TokPos> = Vec::with_capacity(n);
    let mut inv_counter: i32 = 0;
    let mut i: usize = 0;
    while i < n {
        let tp: TokPos = toks[i].clone();
        let nm0: String = tok_ident(&tp.tok);
        if nm0 == "macro_rules" && i + 3 < n {
            let tp1: TokPos = toks[i + 1].clone();
            let t1: Tok = tp1.tok;
            let tp2m: TokPos = toks[i + 2].clone();
            let t2: Tok = tp2m.tok;
            let tp3: TokPos = toks[i + 3].clone();
            let t3: Tok = tp3.tok;
            if tok_is_punct(&t1, Punct::Not) && tok_is_punct(&t3, Punct::LBrace) {
                let dname: String = tok_ident(&t2);
                if dname.is_empty() {
                    return Err(ParseError {
                        msg: String::from("macro_rules!: makro-name erwartet"),
                        line: tp.line,
                        col: tp.col,
                    });
                }
                let mut j: usize = i + 4;
                let mut rules: Vec<MacroRule> = Vec::new();
                let mut closed: bool = false;
                while j < n {
                    let tj: TokPos = toks[j].clone();
                    if tok_is_punct(&tj.tok, Punct::RBrace) {
                        j += 1;
                        closed = true;
                        break;
                    }
                    if tok_is_punct(&tj.tok, Punct::Semicolon) {
                        j += 1;
                        continue;
                    }
                    if !tok_is_punct(&tj.tok, Punct::LParen) {
                        j += 1;
                        continue;
                    }
                    let mut params: Vec<String> = Vec::new();
                    let mut frags: Vec<String> = Vec::new();
                    let mut rep: u32 = 0;
                    let mut rep_plus: bool = false;
                    let mut rep_param: String = String::new();
                    let mut rep_frag: String = String::new();
                    let mut nested_pat: bool = false;
                    let mut n_param: String = String::new();
                    let mut n_inner_sep: u32 = 3;
                    let mut n_outer_sep: u32 = 3;
                    j += 1;
                    let pat_start: usize = j;
                    let mut depth: i32 = 1;
                    while j < n && depth > 0 {
                        let tp2: TokPos = toks[j].clone();
                        if tok_is_punct(&tp2.tok, Punct::Dollar) && j + 1 < n {
                            let tpn: TokPos = toks[j + 1].clone();
                            if tok_is_punct(&tpn.tok, Punct::LParen) {
                                if rep != 0 {
                                    return Err(ParseError {
                                        msg: String::from("macro_rules!: mehrere repetitionen pro regel nicht unterstützt"),
                                        line: tp2.line,
                                        col: tp2.col,
                                    });
                                }
                                let mut gd: i32 = 0;
                                let mut gc: usize = j + 1;
                                let mut g_end: usize = j + 1;
                                while gc < n {
                                    let tg: TokPos = toks[gc].clone();
                                    if tok_is_punct(&tg.tok, Punct::LParen) {
                                        gd += 1;
                                        gc += 1;
                                        continue;
                                    }
                                    if tok_is_punct(&tg.tok, Punct::RParen) {
                                        gd -= 1;
                                        if gd == 0 {
                                            g_end = gc;
                                            break;
                                        }
                                        gc += 1;
                                        continue;
                                    }
                                    gc += 1;
                                }
                                if gd != 0 {
                                    return Err(ParseError {
                                        msg: String::from("macro_rules!: repetition ohne ')'"),
                                        line: tp2.line,
                                        col: tp2.col,
                                    });
                                }
                                if macro_nested_pat_shape(
                                    &toks,
                                    j + 2,
                                    g_end,
                                    &mut n_param,
                                    &mut n_inner_sep,
                                ) {
                                    nested_pat = true;
                                }
                                let mut gname: String = String::new();
                                let mut gi2: usize = j + 2;
                                while gi2 < g_end {
                                    let tg3: TokPos = toks[gi2].clone();
                                    if tok_is_punct(&tg3.tok, Punct::Dollar) && gi2 + 1 < n {
                                        let tg4: TokPos = toks[gi2 + 1].clone();
                                        let gn: String = tok_ident(&tg4.tok);
                                        if !gn.is_empty() {
                                            if gname.is_empty() {
                                                gname = gn;
                                            } else if gname != gn {
                                                return Err(ParseError {
                                                    msg: String::from("macro_rules!: repetition mit mehreren metavariablen nicht unterstützt"),
                                                    line: tg3.line,
                                                    col: tg3.col,
                                                });
                                            }
                                            gi2 += 2;
                                            let mut is_col: bool = false;
                                            if gi2 < n {
                                                let tg5: TokPos = toks[gi2].clone();
                                                if tok_is_punct(&tg5.tok, Punct::Colon) {
                                                    is_col = true;
                                                }
                                            }
                                            if is_col {
                                                if gi2 + 1 < n {
                                                    let tk0: TokPos = toks[gi2 + 1].clone();
                                                    let kd0: String = tok_ident(&tk0.tok);
                                                    if !kd0.is_empty() {
                                                        rep_frag = kd0;
                                                    }
                                                }
                                                gi2 += 2;
                                            }
                                            continue;
                                        }
                                    }
                                    gi2 += 1;
                                }
                                if gname.is_empty() {
                                    return Err(ParseError {
                                        msg: String::from("macro_rules!: repetition ohne metavariable"),
                                        line: tp2.line,
                                        col: tp2.col,
                                    });
                                }
                                let mut gq: usize = g_end + 1;
                                let mut sepk: u32 = 3;
                                if gq < n {
                                    let ts: TokPos = toks[gq].clone();
                                    if tok_is_punct(&ts.tok, Punct::Comma) {
                                        sepk = 1;
                                        gq += 1;
                                    } else if tok_is_punct(&ts.tok, Punct::Semicolon) {
                                        sepk = 2;
                                        gq += 1;
                                    }
                                }
                                if gq < n {
                                    let ts2: TokPos = toks[gq].clone();
                                    if tok_is_punct(&ts2.tok, Punct::Star) {
                                        rep = sepk;
                                        rep_param = gname;
                                        if nested_pat {
                                            n_outer_sep = sepk;
                                            rep = 0;
                                        }
                                        j = gq + 1;
                                        continue;
                                    }
                                    if tok_is_punct(&ts2.tok, Punct::Plus) {
                                        rep = sepk;
                                        rep_plus = true;
                                        rep_param = gname;
                                        if nested_pat {
                                            n_outer_sep = sepk;
                                            rep = 0;
                                        }
                                        j = gq + 1;
                                        continue;
                                    }
                                }
                                return Err(ParseError {
                                    msg: String::from("macro_rules!: repetition braucht '*'"),
                                    line: tp2.line,
                                    col: tp2.col,
                                });
                            }
                        }
                        if tok_is_punct(&tp2.tok, Punct::LParen) {
                            depth += 1;
                            j += 1;
                            continue;
                        }
                        if tok_is_punct(&tp2.tok, Punct::RParen) {
                            depth -= 1;
                            j += 1;
                            continue;
                        }
                        if tok_is_punct(&tp2.tok, Punct::Dollar) && j + 1 < n {
                            let tpn2: TokPos = toks[j + 1].clone();
                            let pn: String = tok_ident(&tpn2.tok);
                            if !pn.is_empty() {
                                params.push(pn);
                                j += 2;
                                let mut is_colon: bool = false;
                                if j < n {
                                    let tc0: TokPos = toks[j].clone();
                                    if tok_is_punct(&tc0.tok, Punct::Colon) {
                                        is_colon = true;
                                    }
                                }
                                let mut fkind: String = String::new();
                                if is_colon {
                                    if j + 1 < n {
                                        let tk1: TokPos = toks[j + 1].clone();
                                        fkind = tok_ident(&tk1.tok);
                                    }
                                    j += 2;
                                }
                                frags.push(fkind);
                                continue;
                            }
                        }
                        j += 1;
                    }
                    let mut pat: Vec<TokPos> = Vec::new();
                    let mut pat_end: usize = j;
                    if pat_end > pat_start {
                        pat_end -= 1;
                    }
                    let mut pq: usize = pat_start;
                    while pq < pat_end && pq < n {
                        pat.push(toks[pq].clone());
                        pq += 1;
                    }
                    let mut is_arrow: bool = false;
                    if j < n {
                        let ta0: TokPos = toks[j].clone();
                        if tok_is_punct(&ta0.tok, Punct::FatArrow) {
                            is_arrow = true;
                        }
                    }
                    if is_arrow {
                        j += 1;
                    }
                    let mut is_body: bool = false;
                    if j < n {
                        let tb0: TokPos = toks[j].clone();
                        if tok_is_punct(&tb0.tok, Punct::LBrace) {
                            is_body = true;
                        }
                    }
                    if is_body {
                        j += 1;
                        let mut body: Vec<TokPos> = Vec::new();
                        let mut bd: i32 = 1;
                        while j < n && bd > 0 {
                            let tb: TokPos = toks[j].clone();
                            if tok_is_punct(&tb.tok, Punct::LBrace) {
                                bd += 1;
                                body.push(tb);
                                j += 1;
                                continue;
                            }
                            if tok_is_punct(&tb.tok, Punct::RBrace) {
                                bd -= 1;
                                if bd > 0 {
                                    body.push(tb);
                                }
                                j += 1;
                                continue;
                            }
                            body.push(tb);
                            j += 1;
                        }
                        let mut bpre: Vec<TokPos> = Vec::new();
                        let mut binner: Vec<TokPos> = Vec::new();
                        let mut bpost: Vec<TokPos> = Vec::new();
                        let mut bisep: u32 = 3;
                        let mut bosep: u32 = 3;
                        let mut bpname: String = String::new();
                        let body_nested: bool = macro_nested_body_shape(
                            &body,
                            &mut bpre,
                            &mut binner,
                            &mut bpost,
                            &mut bisep,
                            &mut bosep,
                            &mut bpname,
                        );
                        let mut fvi: usize = 0;
                        while fvi < frags.len() {
                            let f0: String = frags[fvi].clone();
                            if f0.is_empty() {
                                return Err(ParseError {
                                    msg: format!(
                                        "macro_rules! '{}': parameter {} braucht ein fragment (z.b. ':expr')",
                                        dname,
                                        fvi + 1
                                    ),
                                    line: tp.line,
                                    col: tp.col,
                                });
                            }
                            fvi += 1;
                        }
                        if rep != 0 && rep_frag.is_empty() {
                            return Err(ParseError {
                                msg: format!(
                                    "macro_rules! '{}': repetition braucht ein fragment (z.b. ':expr')",
                                    dname
                                ),
                                line: tp.line,
                                col: tp.col,
                            });
                        }
                        let mut is_nested: bool = false;
                        if nested_pat && body_nested && bpname == n_param {
                            is_nested = true;
                        }
                        rules.push(MacroRule {
                            params,
                            pat,
                            body,
                            rep,
                            rep_plus,
                            rep_param,
                            frags,
                            rep_frag,
                            nested: is_nested,
                            n_param,
                            n_inner_sep,
                            n_outer_sep,
                            n_body_pre: bpre,
                            n_body_inner: binner,
                            n_body_post: bpost,
                            n_body_inner_sep: bisep,
                            n_body_outer_sep: bosep,
                        });
                        continue;
                    }
                }
                if !closed {
                    return Err(ParseError {
                        msg: format!("macro_rules! '{dname}': '}}' fehlt"),
                        line: tp.line,
                        col: tp.col,
                    });
                }
                defs.push(MacroDef { name: dname, rules });
                i = j;
                continue;
            }
        }
        raw.push(tp);
        i += 1;
    }
    if defs.is_empty() {
        return Ok(raw);
    }
    let mut cur: Vec<TokPos> = raw;
    let mut rounds: usize = 0;
    while rounds < 8 {
        let mut changed: bool = false;
        let mut res: Vec<TokPos> = Vec::with_capacity(cur.len());
        let mut k: usize = 0;
        while k < cur.len() {
            let tk0: TokPos = cur[k].clone();
            let nm0: String = tok_ident(&tk0.tok);
            let expanded: bool = false;
            let mut is_bang: bool = false;
            if k + 2 < cur.len() {
                let tb1: TokPos = cur[k + 1].clone();
                if tok_is_punct(&tb1.tok, Punct::Not) {
                    is_bang = true;
                }
            }
            if !nm0.is_empty() && k + 2 < cur.len() && is_bang {
                let tpd: TokPos = cur[k + 2].clone();
                let kind: u32 = macro_delim_kind(&tpd.tok);
                if kind > 0 && !macro_builtin(&nm0) {
                    let di: i32 = macro_def_idx(&defs, &nm0);
                    if di < 0 {
                        return Err(ParseError {
                            msg: format!("unbekanntes makro '{nm0}' (nicht definiert)"),
                            line: tk0.line,
                            col: tk0.col,
                        });
                    }
                    let op: Punct = delim_open(kind);
                    let cl: Punct = delim_close(kind);
                    let mut j: usize = k + 3;
                    let mut depth: i32 = 1;
                    let mut arg_toks: Vec<TokPos> = Vec::new();
                    while j < cur.len() && depth > 0 {
                        let ta: TokPos = cur[j].clone();
                        if tok_is_punct(&ta.tok, op) {
                            depth += 1;
                            arg_toks.push(ta);
                            j += 1;
                            continue;
                        }
                        if tok_is_punct(&ta.tok, cl) {
                            depth -= 1;
                            if depth > 0 {
                                arg_toks.push(ta);
                            }
                            j += 1;
                            continue;
                        }
                        arg_toks.push(ta);
                        j += 1;
                    }
                    if depth != 0 {
                        return Err(ParseError {
                            msg: format!("makro '{nm0}': klammer nicht geschlossen"),
                            line: tk0.line,
                            col: tk0.col,
                        });
                    }
                    let dibn: usize = di as usize;
                    let dcur_n: MacroDef = defs[dibn].clone();
                    let mut nri: i32 = -1;
                    let mut nrj: usize = 0;
                    while nrj < dcur_n.rules.len() {
                        if dcur_n.rules[nrj].nested {
                            nri = nrj as i32;
                            break;
                        }
                        nrj += 1;
                    }
                    if nri >= 0 {
                        let rrn: MacroRule = dcur_n.rules[nri as usize].clone();
                        let mut nout: Vec<TokPos> = Vec::new();
                        let nres: bool = macro_expand_nested_rule(&rrn, &arg_toks, &mut nout);
                        if nres {
                            for t0 in nout.into_iter() {
                                res.push(t0);
                            }
                            changed = true;
                            k = j;
                            continue;
                        }
                    }
                    let mut has_com: bool = false;
                    let mut has_semi: bool = false;
                    let mut dsep: i32 = 0;
                    let mut si2: usize = 0;
                    while si2 < arg_toks.len() {
                        let tt: TokPos = arg_toks[si2].clone();
                        if tok_is_punct(&tt.tok, Punct::LParen)
                            || tok_is_punct(&tt.tok, Punct::LBracket)
                            || tok_is_punct(&tt.tok, Punct::LBrace)
                        {
                            dsep += 1;
                        } else if tok_is_punct(&tt.tok, Punct::RParen)
                            || tok_is_punct(&tt.tok, Punct::RBracket)
                            || tok_is_punct(&tt.tok, Punct::RBrace)
                        {
                            dsep -= 1;
                        } else if dsep == 0 {
                            if tok_is_punct(&tt.tok, Punct::Comma) {
                                has_com = true;
                            }
                            if tok_is_punct(&tt.tok, Punct::Semicolon) {
                                has_semi = true;
                            }
                        }
                        si2 += 1;
                    }
                    if has_com && has_semi {
                        return Err(ParseError {
                            msg: format!(
                                "makro '{nm0}': gemischte argument-trenner (',' und ';') nicht unterstützt"
                            ),
                            line: tk0.line,
                            col: tk0.col,
                        });
                    }
                    let use_semi: bool = has_semi;
                    let msp: MacroSplit = macro_split_args(&arg_toks, use_semi);
                    let argc: usize = msp.argc;
                    let dib: usize = di as usize;
                    let dcur: MacroDef = defs[dib].clone();
                    let mut rule_i: i32 = -1;
                    let mut mflat: Vec<TokPos> = Vec::new();
                    let mut moff: Vec<u32> = Vec::new();
                    let mut margc: usize = 0;
                    let mut ri: usize = 0;
                    while ri < dcur.rules.len() {
                        let rr: MacroRule = dcur.rules[ri].clone();
                        let mm: Option<MacroMatch> = macro_match_rule(&rr, &arg_toks);
                        if let Some(mv) = mm {
                            rule_i = ri as i32;
                            mflat = mv.flat;
                            moff = mv.off;
                            margc = mv.argc;
                            break;
                        }
                        ri += 1;
                    }
                    if rule_i < 0 {
                        rule_i = macro_rule_idx(&dcur, argc, use_semi);
                        mflat = msp.flat.clone();
                        moff = msp.off.clone();
                        margc = argc;
                    }
                    if rule_i < 0 {
                        return Err(ParseError {
                            msg: format!(
                                "makro '{nm0}': {} argument(e) passen zu keiner regel",
                                argc
                            ),
                            line: tk0.line,
                            col: tk0.col,
                        });
                    }
                    let rule: MacroRule = dcur.rules[rule_i as usize].clone();
                    macro_validate_frags(
                        &rule, &mflat, &moff, margc, &nm0, tk0.line, tk0.col,
                    )?;
                    macro_expand_body(
                        &rule, &mflat, &moff, margc, inv_counter, &mut res,
                    )?;
                    inv_counter += 1;
                    changed = true;
                    k = j;
                    continue;
                }
            }
            if !expanded {
                res.push(tk0);
                k += 1;
            }
        }
        cur = res;
        if !changed {
            break;
        }
        rounds += 1;
    }
    Ok(cur)
}

fn toks_has_ident(toks: &Vec<TokPos>, name: &str) -> bool {
    let mut i: usize = 0;
    while i < toks.len() {
        let tp: TokPos = toks[i].clone();
        if let Tok::Ident(n) = &tp.tok {
            if n == name {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn tok_is_ident_t(t: &Tok, s: &str) -> bool {
    if let Tok::Ident(n) = t {
        return n == s;
    }
    false
}

fn tok_is_punct_t(t: &Tok, p: Punct) -> bool {
    if let Tok::Punct(q) = t {
        return *q == p;
    }
    false
}

fn future_inner_end(toks: &Vec<TokPos>, start: usize) -> i32 {
    let n: usize = toks.len();
    if start >= n {
        return -1;
    }
    let s0: TokPos = toks[start].clone();
    if !tok_is_ident_t(&s0.tok, "Output") {
        return -1;
    }
    if start + 1 >= n {
        return -1;
    }
    let s1: TokPos = toks[start + 1].clone();
    if !tok_is_punct_t(&s1.tok, Punct::Assign) {
        return -1;
    }
    let mut i: usize = start + 2;
    let mut depth: i32 = 0;
    while i < n {
        let tp: TokPos = toks[i].clone();
        if let Tok::Punct(p) = tp.tok {
            if p == Punct::Lt {
                depth += 1;
            } else if p == Punct::Gt {
                if depth == 0 {
                    return i as i32;
                }
                depth -= 1;
            } else if p == Punct::Shr {
                if depth <= 1 {
                    return i as i32;
                }
                depth -= 2;
            }
        }
        i += 1;
    }
    -1
}

fn tok_is_kw_m(t: &Tok, k: Kw) -> bool {
    if let Tok::Kw(q) = t {
        return *q == k;
    }
    false
}

fn tok_is_ident_m(t: &Tok, s: &str) -> bool {
    if let Tok::Ident(n) = t {
        return n == s;
    }
    false
}

fn tok_is_punct_m(t: &Tok, p: Punct) -> bool {
    if let Tok::Punct(q) = t {
        return *q == p;
    }
    false
}

fn assoc_find_key(keys: &Vec<String>, ty: &String, name: &String) -> i32 {
    let key: String = format!("{ty}::{name}");
    let mut i: usize = 0;
    while i < keys.len() {
        if keys[i] == key {
            return i as i32;
        }
        i += 1;
    }
    -1
}

fn assoc_resolve(
    keys: &Vec<String>,
    astart: &Vec<u32>,
    aend: &Vec<u32>,
    flat: &Vec<TokPos>,
    ty: &String,
    name: &String,
    depth: i32,
) -> Vec<TokPos> {
    let mut out: Vec<TokPos> = Vec::new();
    if depth <= 0 {
        return out;
    }
    let k0: i32 = assoc_find_key(keys, ty, name);
    if k0 < 0 {
        return out;
    }
    let ki: usize = k0 as usize;
    let s0: u32 = astart[ki];
    let e0: u32 = aend[ki];
    let mut i: usize = s0 as usize;
    while i < e0 as usize {
        let tpf_i: TokPos = flat[i].clone();
        let tc: Tok = tpf_i.tok;
        let mut handled: bool = false;
        if tok_is_ident_m(&tc, "Self") && i + 2 < e0 as usize {
            let tpf_p1: TokPos = flat[i + 1].clone();
            let p1: Tok = tpf_p1.tok;
            if tok_is_punct_m(&p1, Punct::PathSep) {
                let tpf_n2: TokPos = flat[i + 2].clone();
                let n2: Tok = tpf_n2.tok;
                if let Tok::Ident(nm2) = &n2 {
                    let sub: Vec<TokPos> =
                        assoc_resolve(keys, astart, aend, flat, ty, nm2, depth - 1);
                    if !sub.is_empty() {
                        for sp in sub.into_iter() {
                            out.push(sp);
                        }
                        i += 3;
                        handled = true;
                    }
                }
            }
        }
        if !handled && tok_is_ident_m(&tc, "Self") {
            let mut tp: TokPos = flat[i].clone();
            tp.tok = Tok::Ident(ty.clone());
            out.push(tp);
            i += 1;
            handled = true;
        }
        if !handled {
            out.push(flat[i].clone());
            i += 1;
        }
    }
    out
}

fn norm_dyn_params(toks: Vec<TokPos>) -> Vec<TokPos> {
    let n: usize = toks.len();
    let mut out: Vec<TokPos> = Vec::with_capacity(n);
    let mut counter: i32 = 0;
    let mut i: usize = 0;
    while i < n {
        let tp0: TokPos = toks[i].clone();
        let t0: Tok = tp0.tok;
        out.push(toks[i].clone());
        i += 1;
        if !tok_is_kw_m(&t0, Kw::Fn) {
            continue;
        }
        while i < n {
            let tp: TokPos = toks[i].clone();
            let tc: Tok = tp.tok;
            out.push(toks[i].clone());
            i += 1;
            if tok_is_punct_m(&tc, Punct::LParen) {
                break;
            }
        }
        let mut depth: i32 = 1;
        while i < n && depth > 0 {
            let tp: TokPos = toks[i].clone();
            let tc: Tok = tp.tok;
            let mut is_open: bool = false;
            let mut is_close: bool = false;
            if tok_is_punct_m(&tc, Punct::LParen) {
                is_open = true;
            }
            if tok_is_punct_m(&tc, Punct::RParen) {
                is_close = true;
            }
            let mut done: bool = false;
            if !is_close {
                let mut j: usize = i;
                let mut is_mutref: bool = false;
                let tpj: TokPos = toks[j].clone();
                let tj: Tok = tpj.tok;
                if tok_is_punct_m(&tj, Punct::Amp) {
                    j += 1;
                    if j < n {
                        let tpjm: TokPos = toks[j].clone();
                        let tjm: Tok = tpjm.tok;
                        if tok_is_kw_m(&tjm, Kw::Mut) {
                            is_mutref = true;
                            j += 1;
                        }
                    }
                }
                let mut is_dyn: bool = false;
                if j + 1 < n {
                    let tpd: TokPos = toks[j].clone();
                    let td: Tok = tpd.tok;
                    if tok_is_ident_m(&td, "dyn") {
                        let tpt: TokPos = toks[j + 1].clone();
                        let tt: Tok = tpt.tok;
                        let mut t_ok: bool = false;
                        if let Tok::Ident(tn) = &tt {
                            if !tn.is_empty() {
                                t_ok = true;
                            }
                        }
                        let after: usize = j + 2;
                        if t_ok && after < n {
                            let tpa: TokPos = toks[after].clone();
                            let ta: Tok = tpa.tok;
                            if tok_is_punct_m(&ta, Punct::Comma)
                                || tok_is_punct_m(&ta, Punct::RParen)
                            {
                                is_dyn = true;
                            }
                        }
                    }
                }
                if is_dyn {
                    let mut nm: String = format!("__dyn{}", counter);
                    if is_mutref {
                        nm = format!("__dynm{}", counter);
                    }
                    counter += 1;
                    let mut ntp: TokPos = toks[i].clone();
                    ntp.tok = Tok::Ident(nm);
                    out.push(ntp);
                    i = j + 2;
                    done = true;
                }
                if !done && i + 4 < n {
                    let tb0: TokPos = toks[i].clone();
                    let t0b: Tok = tb0.tok;
                    if tok_is_ident_m(&t0b, "Box") {
                        let tb1: TokPos = toks[i + 1].clone();
                        let t1b: Tok = tb1.tok;
                        let tb2: TokPos = toks[i + 2].clone();
                        let t2b: Tok = tb2.tok;
                        let tb3: TokPos = toks[i + 3].clone();
                        let t3b: Tok = tb3.tok;
                        let tb4: TokPos = toks[i + 4].clone();
                        let t4b: Tok = tb4.tok;
                        let is_lt: bool = tok_is_punct_m(&t1b, Punct::Lt);
                        let is_dyn2: bool = tok_is_ident_m(&t2b, "dyn");
                        let mut t_ok2: bool = false;
                        if let Tok::Ident(tn2) = &t3b {
                            if !tn2.is_empty() {
                                t_ok2 = true;
                            }
                        }
                        let gt: bool = tok_is_punct_m(&t4b, Punct::Gt);
                        let shr: bool = tok_is_punct_m(&t4b, Punct::Shr);
                        if is_lt && is_dyn2 && t_ok2 && (gt || shr) {
                            let nm2: String = format!("__dynb{}", counter);
                            counter += 1;
                            let mut ntp2: TokPos = toks[i].clone();
                            ntp2.tok = Tok::Ident(nm2);
                            out.push(ntp2);
                            if shr {
                                let mut g2: TokPos = toks[i + 4].clone();
                                g2.tok = Tok::Punct(Punct::Gt);
                                out.push(g2);
                            }
                            i = i + 5;
                            done = true;
                        }
                    }
                }
            }
            if !done {
                if is_open {
                    depth += 1;
                }
                if is_close {
                    depth -= 1;
                }
                out.push(toks[i].clone());
                i += 1;
            }
        }
    }
    out
}

fn norm_assoc_types(toks: Vec<TokPos>) -> Vec<TokPos> {
    let n: usize = toks.len();
    let mut out: Vec<TokPos> = Vec::with_capacity(n);
    let mut keys: Vec<String> = Vec::new();
    let mut astart: Vec<u32> = Vec::new();
    let mut aend: Vec<u32> = Vec::new();
    let mut flat: Vec<TokPos> = Vec::new();
    let mut stack_ty: Vec<String> = Vec::new();
    let mut stack_dp: Vec<i32> = Vec::new();
    let mut pending_ty: String = String::new();
    let mut depth: i32 = 0;
    let mut i: usize = 0;
    while i < n {
        let tpt_i: TokPos = toks[i].clone();
        let tc: Tok = tpt_i.tok;
        if tok_is_kw_m(&tc, Kw::Impl) {
            let mut j: usize = i + 1;
            let mut gd: i32 = 0;
            let mut found: bool = false;
            while j < n {
                let tpt_j: TokPos = toks[j].clone();
                let tj: Tok = tpt_j.tok;
                if let Tok::Punct(p) = &tj {
                    if *p == Punct::Lt {
                        gd += 1;
                    }
                    if *p == Punct::Gt {
                        gd -= 1;
                    }
                    if *p == Punct::Shr {
                        gd -= 2;
                    }
                    if gd <= 0 && (*p == Punct::LBrace || *p == Punct::Semicolon) {
                        break;
                    }
                }
                if tok_is_kw_m(&tj, Kw::For) && gd <= 0 {
                    found = true;
                    break;
                }
                j += 1;
            }
            if found {
                let mut k: usize = j + 1;
                let mut last_nm: String = String::new();
                while k < n {
                    let tpt_k: TokPos = toks[k].clone();
                    let tk: Tok = tpt_k.tok;
                    let mut stop: bool = false;
                    if let Tok::Punct(p) = &tk {
                        if *p == Punct::Lt || *p == Punct::LBrace || *p == Punct::Semicolon {
                            stop = true;
                        }
                    }
                    if tok_is_ident_m(&tk, "where") {
                        stop = true;
                    }
                    if stop {
                        break;
                    }
                    if let Tok::Ident(nmk) = &tk {
                        last_nm = nmk.clone();
                    }
                    k += 1;
                }
                if !last_nm.is_empty() {
                    pending_ty = last_nm;
                }
            } else {
                let mut k2: usize = i + 1;
                let mut last2: String = String::new();
                while k2 < n {
                    let tpt_k2: TokPos = toks[k2].clone();
                    let tk2: Tok = tpt_k2.tok;
                    let mut stop2: bool = false;
                    if let Tok::Punct(p2) = &tk2 {
                        if *p2 == Punct::Lt || *p2 == Punct::LBrace || *p2 == Punct::Semicolon {
                            stop2 = true;
                        }
                    }
                    if tok_is_ident_m(&tk2, "where") {
                        stop2 = true;
                    }
                    if stop2 {
                        break;
                    }
                    if let Tok::Ident(nmk2) = &tk2 {
                        last2 = nmk2.clone();
                    }
                    k2 += 1;
                }
                if !last2.is_empty() {
                    pending_ty = last2;
                }
            }
        }
        if let Tok::Punct(p) = &tc {
            if *p == Punct::LBrace {
                depth += 1;
                if !pending_ty.is_empty() {
                    stack_ty.push(pending_ty.clone());
                    stack_dp.push(depth);
                    pending_ty = String::new();
                }
            } else if *p == Punct::RBrace {
                depth -= 1;
                while !stack_dp.is_empty() {
                    let top: i32 = stack_dp[stack_dp.len() - 1];
                    if top > depth {
                        let nl0: usize = stack_dp.len() - 1;
                        stack_dp.truncate(nl0);
                        stack_ty.truncate(nl0);
                    } else {
                        break;
                    }
                }
            }
        }
        let mut did_type: bool = false;
        if !stack_ty.is_empty() && tok_is_ident_m(&tc, "type") {
            let top: i32 = stack_dp[stack_dp.len() - 1];
            if top == depth && i + 3 < n {
                let tpt_t1: TokPos = toks[i + 1].clone();
                let t1: Tok = tpt_t1.tok;
                let tpt_t2: TokPos = toks[i + 2].clone();
                let t2: Tok = tpt_t2.tok;
                let mut is_assign: bool = false;
                if let Tok::Ident(nm1) = &t1 {
                    if tok_is_punct_m(&t2, Punct::Assign) {
                        let mut e: usize = i + 3;
                        let mut gd3: i32 = 0;
                        while e < n {
                            let tpt_e: TokPos = toks[e].clone();
                            let te: Tok = tpt_e.tok;
                            if let Tok::Punct(p) = &te {
                                if *p == Punct::Lt {
                                    gd3 += 1;
                                }
                                if *p == Punct::Gt {
                                    gd3 -= 1;
                                }
                                if *p == Punct::Shr {
                                    gd3 -= 2;
                                }
                                if *p == Punct::Semicolon && gd3 <= 0 {
                                    break;
                                }
                            }
                            e += 1;
                        }
                        if e < n {
                            let ty0: String = stack_ty[stack_ty.len() - 1].clone();
                            let nm0: String = nm1.clone();
                            keys.push(format!("{ty0}::{nm0}"));
                            astart.push(flat.len() as u32);
                            let mut c: usize = i + 3;
                            while c < e {
                                flat.push(toks[c].clone());
                                c += 1;
                            }
                            aend.push(flat.len() as u32);
                            is_assign = true;
                        }
                    }
                }
                if is_assign {
                    did_type = true;
                }
            }
        }
        if !did_type && !stack_ty.is_empty() && tok_is_ident_m(&tc, "Self") && i + 2 < n {
            let tpt_p1: TokPos = toks[i + 1].clone();
            let p1: Tok = tpt_p1.tok;
            if tok_is_punct_m(&p1, Punct::PathSep) {
                let tpt_n2: TokPos = toks[i + 2].clone();
                let n2: Tok = tpt_n2.tok;
                let mut nm2: String = String::new();
                if let Tok::Ident(nm3) = &n2 {
                    nm2 = nm3.clone();
                }
                if !nm2.is_empty() {
                    let ty0: String = stack_ty[stack_ty.len() - 1].clone();
                    let sub: Vec<TokPos> =
                        assoc_resolve(&keys, &astart, &aend, &flat, &ty0, &nm2, 4);
                    if !sub.is_empty() {
                        for sp in sub.into_iter() {
                            out.push(sp);
                        }
                        i += 3;
                        continue;
                    }
                    let ty1: String = stack_ty[stack_ty.len() - 1].clone();
                    let mut tp1: TokPos = toks[i].clone();
                    tp1.tok = Tok::Ident(ty1);
                    out.push(tp1);
                    i += 1;
                    continue;
                }
            }
        }
        if !did_type && !stack_ty.is_empty() && tok_is_ident_m(&tc, "Self") {
            let mut psep: bool = false;
            if i + 1 < n {
                let tpt_p1b: TokPos = toks[i + 1].clone();
                let p1: Tok = tpt_p1b.tok;
                if tok_is_punct_m(&p1, Punct::PathSep) {
                    psep = true;
                }
            }
            if !psep {
                let ty0: String = stack_ty[stack_ty.len() - 1].clone();
                let mut tp: TokPos = toks[i].clone();
                tp.tok = Tok::Ident(ty0);
                out.push(tp);
                i += 1;
                continue;
            }
        }
        out.push(toks[i].clone());
        i += 1;
    }
    out
}

fn norm_future_types(toks: Vec<TokPos>) -> Vec<TokPos> {
    let n: usize = toks.len();
    let mut out: Vec<TokPos> = Vec::with_capacity(n);
    let mut i: usize = 0;
    while i < n {
        let mut done: bool = false;
        if i + 4 < n {
            let t0: TokPos = toks[i].clone();
            let t1: TokPos = toks[i + 1].clone();
            let t2: TokPos = toks[i + 2].clone();
            let t3: TokPos = toks[i + 3].clone();
            let t4: TokPos = toks[i + 4].clone();
            let is_box: bool = tok_is_ident_t(&t0.tok, "Box")
                && tok_is_punct_t(&t1.tok, Punct::Lt)
                && tok_is_ident_t(&t2.tok, "dyn")
                && tok_is_ident_t(&t3.tok, "Future")
                && tok_is_punct_t(&t4.tok, Punct::Lt);
            if is_box {
                let e: i32 = future_inner_end(&toks, i + 5);
                if e > 0 {
                    let ei: usize = e as usize;
                    let mut after: usize = ei + 1;
                    let mut ok_close: bool = false;
                    let te: TokPos = toks[ei].clone();
                    if tok_is_punct_t(&te.tok, Punct::Shr) {
                        ok_close = true;
                    } else if ei + 1 < n {
                        let te1: TokPos = toks[ei + 1].clone();
                        if tok_is_punct_t(&te1.tok, Punct::Gt) {
                            ok_close = true;
                            after = ei + 2;
                        } else if tok_is_punct_t(&te1.tok, Punct::Shr) {
                            ok_close = true;
                            after = ei + 2;
                        }
                    }
                    if ok_close {
                        let mut k: usize = i + 7;
                        while k < ei {
                            out.push(toks[k].clone());
                            k += 1;
                        }
                        i = after;
                        done = true;
                    }
                }
            }
        }
        if !done && i + 3 < n {
            let d0: TokPos = toks[i].clone();
            let d1: TokPos = toks[i + 1].clone();
            let d2: TokPos = toks[i + 2].clone();
            let is_dyn: bool = tok_is_ident_t(&d0.tok, "dyn")
                && tok_is_ident_t(&d1.tok, "Future")
                && tok_is_punct_t(&d2.tok, Punct::Lt);
            if is_dyn {
                let e: i32 = future_inner_end(&toks, i + 3);
                if e > 0 {
                    let ei: usize = e as usize;
                    let mut k: usize = i + 5;
                    while k < ei {
                        out.push(toks[k].clone());
                        k += 1;
                    }
                    i = ei + 1;
                    done = true;
                }
            }
        }
        if !done && i + 2 < n {
            let b0: TokPos = toks[i].clone();
            let b1: TokPos = toks[i + 1].clone();
            let is_fut: bool = tok_is_ident_t(&b0.tok, "Future")
                && tok_is_punct_t(&b1.tok, Punct::Lt);
            if is_fut {
                let e: i32 = future_inner_end(&toks, i + 2);
                if e > 0 {
                    let ei: usize = e as usize;
                    let mut k: usize = i + 4;
                    while k < ei {
                        out.push(toks[k].clone());
                        k += 1;
                    }
                    i = ei + 1;
                    done = true;
                }
            }
        }
        if done {
            continue;
        }
        out.push(toks[i].clone());
        i += 1;
    }
    out
}

fn parser_is_discard_method(m: &str) -> bool {
    m == "pop"
        || m == "pop_back"
        || m == "pop_front"
        || m == "peek"
        || m == "front"
        || m == "back"
        || m == "first"
        || m == "last"
        || m == "clear"
        || m == "push"
        || m == "push_str"
        || m == "push_back"
        || m == "push_front"
        || m == "truncate"
        || m == "insert"
        || m == "insert_str"
        || m == "remove"
        || m == "retain"
        || m == "replace_range"
        || m == "make_ascii_uppercase"
        || m == "make_ascii_lowercase"
        || m == "append"
        || m == "extend"
        || m == "extend_from_slice"
        || m == "sort"
        || m == "sort_by"
        || m == "sort_by_key"
        || m == "sort_unstable"
        || m == "reverse"
        || m == "dedup"
        || m == "swap"
        || m == "swap_remove"
        || m == "fill"
        || m == "resize"
        || m == "set_extension"
}

fn one_char_string(v: i64) -> String {
    let mut out: String = String::new();
    out.push((v as u8) as char);
    out
}

fn cfg_item_keep(t: String) -> bool {
    if t == "cfg(test)" || t == "cfg(debug_assertions)" {
        return false;
    }
    if t.starts_with("cfg(feature") {
        return false;
    }
    if t == "cfg(unix)" || t == "cfg(windows)" {
        return false;
    }
    if t == "cfg(not(target_arch = \"wasm32\"))" {
        return false;
    }
    if t == "cfg(not(test))" || t == "cfg(not(unix))" || t == "cfg(not(windows))" {
        return true;
    }
    if t == "cfg(target_arch = \"wasm32\")"
        || t == "cfg(target_os = \"unknown\")"
        || t == "cfg(target_family = \"wasm\")"
    {
        return true;
    }
    true
}

fn attr_ident_byte(c: u8) -> bool {
    (c >= 48 && c <= 57) || (c >= 65 && c <= 90) || (c >= 97 && c <= 122) || c == 95
}

fn attr_has_word(t: String, w: String) -> bool {
    let b = t.as_bytes();
    let wb = w.as_bytes();
    let n: usize = b.len();
    let m: usize = wb.len();
    if m == 0 {
        return false;
    }
    let mut i: usize = 0;
    while i + m <= n {
        let mut ok: bool = true;
        let mut j: usize = 0;
        while j < m {
            if b[i + j] != wb[j] {
                ok = false;
            }
            j += 1;
        }
        if ok {
            let pre_ok: bool = i == 0 || !attr_ident_byte(b[i - 1]);
            let end_i: usize = i + m;
            let post_ok: bool = end_i == n || !attr_ident_byte(b[end_i]);
            if pre_ok && post_ok {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn attr_has_copy(t: String) -> bool {
    let b = t.as_bytes();
    let n: usize = b.len();
    let mut i: usize = 0;
    while i + 4 <= n {
        if b[i] == 67 && b[i + 1] == 111 && b[i + 2] == 112 && b[i + 3] == 121 {
            return true;
        }
        i += 1;
    }
    false
}

fn attr_has_debug(t: String) -> bool {
    let b = t.as_bytes();
    let n: usize = b.len();
    let mut i: usize = 0;
    while i + 5 <= n {
        if b[i] == 68 && b[i + 1] == 101 && b[i + 2] == 98 && b[i + 3] == 117 && b[i + 4] == 103 {
            return true;
        }
        i += 1;
    }
    false
}

fn async_zero_expr(t: Ty) -> Expr {
    if t == Ty::Bool {
        return Expr::BoolLit(false);
    }
    Expr::IntLit {
        value: 0,
        suffix: Ty::Unit,
    }
}

fn async_scalar_ok(t: Ty) -> bool {
    t == Ty::I32 || t == Ty::I64 || t == Ty::Bool || t == Ty::F32 || t == Ty::F64
}

fn async_has_yield(p: &Parser, stmts: &Vec<Stmt>) -> bool {
    let mut i: usize = 0;
    while i < stmts.len() {
        let s: &Stmt = &stmts[i];
        i += 1;
        if let Stmt::Expr { expr } = s {
            if let Expr::Await { expr: inner } = &**expr {
                let ie: &Expr = &p.exprs[*inner as usize];
                if let Expr::Call { name, args } = ie {
                    if name == "yield_now" && args.is_empty() {
                        return true;
                    }
                }
            }
            if let Expr::If { then_block, else_block, .. } = &**expr {
                if async_has_yield(p, then_block) || async_has_yield(p, else_block) {
                    return true;
                }
            }
        }
        if let Stmt::IfLet { then_body, else_body, .. } = s {
            if async_has_yield(p, then_body) || async_has_yield(p, else_body) {
                return true;
            }
        }
        if let Stmt::While { body, .. } = s {
            if async_has_yield(p, body) {
                return true;
            }
        }
        if let Stmt::Loop { body } = s {
            if async_has_yield(p, body) {
                return true;
            }
        }
        if let Stmt::For { body, .. } = s {
            if async_has_yield(p, body) {
                return true;
            }
        }
        if let Stmt::ForIter { body, .. } = s {
            if async_has_yield(p, body) {
                return true;
            }
        }
        if let Stmt::Tail { expr } = s {
            if let Expr::Await { expr: inner } = &**expr {
                let ie: &Expr = &p.exprs[*inner as usize];
                if let Expr::Call { name, args } = ie {
                    if name == "yield_now" && args.is_empty() {
                        return true;
                    }
                }
            }
            if let Expr::If { then_block, else_block, .. } = &**expr {
                if async_has_yield(p, then_block) || async_has_yield(p, else_block) {
                    return true;
                }
            }
        }
        if let Stmt::LetElse { else_body, .. } = s {
            if async_has_yield(p, else_body) {
                return true;
            }
        }
        if let Stmt::WhileLet { body, .. } = s {
            if async_has_yield(p, body) {
                return true;
            }
        }
        if let Stmt::Match { arms, .. } = s {
            let mut ai: usize = 0;
            while ai < arms.len() {
                let arm0: Arm = arms[ai].clone();
                if async_has_yield(p, &arm0.body) {
                    return true;
                }
                ai += 1;
            }
        }
    }
    false
}

fn async_base_name(n: &String) -> String {
    let mut out: String = n.clone();
    let mut i: usize = 0;
    let nb = n.as_bytes();
    while i + 1 < nb.len() {
        if nb[i] == b':' && nb[i + 1] == b':' {
            out = n[i + 2..].to_string();
        }
        i += 1;
    }
    out
}

fn async_flush_pending(
        pending: &mut Vec<Stmt>,
        cur: &mut u32,
        states: &mut Vec<AsyncState>,
    ) {
        if pending.is_empty() {
            return;
        }
        let code: Vec<Stmt> = pending.clone();
        let st: u32 = states.len() as u32;
        states.push(AsyncState { code, kind: 0, next: *cur, alt: 0, cond_id: 0 });
        pending.truncate(0);
        *cur = st;
    }

fn custom_flat(cs: &Vec<Option<String>>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for c in cs.iter() {
        if let Some(sv) = c {
            out.push(sv.clone());
        } else {
            out.push(String::new());
        }
    }
    out
}

fn synth_tret_struct(
    p: &mut Parser,
    elems: &Vec<Ty>,
    strs: &Vec<bool>,
    isvec: &Vec<bool>,
    vecelem: &Vec<Ty>,
    vecname: &Vec<String>,
) -> String {
    let mut key: String = String::from("@tret(");
    let mut i: usize = 0;
    while i < elems.len() {
        if i > 0 {
            key.push(',');
        }
        let mut isv: bool = false;
        if i < isvec.len() && isvec[i] {
            isv = true;
        }
        if isv {
            key.push_str("Vec<");
            if !vecname[i].is_empty() {
                key.push_str(&vecname[i]);
            } else {
                let ve_i: Ty = vecelem[i];
                key.push_str(Ty::name(ve_i));
            }
            key.push('>');
        } else if strs[i] {
            key.push_str("String");
        } else {
            let t0: Ty = elems[i];
            key.push_str(Ty::name(t0));
        }
        i += 1;
    }
    key.push(')');
    let mut found: bool = false;
    let mut si: usize = 0;
    while si < p.synth_structs.len() {
        let sd0: StructDecl = p.synth_structs[si].clone();
        if sd0.name == key {
            found = true;
        }
        si += 1;
    }
    if !found {
        let mut fields: Vec<(String, Ty)> = Vec::new();
        let mut fc: Vec<Option<String>> = Vec::new();
        let mut fnm: Vec<String> = Vec::new();
        let mut fty: Vec<Ty> = Vec::new();
        let mut fvec: Vec<Ty> = Vec::new();
        let mut fvecn: Vec<String> = Vec::new();
        let mut fopt: Vec<Ty> = Vec::new();
        let mut foptn: Vec<String> = Vec::new();
        let mut j: usize = 0;
        while j < elems.len() {
            let fname: String = format!("f{}", j);
            fnm.push(fname.clone());
            let mut isvj: bool = false;
            if j < isvec.len() && isvec[j] {
                isvj = true;
            }
            if isvj {
                fields.push((fname, Ty::I32));
                fc.push(None);
                fty.push(Ty::I32);
                let ve_j: Ty = vecelem[j];
                fvec.push(ve_j);
                let vn_j: String = vecname[j].clone();
                fvecn.push(vn_j);
            } else if strs[j] {
                fields.push((fname, Ty::I32));
                fc.push(Some(String::from("String")));
                fty.push(Ty::Str);
                fvec.push(Ty::Unit);
                fvecn.push(String::new());
            } else {
                let t0: Ty = elems[j];
                fields.push((fname, t0));
                fc.push(None);
                fty.push(t0);
                fvec.push(Ty::Unit);
                fvecn.push(String::new());
            }
            fopt.push(Ty::Unit);
            foptn.push(String::new());
            j += 1;
        }
        let flat: Vec<String> = custom_flat(&fc);
        p.synth_structs.push(StructDecl {
            derive_mask: 0,
            name: key.clone(),
            tparams: Vec::new(),
            const_names: Vec::new(),
            field_arr: Vec::new(),
            fields,
            field_names: fnm,
            field_tys: fty,
            field_custom: fc,
            field_custom_flat: flat,
            field_vec: fvec,
            field_vec_name: fvecn,
            field_opt_elem: fopt,
            field_opt_name: foptn,
        });
    }
    key
}

fn loop_break_values(stmts: Vec<Stmt>, res: &String, had: &mut bool) -> Vec<Stmt> {
    let mut out: Vec<Stmt> = Vec::new();
    let n: usize = stmts.len();
    let mut i: usize = 0;
    while i < n {
        let s: Stmt = stmts[i].clone();
        if let Stmt::Break = s {
            if i + 1 < n {
                let nx: Stmt = stmts[i + 1].clone();
                let mut has_val: bool = false;
                let mut val_e: Expr = Expr::Unreachable;
                match nx {
                    Stmt::Expr { expr } => {
                        let ve0: Expr = *expr;
                        val_e = ve0;
                        has_val = true;
                    }
                    _ => {}
                }
                if has_val {
                    out.push(Stmt::Assign {
                        name: res.clone(),
                        value: Box::new(val_e),
                    });
                    out.push(Stmt::Break);
                    *had = true;
                    i += 2;
                    continue;
                }
            }
            out.push(s);
            i += 1;
            continue;
        }
        if let Stmt::Expr { expr } = &s {
            if let Expr::If {
                cond,
                then_block,
                else_block,
                else_has,
            } = &**expr
            {
                let tb: Vec<Stmt> = loop_break_values(then_block.clone(), res, had);
                let eb: Vec<Stmt> = loop_break_values(else_block.clone(), res, had);
                out.push(Stmt::Expr {
                    expr: Box::new(Expr::If {
                        cond: *cond,
                        then_block: tb,
                        else_block: eb,
                        else_has: *else_has,
                    }),
                });
                i += 1;
                continue;
            }
        }
        if let Stmt::Match {
            scrutinee,
            field,
            arms,
        } = &s
        {
            let mut na: Vec<Arm> = Vec::new();
            let mut ai: usize = 0;
            while ai < arms.len() {
                let a0: Arm = arms[ai].clone();
                let nb: Vec<Stmt> = loop_break_values(a0.body.clone(), res, had);
                na.push(Arm {
                    variant: a0.variant.clone(),
                    inner: a0.inner.clone(),
                    at_bind: a0.at_bind.clone(),
                    binds: a0.binds.clone(),
                    guard: a0.guard.clone(),
                    body: nb,
                });
                ai += 1;
            }
            out.push(Stmt::Match {
                scrutinee: scrutinee.clone(),
                field: field.clone(),
                arms: na,
            });
            i += 1;
            continue;
        }
        out.push(s);
        i += 1;
    }
    out
}

fn async_struct_idx(name: &String, structs: &Vec<StructDecl>) -> i32 {
    let mut i: usize = 0;
    while i < structs.len() {
        let sd: StructDecl = structs[i].clone();
        if sd.name == *name {
            return i as i32;
        }
        i += 1;
    }
    -1
}

fn async_enum_idx(name: &String, enums: &Vec<EnumDecl>) -> i32 {
    let mut i: usize = 0;
    while i < enums.len() {
        let ed: EnumDecl = enums[i].clone();
        if ed.name == *name {
            return i as i32;
        }
        i += 1;
    }
    -1
}

fn async_struct_supported(sd: &StructDecl, enums: &Vec<EnumDecl>) -> bool {
    if !sd.tparams.is_empty() {
        return false;
    }
    let mut i: usize = 0;
    while i < sd.field_names.len() {
        if sd.field_arr[i] != "" {
            return false;
        }
        let vty: Ty = sd.field_vec[i];
        if vty != Ty::Unit {
            return false;
        }
        let oty: Ty = sd.field_opt_elem[i];
        if oty != Ty::Unit {
            return false;
        }
        let cu: String = sd.field_custom_flat[i].clone();
        if cu != "" && cu != "String" {
            let eidx: i32 = async_enum_idx(&cu, enums);
            if eidx < 0 {
                return false;
            }
            let ed0: EnumDecl = enums[eidx as usize].clone();
            if ed0.zero_variant == "" {
                return false;
            }
        }
        if cu == "" {
            let t: Ty = sd.field_tys[i];
            let mut ok: bool = t == Ty::I32 || t == Ty::I64;
            if t == Ty::F32 || t == Ty::F64 || t == Ty::Bool {
                ok = true;
            }
            if !ok {
                return false;
            }
        }
        i += 1;
    }
    true
}

fn async_zero_field(custom: &String, ty: Ty, enums: &Vec<EnumDecl>) -> Expr {
    if *custom == "String" {
        return Expr::Format {
            fmt: String::new(),
            args: Vec::new(),
        };
    }
    if *custom != "" {
        if let Ok(e0) = async_enum_zero(custom, enums) {
            return e0;
        }
        return Expr::IntLit {
            value: 0,
            suffix: Ty::Unit,
        };
    }
    if ty == Ty::Bool {
        return Expr::BoolLit(false);
    }
    if ty == Ty::F32 || ty == Ty::F64 {
        return Expr::FloatLit {
            value: 0.0,
            suffix: ty,
        };
    }
    Expr::IntLit {
        value: 0,
        suffix: ty,
    }
}

fn async_enum_zero(en: &String, enums: &Vec<EnumDecl>) -> Result<Expr, String> {
    let mut ei: usize = 0;
    while ei < enums.len() {
        let ed: EnumDecl = enums[ei].clone();
        ei += 1;
        if ed.name != *en {
            continue;
        }
        if ed.zero_variant == "" {
            return Err(format!(
                "enum '{en}': keine variante mit skalaren/String-payloads für zero-init"
            ));
        }
        let mut args: Vec<Expr> = Vec::new();
        let mut pi: usize = 0;
        while pi < ed.zero_ptys.len() {
            let pt: Ty = ed.zero_ptys[pi];
            if pt == Ty::Str {
                args.push(Expr::Format {
                    fmt: String::new(),
                    args: Vec::new(),
                });
            } else if pt == Ty::Bool {
                args.push(Expr::BoolLit(false));
            } else if pt == Ty::I32 || pt == Ty::I64 {
                args.push(Expr::IntLit {
                    value: 0,
                    suffix: pt,
                });
            } else if pt == Ty::F32 || pt == Ty::F64 {
                args.push(Expr::FloatLit {
                    value: 0.0,
                    suffix: pt,
                });
            }
            pi += 1;
        }
        return Ok(Expr::EnumLit {
            name: ed.name.clone(),
            variant: ed.zero_variant.clone(),
            args,
        });
    }
    Err(format!("enum '{en}' nicht gefunden"))
}

impl Parser {
    fn synth_async_machines(
        &mut self,
        enums: &Vec<EnumDecl>,
        structs: &Vec<StructDecl>,
        fns: &mut Vec<FuncDecl>,
        out_structs: &mut Vec<StructDecl>,
        out_fns: &mut Vec<FuncDecl>,
    ) -> Result<(), ParseError> {
        let nf: usize = fns.len();
        let mut fi: usize = 0;
        while fi < nf {
            let fd: FuncDecl = fns[fi].clone();
            if fd.is_async {
                let has_y = async_has_yield(self, &fd.body);
                if has_y {
                    self.synth_async_one(fi, &fd, enums, structs, fns, out_structs, out_fns, true)?;
                } else {
                    self.synth_async_one(fi, &fd, enums, structs, fns, out_structs, out_fns, false)?;
                }
            }
            fi += 1;
        }
        Ok(())
    }

    fn async_yield_stmt(&self, s: &Stmt) -> bool {
        let mut ex: Option<&Expr> = None;
        if let Stmt::Expr { expr } = s {
            ex = Some(expr);
        }
        if let Stmt::Tail { expr } = s {
            ex = Some(expr);
        }
        if let Some(e0) = ex {
            if let Expr::Await { expr: inner } = e0 {
                let ie: &Expr = &self.exprs[*inner as usize];
                if let Expr::Call { name, args } = ie {
                    if name == "yield_now" && args.is_empty() {
                        return true;
                    }
                }
            }
        }
        false
    }

    fn synth_async_one(
        &mut self,
        fi: usize,
        fd: &FuncDecl,
        enums: &Vec<EnumDecl>,
        structs: &Vec<StructDecl>,
        fns: &mut Vec<FuncDecl>,
        out_structs: &mut Vec<StructDecl>,
        out_fns: &mut Vec<FuncDecl>,
        strict: bool,
    ) -> Result<(), ParseError> {
        let why: String = self.async_why_untranslatable(fd);
        if !why.is_empty() {
            if strict {
                return Err(ParseError {
                    msg: format!(
                        "async '{}': {} (state-machine-teilmenge)",
                        fd.name, why
                    ),
                    line: 1,
                    col: 1,
                });
            }
            return Ok(());
        }
        let base: String = async_base_name(&fd.name);
        let fut: String = format!("__fut_{}_{}", fi, base);
        let init_name: String = format!("{}_init", fut);
        let poll_name: String = format!("{}_poll", fut);
        let ret_ty: Ty = fd.ret;

        let mut cap_names: Vec<String> = Vec::new();
        let mut cap_tys: Vec<Ty> = Vec::new();
        let mut cap_named: Vec<String> = Vec::new();
        let mut cap_struct: Vec<String> = Vec::new();
        let mut pi: usize = 0;
        while pi < fd.params.len() {
            let p0: Param = fd.params[pi].clone();
            cap_names.push(p0.name.clone());
            cap_tys.push(p0.ty);
            cap_named.push(String::new());
            cap_struct.push(String::new());
            pi += 1;
        }
        let mut body: Vec<Stmt> = fd.body.clone();
        let mut tail_expr: Option<Expr> = None;
        let nb: usize = body.len();
        if nb > 0 {
            let last: Stmt = body[nb - 1].clone();
            if let Stmt::Tail { expr } = last {
                tail_expr = Some(*expr);
                body.truncate(nb - 1);
            }
        }
        let mut li: usize = 0;
        while li < body.len() {
            let sl0: Stmt = body[li].clone();
            if let Stmt::Let { name, ty, .. } = sl0 {
                let mut dup: bool = false;
                let mut ci: usize = 0;
                while ci < cap_names.len() {
                    if cap_names[ci] == *name {
                        dup = true;
                    }
                    ci += 1;
                }
                if !dup {
                    let mut t0: Ty = Ty::Unit;
                    let tyo: Option<Ty> = ty;
                    if let Some(t) = tyo {
                        t0 = t;
                    }
                    cap_names.push(name.clone());
                    cap_tys.push(t0);
                    cap_named.push(String::new());
                    cap_struct.push(String::new());
                }
            }
            li += 1;
        }
        self.async_collect_binds(&body, fns, structs, &mut cap_names, &mut cap_tys, &mut cap_named, &mut cap_struct);
        let mut bi0: usize = 0;
        while bi0 < body.len() {
            let s0: Stmt = body[bi0].clone();
            bi0 += 1;
            let mut scr: Option<Expr> = None;
            match s0 {
                Stmt::IfLet { expr, .. } => {
                    scr = Some(*expr);
                }
                Stmt::WhileLet { expr, .. } => {
                    scr = Some(*expr);
                }
                _ => {}
            }
            if let Some(e0) = scr {
                if let Expr::Call { name, .. } = e0 {
                    let mut ci7: usize = 0;
                    while ci7 < fns.len() {
                        let cd7: FuncDecl = fns[ci7].clone();
                        ci7 += 1;
                        let bad_plain: bool = cd7.ret_opt != Ty::Unit
                            && cd7.ret_opt != Ty::Str
                            && !async_scalar_ok(cd7.ret_opt);
                        let mut bad_named: bool = false;
                        if cd7.ret_opt_name != "" {
                            let mut ej: usize = 0;
                            let mut known: bool = false;
                            while ej < enums.len() {
                                let ed0: EnumDecl = enums[ej].clone();
                                ej += 1;
                                if ed0.name == cd7.ret_opt_name {
                                    known = true;
                                }
                            }
                            let mut sj: usize = 0;
                            while sj < structs.len() {
                                let sd0: StructDecl = structs[sj].clone();
                                sj += 1;
                                if sd0.name == cd7.ret_opt_name {
                                    known = true;
                                }
                            }
                            if !known {
                                bad_named = true;
                            }
                        }
                        if cd7.name == name && (bad_named || bad_plain) {
                            return Err(ParseError {
                                msg: format!(
                                    "async '{}': if-let/while-let-bind auf '{}' nur skalar, String oder enum-payload unterstützt (capture-typ nicht abbildbar)",
                                    fd.name, cd7.name
                                ),
                                line: 1,
                                col: 1,
                            });
                        }
                    }
                }
            }
        }
        let mut callee_names: Vec<String> = Vec::new();
        let mut callee_tys: Vec<Ty> = Vec::new();
        let mut callee_named: Vec<String> = Vec::new();
        let mut cfi: usize = 0;
        while cfi < fns.len() {
            let cd0: FuncDecl = fns[cfi].clone();
            cfi += 1;
            let mut bt: Ty = Ty::Unit;
            let mut bn: String = String::new();
            if cd0.ret_opt == Ty::Str {
                bt = Ty::Str;
            }
            if cd0.ret_opt_name != "" {
                bn = cd0.ret_opt_name.clone();
            }
            if cd0.ret_res {
                if let PayloadTy::Str = cd0.ret_ok {
                    bt = Ty::Str;
                }
                if let PayloadTy::Named(nn) = cd0.ret_ok {
                    bn = nn;
                }
            }
            if bt != Ty::Unit || bn != "" {
                callee_names.push(cd0.name.clone());
                callee_tys.push(bt);
                callee_named.push(bn);
            }
        }
        self.async_collect_for_vars(
            &body,
            &mut cap_names,
            &mut cap_tys,
            &mut cap_named,
            &mut cap_struct,
            &callee_names,
            &callee_tys,
            &callee_named,
        );

        let mut cvi: usize = 0;
        while cvi < cap_struct.len() {
            let sn0: String = cap_struct[cvi].clone();
            cvi += 1;
            if sn0 == "" {
                continue;
            }
            let sidx0: i32 = async_struct_idx(&sn0, structs);
            let mut ok0: bool = false;
            if sidx0 >= 0 {
                let sd0: StructDecl = structs[sidx0 as usize].clone();
                ok0 = async_struct_supported(&sd0, enums);
            }
            if !ok0 {
                return Err(ParseError {
                    msg: format!(
                        "async '{}': struct-payload '{sn0}' nur mit skalaren/String-/enum-feldern unterstützt (capture-typ nicht abbildbar)",
                        fd.name
                    ),
                    line: 1,
                    col: 1,
                });
            }
        }
        let mut states: Vec<AsyncState> = Vec::new();
        let ready: u32 = 0;
        states.push(AsyncState { code: Vec::new(), kind: 2, next: 0, alt: 0, cond_id: 0 });
        let entry: u32 = self.async_compile_seq(&body, ready, &mut states, -1, -1, &cap_names, &cap_struct, structs)?;

        let mut field_names: Vec<String> = Vec::new();
        let mut field_tys: Vec<Ty> = Vec::new();
        let mut fc: Vec<Option<String>> = Vec::new();
        let mut fv: Vec<Ty> = Vec::new();
        let mut fvn: Vec<String> = Vec::new();
        let mut foe: Vec<Ty> = Vec::new();
        let mut fon: Vec<String> = Vec::new();
        field_names.push(String::from("st"));
        field_tys.push(Ty::I32);
        fc.push(None);
        fv.push(Ty::Unit);
        fvn.push(String::new());
        foe.push(Ty::Unit);
        fon.push(String::new());
        field_names.push(String::from("out"));
        field_tys.push(ret_ty);
        fc.push(None);
        fv.push(Ty::Unit);
        fvn.push(String::new());
        foe.push(Ty::Unit);
        fon.push(String::new());
        let mut ci2: usize = 0;
        while ci2 < cap_names.len() {
            let cn: String = cap_names[ci2].clone();
            let ct: Ty = cap_tys[ci2];
            let cnamed: String = cap_named[ci2].clone();
            let cstruct: String = cap_struct[ci2].clone();
            if cstruct != "" {
                let sidx: i32 = async_struct_idx(&cstruct, structs);
                if sidx < 0 {
                    return Err(ParseError {
                        msg: format!(
                            "async '{}': struct-payload '{cstruct}' nicht gefunden",
                            fd.name
                        ),
                        line: 1,
                        col: 1,
                    });
                }
                let sd: StructDecl = structs[sidx as usize].clone();
                let mut fi9: usize = 0;
                while fi9 < sd.field_names.len() {
                    let fnm: String = sd.field_names[fi9].clone();
                    let fcustom: String = sd.field_custom_flat[fi9].clone();
                    let fty: Ty = sd.field_tys[fi9];
                    field_names.push(format!("{}${}", cn, fnm));
                    if fcustom == "String" {
                        field_tys.push(Ty::I32);
                        fc.push(Some(String::from("String")));
                        fv.push(Ty::Unit);
                        fvn.push(String::new());
                    } else if fcustom != "" {
                        field_tys.push(Ty::I32);
                        fc.push(Some(fcustom));
                        fv.push(Ty::Unit);
                        fvn.push(String::new());
                    } else {
                        field_tys.push(fty);
                        fc.push(None);
                        fv.push(Ty::Unit);
                        fvn.push(String::new());
                    }
                    foe.push(Ty::Unit);
                    fon.push(String::new());
                    fi9 += 1;
                }
            } else if cnamed != "" {
                field_names.push(cn);
                field_tys.push(Ty::I32);
                fc.push(Some(cnamed));
                fv.push(Ty::Unit);
                fvn.push(String::new());
                foe.push(Ty::Unit);
                fon.push(String::new());
            } else if ct == Ty::Str {
                field_names.push(cn);
                field_tys.push(Ty::I32);
                fc.push(Some(String::from("String")));
                fv.push(Ty::Unit);
                fvn.push(String::new());
                foe.push(Ty::Unit);
                fon.push(String::new());
            } else {
                field_names.push(cn);
                field_tys.push(ct);
                fc.push(None);
                fv.push(Ty::Unit);
                fvn.push(String::new());
                foe.push(Ty::Unit);
                fon.push(String::new());
            }
            ci2 += 1;
        }
        let mut fields: Vec<(String, Ty)> = Vec::new();
        let mut fk: usize = 0;
        while fk < field_names.len() {
            let fnm: String = field_names[fk].clone();
            let fty: Ty = field_tys[fk];
            fields.push((fnm, fty));
            fk += 1;
        }
        let mut farr0: Vec<String> = Vec::new();
        let mut fa0: usize = 0;
        while fa0 < field_names.len() {
            farr0.push(String::new());
            fa0 += 1;
        }
        out_structs.push(StructDecl {
            derive_mask: 0,
            name: fut.clone(),
            tparams: Vec::new(),
            const_names: Vec::new(),
            field_arr: farr0,
            fields,
            field_names,
            field_tys,
            field_custom_flat: custom_flat(&fc),
            field_custom: fc,
            field_vec: fv,
            field_vec_name: fvn,
            field_opt_elem: foe,
            field_opt_name: fon,
        });

        let mut init_fields: Vec<(String, u32)> = Vec::new();
        let st_id: u32 = self.px(Expr::IntLit { value: entry as i64, suffix: Ty::Unit });
        init_fields.push((String::from("st"), st_id));
        let out_zero: Expr = async_zero_expr(ret_ty);
        let out_id: u32 = self.px(out_zero);
        init_fields.push((String::from("out"), out_id));
        let mut pi2: usize = 0;
        while pi2 < fd.params.len() {
            let p0: Param = fd.params[pi2].clone();
            let pn: String = p0.name.clone();
            let vid: u32 = self.px(Expr::Var(pn.clone()));
            init_fields.push((pn, vid));
            pi2 += 1;
        }
        let pre_inits: Vec<Stmt> = Vec::new();
        let mut ci3: usize = 0;
        while ci3 < cap_names.len() {
            let nm: String = cap_names[ci3].clone();
            let mut is_param: bool = false;
            let mut pj: usize = 0;
            while pj < fd.params.len() {
                let p0: Param = fd.params[pj].clone();
                if p0.name == nm {
                    is_param = true;
                }
                pj += 1;
            }
            if !is_param {
                let zt: Ty = cap_tys[ci3];
                let znamed: String = cap_named[ci3].clone();
                let zstruct: String = cap_struct[ci3].clone();
                if zstruct != "" {
                    let sidx: i32 = async_struct_idx(&zstruct, structs);
                    if sidx < 0 {
                        return Err(ParseError {
                            msg: format!(
                                "async '{}': struct-payload '{zstruct}' nicht gefunden",
                                fd.name
                            ),
                            line: 1,
                            col: 1,
                        });
                    }
                    let sd: StructDecl = structs[sidx as usize].clone();
                    let mut fi8: usize = 0;
                    while fi8 < sd.field_names.len() {
                        let fnm: String = sd.field_names[fi8].clone();
                        let fcustom: String = sd.field_custom_flat[fi8].clone();
                        let fty: Ty = sd.field_tys[fi8];
                        let z: Expr = async_zero_field(&fcustom, fty, enums);
                        let zid: u32 = self.px(z);
                        init_fields.push((format!("{}${}", nm, fnm), zid));
                        fi8 += 1;
                    }
                } else if znamed != "" {
                    let z: Expr = async_enum_zero(&znamed, enums).map_err(
                        |m: String| ParseError {
                            msg: format!("async '{}': {}", fd.name, m),
                            line: 1,
                            col: 1,
                        },
                    )?;
                    let zid: u32 = self.px(z);
                    init_fields.push((nm, zid));
                } else if zt == Ty::Str {
                    let zid: u32 = self.px(Expr::Format {
                        fmt: String::new(),
                        args: Vec::new(),
                    });
                    init_fields.push((nm, zid));
                } else {
                    let z: Expr = async_zero_expr(zt);
                    let zid: u32 = self.px(z);
                    init_fields.push((nm, zid));
                }
            }
            ci3 += 1;
        }
        let slit_id: u32 = self.px(Expr::StructLit {
            name: fut.clone(),
            fields: init_fields,
            base: NO_EXPR,
        });
        let slit0: Expr = self.exprs[slit_id as usize].clone();
        let mut ibody: Vec<Stmt> = pre_inits;
        ibody.push(Stmt::Tail { expr: Box::new(slit0) });
        let init_fn: FuncDecl = FuncDecl {
            name: init_name.clone(),
            module: String::new(),
            vis_pub: false,
            vis_scope: String::new(),
            tparams: Vec::new(),
            bound_names: Vec::new(),
            bound_traits: Vec::new(),
            const_names: Vec::new(),
            const_vals: Vec::new(),
            impl_tparams: Vec::new(),
            impl_args: Vec::new(),
            export: false,
            params: fd.params.clone(),
            ret: Ty::Unit,
            ret_name: fut.clone(),
            ret_gen: Vec::new(),
            ret_opt: Ty::Unit,
            ret_opt_name: String::new(),
            ret_opt_tuple: Vec::new(),
            ret_vec: Ty::Unit,
            ret_vec_name: String::new(),
            ret_tuple: Vec::new(),
            ret_res: false,
            ret_ok: PayloadTy::Unit,
            ret_err: PayloadTy::Unit,
            has_self: false,
            self_mut: false,
            is_async: false,
            is_const: false,
            body: ibody,
        };
        out_fns.push(init_fn);

        let mut poll_params: Vec<Param> = Vec::new();
        poll_params.push(Param {
            name: String::from("f"),
            ty: Ty::Unit,
            vec_elem: Ty::Unit,
            vec_name: String::new(),
            ty_name: fut.clone(),
            opt_elem: Ty::Unit,
            opt_name: String::new(),
            mutable: false,
            mut_ref: true,
            by_ref: false,
        });
        let mut poll_body: Vec<Stmt> = Vec::new();
        let mut pj2: usize = 0;
        while pj2 < fd.params.len() {
            let p0: Param = fd.params[pj2].clone();
            let pn: String = p0.name.clone();
            let pt: Ty = p0.ty;
            let fg_id: u32 = self.px(Expr::FieldGet { var: String::from("f"), field: pn.clone() });
            let fg0: Expr = self.exprs[fg_id as usize].clone();
            poll_body.push(Stmt::Let {
                name: pn,
                mutable: true,
                ty: Some(pt),
                ty_name: None,
                vec_elem: None,
                vec_name: String::new(),
                opt_elem: None,
                opt_name: String::new(),
                init: Box::new(fg0),
                init_has: true,
            });
            pj2 += 1;
        }
        let mut cj: usize = 0;
        while cj < cap_names.len() {
            let nm: String = cap_names[cj].clone();
            let mut is_param: bool = false;
            let mut q: usize = 0;
            while q < fd.params.len() {
                let p0: Param = fd.params[q].clone();
                if p0.name == nm {
                    is_param = true;
                }
                q += 1;
            }
            if !is_param {
                let t0: Ty = cap_tys[cj];
                let named0: String = cap_named[cj].clone();
                let sname: String = cap_struct[cj].clone();
                if sname != "" {
                    let sidx: i32 = async_struct_idx(&sname, structs);
                    if sidx < 0 {
                        return Err(ParseError {
                            msg: format!(
                                "async '{}': struct-payload '{sname}' nicht gefunden",
                                fd.name
                            ),
                            line: 1,
                            col: 1,
                        });
                    }
                    let sd: StructDecl = structs[sidx as usize].clone();
                    let mut sfields: Vec<(String, u32)> = Vec::new();
                    let mut fi7: usize = 0;
                    while fi7 < sd.field_names.len() {
                        let fnm: String = sd.field_names[fi7].clone();
                        let fid: u32 = self.px(Expr::FieldGet {
                            var: String::from("f"),
                            field: format!("{}${}", nm, fnm),
                        });
                        sfields.push((fnm, fid));
                        fi7 += 1;
                    }
                    let slit: Expr = Expr::StructLit {
                        name: sname.clone(),
                        fields: sfields,
                        base: NO_EXPR,
                    };
                    let lid: u32 = self.px(slit);
                    let l0: Expr = self.exprs[lid as usize].clone();
                    poll_body.push(Stmt::Let {
                        name: nm,
                        mutable: true,
                        ty: None,
                        ty_name: Some(sname),
                        vec_elem: None,
                        vec_name: String::new(),
                        opt_elem: None,
                        opt_name: String::new(),
                        init: Box::new(l0),
                        init_has: true,
                    });
                } else {
                let fg_id: u32 = self.px(Expr::FieldGet { var: String::from("f"), field: nm.clone() });
                let fg0: Expr = self.exprs[fg_id as usize].clone();
                let mut ty_opt: Option<Ty> = Some(t0);
                let mut name_opt: Option<String> = None;
                if named0 != "" {
                    ty_opt = None;
                    name_opt = Some(named0);
                }
                poll_body.push(Stmt::Let {
                    name: nm,
                    mutable: true,
                    ty: ty_opt,
                    ty_name: name_opt,
                    vec_elem: None,
                    vec_name: String::new(),
                    opt_elem: None,
                    opt_name: String::new(),
                    init: Box::new(fg0),
                    init_has: true,
                });
                }
            }
            cj += 1;
        }
        let mut tail_own: Option<Expr> = tail_expr;
        let mut si3: usize = 0;
        while si3 < states.len() {
            let st0: AsyncState = states[si3].clone();
            let mut then_block: Vec<Stmt> = st0.code.clone();
            let mut wbs: Vec<Stmt> = self.async_writebacks(&cap_names, &cap_struct, structs);
            then_block.append(&mut wbs);
            if st0.kind == 0 {
                then_block.push(Stmt::AssignField {
                    var: String::from("f"),
                    field: String::from("st"),
                    value: Box::new(Expr::IntLit { value: st0.next as i64, suffix: Ty::Unit }),
                });
                then_block.push(Stmt::Return {
                    value: Box::new(Expr::IntLit { value: 0, suffix: Ty::Unit }),
                    has: true,
                });
            } else if st0.kind == 1 {
                let mut it: Vec<Stmt> = Vec::new();
                it.push(Stmt::AssignField {
                    var: String::from("f"),
                    field: String::from("st"),
                    value: Box::new(Expr::IntLit { value: st0.next as i64, suffix: Ty::Unit }),
                });
                let mut ie: Vec<Stmt> = Vec::new();
                ie.push(Stmt::AssignField {
                    var: String::from("f"),
                    field: String::from("st"),
                    value: Box::new(Expr::IntLit { value: st0.alt as i64, suffix: Ty::Unit }),
                });
                let iff: Expr = Expr::If {
                    cond: st0.cond_id,
                    then_block: it,
                    else_block: ie,
                    else_has: true,
                };
                then_block.push(Stmt::Expr { expr: Box::new(iff) });
                then_block.push(Stmt::Return {
                    value: Box::new(Expr::IntLit { value: 0, suffix: Ty::Unit }),
                    has: true,
                });
            } else if st0.kind == 4 {
                then_block.push(Stmt::Return {
                    value: Box::new(Expr::IntLit { value: 1, suffix: Ty::Unit }),
                    has: true,
                });
            } else if st0.kind == 3 {
                then_block.push(Stmt::Return {
                    value: Box::new(Expr::IntLit { value: 0, suffix: Ty::Unit }),
                    has: true,
                });
            } else {
                if let Some(te) = tail_own {
                    then_block.push(Stmt::AssignField {
                        var: String::from("f"),
                        field: String::from("out"),
                        value: Box::new(te),
                    });
                    tail_own = None;
                }
                then_block.push(Stmt::AssignField {
                    var: String::from("f"),
                    field: String::from("st"),
                    value: Box::new(Expr::IntLit { value: si3 as i64, suffix: Ty::Unit }),
                });
                then_block.push(Stmt::Return {
                    value: Box::new(Expr::IntLit { value: 1, suffix: Ty::Unit }),
                    has: true,
                });
            }
            let l_id: u32 = self.px(Expr::FieldGet { var: String::from("f"), field: String::from("st") });
            let r_id: u32 = self.px(Expr::IntLit { value: si3 as i64, suffix: Ty::Unit });
            let condw: u32 = self.px(Expr::Binary { op: BinOp::Eq, lhs: l_id, rhs: r_id });
            let iff2: Expr = Expr::If {
                cond: condw,
                then_block,
                else_block: Vec::new(),
                else_has: false,
            };
            poll_body.push(Stmt::Expr { expr: Box::new(iff2) });
            si3 += 1;
        }
        poll_body.push(Stmt::Return {
            value: Box::new(Expr::IntLit { value: 1, suffix: Ty::Unit }),
            has: true,
        });
        let poll_fn: FuncDecl = FuncDecl {
            name: poll_name,
            module: String::new(),
            vis_pub: false,
            vis_scope: String::new(),
            tparams: Vec::new(),
            bound_names: Vec::new(),
            bound_traits: Vec::new(),
            const_names: Vec::new(),
            const_vals: Vec::new(),
            impl_tparams: Vec::new(),
            impl_args: Vec::new(),
            export: false,
            params: poll_params,
            ret: Ty::I32,
            ret_name: String::new(),
            ret_gen: Vec::new(),
            ret_opt: Ty::Unit,
            ret_opt_name: String::new(),
            ret_opt_tuple: Vec::new(),
            ret_vec: Ty::Unit,
            ret_vec_name: String::new(),
            ret_tuple: Vec::new(),
            ret_res: false,
            ret_ok: PayloadTy::Unit,
            ret_err: PayloadTy::Unit,
            has_self: false,
            self_mut: false,
            is_async: false,
            is_const: false,
            body: poll_body,
        };
        out_fns.push(poll_fn);

        let mut wrap_body: Vec<Stmt> = Vec::new();
        let mut init_args: Vec<Expr> = Vec::new();
        let mut wi: usize = 0;
        while wi < fd.params.len() {
            let p0: Param = fd.params[wi].clone();
            init_args.push(Expr::Var(p0.name.clone()));
            wi += 1;
        }
        let init_call: Expr = Expr::Call { name: init_name, args: init_args };
        wrap_body.push(Stmt::Let {
            name: String::from("f"),
            mutable: true,
            ty: None,
            ty_name: Some(fut.clone()),
            vec_elem: None,
            vec_name: String::new(),
            opt_elem: None,
            opt_name: String::new(),
            init: Box::new(init_call),
            init_has: true,
        });
        let mut poll_args: Vec<Expr> = Vec::new();
        poll_args.push(Expr::Var(String::from("f")));
        let poll_call: Expr = Expr::Call { name: format!("{}_poll", fut), args: poll_args };
        let mut loop_body: Vec<Stmt> = Vec::new();
        loop_body.push(Stmt::Let {
            name: String::from("r"),
            mutable: false,
            ty: Some(Ty::I32),
            ty_name: None,
            vec_elem: None,
            vec_name: String::new(),
            opt_elem: None,
            opt_name: String::new(),
            init: Box::new(poll_call),
            init_has: true,
        });
        let rv_id: u32 = self.px(Expr::Var(String::from("r")));
        let one_id: u32 = self.px(Expr::IntLit { value: 1, suffix: Ty::Unit });
        let rc_id: u32 = self.px(Expr::Binary { op: BinOp::Eq, lhs: rv_id, rhs: one_id });
        let mut brk: Vec<Stmt> = Vec::new();
        brk.push(Stmt::Break);
        let brk_if: Expr = Expr::If {
            cond: rc_id,
            then_block: brk,
            else_block: Vec::new(),
            else_has: false,
        };
        loop_body.push(Stmt::Expr { expr: Box::new(brk_if) });
        wrap_body.push(Stmt::Loop { body: loop_body });
        let fo_id: u32 = self.px(Expr::FieldGet { var: String::from("f"), field: String::from("out") });
        let fo0: Expr = self.exprs[fo_id as usize].clone();
        wrap_body.push(Stmt::Tail { expr: Box::new(fo0) });
        fns[fi].body = wrap_body;
        Ok(())
    }

    fn ab_push_unique(&self, v: &mut Vec<String>, s: String) {
        let mut i: usize = 0;
        while i < v.len() {
            if v[i] == s {
                return;
            }
            i += 1;
        }
        v.push(s);
    }

    fn ab_use(&self, name: &String, locals: &Vec<String>, vars: &mut Vec<String>) {
        let mut i: usize = 0;
        while i < locals.len() {
            if locals[i] == *name {
                return;
            }
            i += 1;
        }
        self.ab_push_unique(vars, name.clone());
    }

    fn ab_write(&self, name: &String, locals: &Vec<String>, writes: &mut Vec<String>) {
        let mut i: usize = 0;
        while i < locals.len() {
            if locals[i] == *name {
                return;
            }
            i += 1;
        }
        self.ab_push_unique(writes, name.clone());
    }

    fn ab_free_id(
        &self,
        id: u32,
        locals: &mut Vec<String>,
        vars: &mut Vec<String>,
        writes: &mut Vec<String>,
    ) {
        if id == 0 || id as usize >= self.exprs.len() {
            return;
        }
        let e: Expr = self.exprs[id as usize].clone();
        self.ab_free_expr(&e, locals, vars, writes);
    }

    fn ab_free_stmts(
        &self,
        stmts: &Vec<Stmt>,
        locals: &mut Vec<String>,
        vars: &mut Vec<String>,
        writes: &mut Vec<String>,
    ) {
        let mut i: usize = 0;
        while i < stmts.len() {
            let s: Stmt = stmts[i].clone();
            i += 1;
            match s {
                Stmt::Let { name, init, init_has, .. } => {
                    if init_has {
                        self.ab_free_expr(&init, locals, vars, writes);
                    }
                    self.ab_push_unique(locals, name);
                }
                Stmt::LetTuple { names, init, .. } => {
                    self.ab_free_expr(&init, locals, vars, writes);
                    let mut ni: usize = 0;
                    while ni < names.len() {
                        let n0: String = names[ni].clone();
                        self.ab_push_unique(locals, n0);
                        ni += 1;
                    }
                }
                Stmt::AssignTuple { names, value } => {
                    self.ab_free_expr(&value, locals, vars, writes);
                    let mut ni: usize = 0;
                    while ni < names.len() {
                        let n0: String = names[ni].clone();
                        if n0 != "_" {
                            self.ab_write(&n0, locals, writes);
                        }
                        ni += 1;
                    }
                }
                Stmt::StoreIndex { var, idx, value } => {
                    self.ab_use(&var, locals, vars);
                    self.ab_free_id(idx, locals, vars, writes);
                    self.ab_free_expr(&value, locals, vars, writes);
                }
                Stmt::StoreFieldIndex { var, idx, value, .. } => {
                    self.ab_use(&var, locals, vars);
                    self.ab_free_id(idx, locals, vars, writes);
                    self.ab_free_expr(&value, locals, vars, writes);
                }
                Stmt::StoreIndexField { var, idx, value, .. } => {
                    self.ab_use(&var, locals, vars);
                    self.ab_free_id(idx, locals, vars, writes);
                    self.ab_free_expr(&value, locals, vars, writes);
                }
                Stmt::StoreIndex2 { var, idx1, idx2, value } => {
                    self.ab_use(&var, locals, vars);
                    self.ab_free_id(idx1, locals, vars, writes);
                    self.ab_free_id(idx2, locals, vars, writes);
                    self.ab_free_expr(&value, locals, vars, writes);
                }
                Stmt::StoreFieldIndex2 { var, idx1, idx2, value, .. } => {
                    self.ab_use(&var, locals, vars);
                    self.ab_free_id(idx1, locals, vars, writes);
                    self.ab_free_id(idx2, locals, vars, writes);
                    self.ab_free_expr(&value, locals, vars, writes);
                }
                Stmt::StoreElemField { var, idx, value, .. } => {
                    self.ab_use(&var, locals, vars);
                    self.ab_free_id(idx, locals, vars, writes);
                    self.ab_free_expr(&value, locals, vars, writes);
                }
                Stmt::StoreFieldElemField { var, idx, value, .. } => {
                    self.ab_use(&var, locals, vars);
                    self.ab_free_id(idx, locals, vars, writes);
                    self.ab_free_expr(&value, locals, vars, writes);
                }
                Stmt::Assign { name, value } => {
                    self.ab_write(&name, locals, writes);
                    self.ab_free_expr(&value, locals, vars, writes);
                }
                Stmt::AssignField { var, value, .. } => {
                    self.ab_write(&var, locals, writes);
                    self.ab_free_expr(&value, locals, vars, writes);
                }
                Stmt::Return { value, has } => {
                    if has {
                        self.ab_free_expr(&value, locals, vars, writes);
                    }
                }
                Stmt::Match { scrutinee, arms, .. } => {
                    self.ab_use(&scrutinee, locals, vars);
                    let mut ai: usize = 0;
                    while ai < arms.len() {
                        let arm0: Arm = arms[ai].clone();
                        ai += 1;
                        if arm0.at_bind != "" {
                            let ab0: String = arm0.at_bind.clone();
                            self.ab_push_unique(locals, ab0);
                        }
                        let mut bi: usize = 0;
                        while bi < arm0.binds.len() {
                            let bn: String = arm0.binds[bi].clone();
                            self.ab_push_unique(locals, bn);
                            bi += 1;
                        }
                        if let Some(g) = arm0.guard {
                            self.ab_free_expr(&g, locals, vars, writes);
                        }
                        self.ab_free_stmts(&arm0.body, locals, vars, writes);
                    }
                }
                Stmt::While { cond, body } => {
                    let ce: Expr = *cond;
                    self.ab_free_expr(&ce, locals, vars, writes);
                    self.ab_free_stmts(&body, locals, vars, writes);
                }
                Stmt::For { var, start, end, body } => {
                    let se: Expr = *start;
                    self.ab_free_expr(&se, locals, vars, writes);
                    let ee: Expr = *end;
                    self.ab_free_expr(&ee, locals, vars, writes);
                    self.ab_push_unique(locals, var);
                    self.ab_free_stmts(&body, locals, vars, writes);
                }
                Stmt::ForIter { pat, iter, body } => {
                    self.ab_free_id(iter, locals, vars, writes);
                    let mut pi: usize = 0;
                    while pi < pat.len() {
                        let pn: String = pat[pi].clone();
                        self.ab_push_unique(locals, pn);
                        pi += 1;
                    }
                    self.ab_free_stmts(&body, locals, vars, writes);
                }
                Stmt::Loop { body } => {
                    self.ab_free_stmts(&body, locals, vars, writes);
                }
                Stmt::LetElse { names, init, else_body, .. } => {
                    self.ab_free_expr(&init, locals, vars, writes);
                    let mut ni: usize = 0;
                    while ni < names.len() {
                        let n0: String = names[ni].clone();
                        self.ab_push_unique(locals, n0);
                        ni += 1;
                    }
                    self.ab_free_stmts(&else_body, locals, vars, writes);
                }
                Stmt::WhileLet { expr, binds, body, .. } => {
                    self.ab_free_expr(&expr, locals, vars, writes);
                    let mut bi: usize = 0;
                    while bi < binds.len() {
                        let bn: String = binds[bi].clone();
                        self.ab_push_unique(locals, bn);
                        bi += 1;
                    }
                    self.ab_free_stmts(&body, locals, vars, writes);
                }
                Stmt::IfLet { expr, binds, tuple_vars, then_body, else_body, .. } => {
                    self.ab_free_expr(&expr, locals, vars, writes);
                    let mut bi: usize = 0;
                    while bi < binds.len() {
                        let bn: String = binds[bi].clone();
                        self.ab_push_unique(locals, bn);
                        bi += 1;
                    }
                    let _ = tuple_vars;
                    self.ab_free_stmts(&then_body, locals, vars, writes);
                    self.ab_free_stmts(&else_body, locals, vars, writes);
                }
                Stmt::Break | Stmt::Continue => {}
                Stmt::Expr { expr } => {
                    self.ab_free_expr(&expr, locals, vars, writes);
                }
                Stmt::Tail { expr } => {
                    self.ab_free_expr(&expr, locals, vars, writes);
                }
            }
        }
    }

    fn ab_pat_binds(&self, p: &MatchPat, locals: &mut Vec<String>) {
        match p {
            MatchPat::Wild => {}
            MatchPat::NonePat => {}
            MatchPat::SomeBind(n) => {
                self.ab_push_unique(locals, n.clone());
            }
            MatchPat::SomeLit(_) => {}
            MatchPat::SomeEnumNested { .. } => {}
            MatchPat::ResOk(n) => {
                if n != "_" {
                    self.ab_push_unique(locals, n.clone());
                }
            }
            MatchPat::ResErr(n) => {
                if n != "_" {
                    self.ab_push_unique(locals, n.clone());
                }
            }
            MatchPat::SomeEnum { binds, .. } => {
                let mut i: usize = 0;
                while i < binds.len() {
                    let bn: String = binds[i].clone();
                    self.ab_push_unique(locals, bn);
                    i += 1;
                }
            }
        }
    }

    fn ab_free_expr(
        &self,
        e: &Expr,
        locals: &mut Vec<String>,
        vars: &mut Vec<String>,
        writes: &mut Vec<String>,
    ) {
        match e {
            Expr::IntLit { .. } => {}
            Expr::FloatLit { .. } => {}
            Expr::BoolLit(_) => {}
            Expr::StrLit { .. } => {}
            Expr::Unreachable => {}
            Expr::Var(n) => {
                self.ab_use(n, locals, vars);
            }
            Expr::FieldGet { var, .. } => {
                self.ab_use(var, locals, vars);
            }
            Expr::MethodCall { var, args, .. } => {
                self.ab_use(var, locals, vars);
                let mut i: usize = 0;
                while i < args.len() {
                    let a0: Expr = args[i].clone();
                    self.ab_free_expr(&a0, locals, vars, writes);
                    i += 1;
                }
            }
            Expr::Chain { recv, args, .. } => {
                self.ab_free_id(*recv, locals, vars, writes);
                let mut i: usize = 0;
                while i < args.len() {
                    let a0: Expr = args[i].clone();
                    self.ab_free_expr(&a0, locals, vars, writes);
                    i += 1;
                }
            }
            Expr::Index { var, idx } => {
                self.ab_use(var, locals, vars);
                self.ab_free_id(*idx, locals, vars, writes);
            }
            Expr::FieldIndex { var, idx, .. } => {
                self.ab_use(var, locals, vars);
                self.ab_free_id(*idx, locals, vars, writes);
            }
            Expr::ElemField { var, idx, .. } => {
                self.ab_use(var, locals, vars);
                self.ab_free_id(*idx, locals, vars, writes);
            }
            Expr::FieldElemField { var, idx, .. } => {
                self.ab_use(var, locals, vars);
                self.ab_free_id(*idx, locals, vars, writes);
            }
            Expr::ElemFieldIndex { var, idx1, idx2, idx3, .. } => {
                self.ab_use(var, locals, vars);
                self.ab_free_id(*idx1, locals, vars, writes);
                self.ab_free_id(*idx2, locals, vars, writes);
                self.ab_free_id(*idx3, locals, vars, writes);
            }
            Expr::FieldMethodCall { var, args, .. } => {
                self.ab_use(var, locals, vars);
                let mut i: usize = 0;
                while i < args.len() {
                    let a0: Expr = args[i].clone();
                    self.ab_free_expr(&a0, locals, vars, writes);
                    i += 1;
                }
            }
            Expr::TupleLit { items } => {
                let mut i: usize = 0;
                while i < items.len() {
                    let a0: Expr = items[i].clone();
                    self.ab_free_expr(&a0, locals, vars, writes);
                    i += 1;
                }
            }
            Expr::EnumIs { expr, .. } => {
                self.ab_free_id(*expr, locals, vars, writes);
            }
            Expr::OptIs { expr, .. } => {
                self.ab_free_id(*expr, locals, vars, writes);
            }
            Expr::ResLit { arg, .. } => {
                self.ab_free_id(*arg, locals, vars, writes);
            }
            Expr::VecNew { cap, .. } => {
                self.ab_free_id(*cap, locals, vars, writes);
            }
            Expr::VecLit { items } => {
                let mut i: usize = 0;
                while i < items.len() {
                    let a0: Expr = items[i].clone();
                    self.ab_free_expr(&a0, locals, vars, writes);
                    i += 1;
                }
            }
            Expr::VecRepeat { elem, count } => {
                self.ab_free_id(*elem, locals, vars, writes);
                self.ab_free_id(*count, locals, vars, writes);
            }
            Expr::Range { start, end, .. } => {
                self.ab_free_id(*start, locals, vars, writes);
                self.ab_free_id(*end, locals, vars, writes);
            }
            Expr::StructLit { name: _nm0, fields, base } => {
                let mut i: usize = 0;
                while i < fields.len() {
                    let fid: u32 = fields[i].1;
                    i += 1;
                    self.ab_free_id(fid, locals, vars, writes);
                }
                self.ab_free_id(*base, locals, vars, writes);
            }
            Expr::EnumLit { name, variant, args } => {
                let _ = name;
                let _ = variant;
                let mut i: usize = 0;
                while i < args.len() {
                    let a0: Expr = args[i].clone();
                    self.ab_free_expr(&a0, locals, vars, writes);
                    i += 1;
                }
            }
            Expr::Unary { expr, .. } => {
                self.ab_free_id(*expr, locals, vars, writes);
            }
            Expr::Binary { lhs, rhs, .. } => {
                self.ab_free_id(*lhs, locals, vars, writes);
                self.ab_free_id(*rhs, locals, vars, writes);
            }
            Expr::Call { name, args } => {
                let _ = name;
                let mut i: usize = 0;
                while i < args.len() {
                    let a0: Expr = args[i].clone();
                    self.ab_free_expr(&a0, locals, vars, writes);
                    i += 1;
                }
            }
            Expr::Cast { expr, .. } => {
                self.ab_free_id(*expr, locals, vars, writes);
            }
            Expr::If { cond, then_block, else_block, .. } => {
                self.ab_free_id(*cond, locals, vars, writes);
                self.ab_free_stmts(then_block, locals, vars, writes);
                self.ab_free_stmts(else_block, locals, vars, writes);
            }
            Expr::Question { expr } => {
                self.ab_free_id(*expr, locals, vars, writes);
            }
            Expr::Await { expr } => {
                self.ab_free_id(*expr, locals, vars, writes);
            }
            Expr::Join { items } => {
                let mut i: usize = 0;
                while i < items.len() {
                    let id0: u32 = items[i];
                    i += 1;
                    self.ab_free_id(id0, locals, vars, writes);
                }
            }
            Expr::Block { body } => {
                self.ab_free_stmts(body, locals, vars, writes);
            }
            Expr::AsyncBlock { body } => {
                self.ab_free_stmts(body, locals, vars, writes);
            }
            Expr::OptLit { some, arg } => {
                if *some {
                    self.ab_free_id(*arg, locals, vars, writes);
                }
            }
            Expr::MatchE { scrutinee, arms, wild, .. } => {
                self.ab_use(scrutinee, locals, vars);
                let mut ai: usize = 0;
                while ai < arms.len() {
                    let arm0: MArm = arms[ai].clone();
                    ai += 1;
                    if arm0.at_bind != "" {
                        let ab0: String = arm0.at_bind.clone();
                        self.ab_push_unique(locals, ab0);
                    }
                    let mut bi: usize = 0;
                    while bi < arm0.binds.len() {
                        let bn: String = arm0.binds[bi].clone();
                        self.ab_push_unique(locals, bn);
                        bi += 1;
                    }
                    if let Some(g) = arm0.guard {
                        self.ab_free_expr(&g, locals, vars, writes);
                    }
                    self.ab_free_stmts(&arm0.body, locals, vars, writes);
                    if let Some(v0) = arm0.val {
                        self.ab_free_expr(&v0, locals, vars, writes);
                    }
                }
                let mut wi: usize = 0;
                while wi < wild.len() {
                    let arm0: MArm = wild[wi].clone();
                    wi += 1;
                    self.ab_free_stmts(&arm0.body, locals, vars, writes);
                    if let Some(v0) = arm0.val {
                        self.ab_free_expr(&v0, locals, vars, writes);
                    }
                }
            }
            Expr::MatchCall { init, arms, wild } => {
                self.ab_free_id(*init, locals, vars, writes);
                let mut ai: usize = 0;
                while ai < arms.len() {
                    let arm0: MatchCallArm = arms[ai].clone();
                    ai += 1;
                    self.ab_pat_binds(&arm0.pat, locals);
                    if let Some(g) = arm0.guard {
                        self.ab_free_expr(&g, locals, vars, writes);
                    }
                    self.ab_free_stmts(&arm0.body, locals, vars, writes);
                    if let Some(v0) = arm0.val {
                        self.ab_free_expr(&v0, locals, vars, writes);
                    }
                }
                let mut wi: usize = 0;
                while wi < wild.len() {
                    let arm0: MatchCallArm = wild[wi].clone();
                    wi += 1;
                    self.ab_pat_binds(&arm0.pat, locals);
                    self.ab_free_stmts(&arm0.body, locals, vars, writes);
                    if let Some(v0) = arm0.val {
                        self.ab_free_expr(&v0, locals, vars, writes);
                    }
                }
            }
            Expr::StrSlice { recv, start, end } => {
                self.ab_free_id(*recv, locals, vars, writes);
                self.ab_free_id(*start, locals, vars, writes);
                self.ab_free_id(*end, locals, vars, writes);
            }
            Expr::Format { args, .. } => {
                let mut i: usize = 0;
                while i < args.len() {
                    let a0: Expr = args[i].clone();
                    self.ab_free_expr(&a0, locals, vars, writes);
                    i += 1;
                }
            }
            Expr::Print { args, .. } => {
                let mut i: usize = 0;
                while i < args.len() {
                    let a0: Expr = args[i].clone();
                    self.ab_free_expr(&a0, locals, vars, writes);
                    i += 1;
                }
            }
            Expr::Closure { params, body, .. } => {
                let mut i: usize = 0;
                while i < params.len() {
                    let pn: String = params[i].clone();
                    self.ab_push_unique(locals, pn);
                    i += 1;
                }
                self.ab_free_id(*body, locals, vars, writes);
            }
        }
    }

    fn async_collect_binds(
        &self,
        stmts: &Vec<Stmt>,
        fns: &Vec<FuncDecl>,
        structs: &Vec<StructDecl>,
        cap_names: &mut Vec<String>,
        cap_tys: &mut Vec<Ty>,
        cap_named: &mut Vec<String>,
        cap_struct: &mut Vec<String>,
    ) {
        let mut i: usize = 0;
        while i < stmts.len() {
            let s: Stmt = stmts[i].clone();
            i += 1;
            match s {
                Stmt::IfLet { expr, binds, then_body, else_body, .. } => {
                    self.async_bind_caps(&expr, &binds, fns, cap_names, cap_tys, cap_named, cap_struct);
                    self.async_collect_binds(&then_body, fns, structs, cap_names, cap_tys, cap_named, cap_struct);
                    self.async_collect_binds(&else_body, fns, structs, cap_names, cap_tys, cap_named, cap_struct);
                }
                Stmt::WhileLet { expr, binds, body, .. } => {
                    self.async_bind_caps(&expr, &binds, fns, cap_names, cap_tys, cap_named, cap_struct);
                    self.async_collect_binds(&body, fns, structs, cap_names, cap_tys, cap_named, cap_struct);
                }
                Stmt::Expr { expr } => {
                    if let Expr::If { then_block, else_block, .. } = &*expr {
                        self.async_collect_binds(then_block, fns, structs, cap_names, cap_tys, cap_named, cap_struct);
                        self.async_collect_binds(else_block, fns, structs, cap_names, cap_tys, cap_named, cap_struct);
                    }
                }
                Stmt::While { body, .. } => {
                    self.async_collect_binds(&body, fns, structs, cap_names, cap_tys, cap_named, cap_struct);
                }
                Stmt::For { body, .. } => {
                    self.async_collect_binds(&body, fns, structs, cap_names, cap_tys, cap_named, cap_struct);
                }
                Stmt::ForIter { body, .. } => {
                    self.async_collect_binds(&body, fns, structs, cap_names, cap_tys, cap_named, cap_struct);
                }
                Stmt::Loop { body } => {
                    self.async_collect_binds(&body, fns, structs, cap_names, cap_tys, cap_named, cap_struct);
                }
                Stmt::Match { arms, .. } => {
                    let mut ai: usize = 0;
                    while ai < arms.len() {
                        let arm0: Arm = arms[ai].clone();
                        ai += 1;
                        self.async_collect_binds(&arm0.body, fns, structs, cap_names, cap_tys, cap_named, cap_struct);
                    }
                }
                _ => {}
            }
        }
        let _ = structs;
    }

    fn async_bind_caps(
        &self,
        expr: &Expr,
        binds: &Vec<String>,
        fns: &Vec<FuncDecl>,
        cap_names: &mut Vec<String>,
        cap_tys: &mut Vec<Ty>,
        cap_named: &mut Vec<String>,
        cap_struct: &mut Vec<String>,
    ) {
        let mut call_name: String = String::new();
        if let Expr::Call { name, .. } = expr {
            call_name = name.clone();
        }
        if call_name.is_empty() {
            return;
        }
        let mut bt: Ty = Ty::Unit;
        let mut bn: String = String::new();
        let mut found: bool = false;
        let mut ci: usize = 0;
        while ci < fns.len() {
            let cd: FuncDecl = fns[ci].clone();
            ci += 1;
            if cd.name != call_name {
                continue;
            }
            found = true;
            bn = String::new();
            bt = Ty::Unit;
            if cd.ret_opt_name != "" {
                found = false;
            } else if cd.ret_opt == Ty::Str {
                bt = Ty::Str;
            } else if cd.ret_opt != Ty::Unit {
                bt = cd.ret_opt;
            } else if cd.ret_res {
                let mut okk: bool = false;
                if let PayloadTy::Str = cd.ret_ok {
                    bt = Ty::Str;
                    okk = true;
                }
                if let PayloadTy::Scalar(t) = cd.ret_ok {
                    bt = t;
                    okk = true;
                }
                if !okk {
                    found = false;
                }
            } else {
                found = false;
            }
        }
        if !found {
            return;
        }
        let mut bi: usize = 0;
        while bi < binds.len() {
            let nm: String = binds[bi].clone();
            bi += 1;
            if nm == "_" || nm == "f" || nm == "n" || nm == "i" || nm == "st" || nm == "out" || nm == "r" {
                continue;
            }
            let mut dup: bool = false;
            let mut cj: usize = 0;
            while cj < cap_names.len() {
                if cap_names[cj] == nm {
                    dup = true;
                }
                cj += 1;
            }
            if dup {
                continue;
            }
            cap_names.push(nm.clone());
            cap_tys.push(bt);
            cap_named.push(String::new());
            cap_struct.push(bn.clone());
        }
    }

    fn async_stub_copies(
        &mut self,
        bn: &String,
        fresh: &String,
        cap_names: &Vec<String>,
        cap_struct: &Vec<String>,
        structs: &Vec<StructDecl>,
        out: &mut Vec<Stmt>,
    ) {
        let mut sn: String = String::new();
        let mut ci: usize = 0;
        while ci < cap_names.len() {
            let cn0: String = cap_names[ci].clone();
            if cn0 == *bn {
                let s0: String = cap_struct[ci].clone();
                sn = s0;
            }
            ci += 1;
        }
        if sn != "" {
            let sidx: i32 = async_struct_idx(&sn, structs);
            if sidx >= 0 {
                let sd: StructDecl = structs[sidx as usize].clone();
                let mut fi: usize = 0;
                while fi < sd.field_names.len() {
                    let fnm: String = sd.field_names[fi].clone();
                    out.push(Stmt::AssignField {
                        var: String::from("f"),
                        field: format!("{}${}", bn, fnm),
                        value: Box::new(Expr::FieldGet {
                            var: fresh.clone(),
                            field: fnm,
                        }),
                    });
                    fi += 1;
                }
            }
            return;
        }
        out.push(Stmt::AssignField {
            var: String::from("f"),
            field: bn.clone(),
            value: Box::new(Expr::Var(fresh.clone())),
        });
    }

    fn async_compile_seq(
        &mut self,
        stmts: &Vec<Stmt>,
        cont: u32,
        states: &mut Vec<AsyncState>,
        break_to: i32,
        cont_to: i32,
        cap_names: &Vec<String>,
        cap_struct: &Vec<String>,
        structs: &Vec<StructDecl>,
    ) -> Result<u32, ParseError> {
        let mut pending: Vec<Stmt> = Vec::new();
        let mut cur: u32 = cont;
        let mut idx: i32 = stmts.len() as i32 - 1;
        while idx >= 0 {
            let s: Stmt = stmts[idx as usize].clone();
            idx -= 1;
            if self.async_yield_stmt(&s) {
                let st: u32 = states.len() as u32;
                states.push(AsyncState { code: pending, kind: 0, next: cur, alt: 0, cond_id: 0 });
                pending = Vec::new();
                cur = st;
                continue;
            }
            if let Stmt::Return { value, has } = s {
                if !has {
                    return Err(ParseError {
                        msg: String::from("async-teilmenge: 'return;' ohne wert ist bei skalarer rückgabe nicht erlaubt"),
                        line: 1,
                        col: 1,
                    });
                }
                let v0: Expr = *value;
                let mut rcode: Vec<Stmt> = Vec::new();
                rcode.push(Stmt::AssignField {
                    var: String::from("f"),
                    field: String::from("out"),
                    value: Box::new(v0),
                });
                pending.truncate(0);
                let rst: u32 = states.len() as u32;
                states.push(AsyncState { code: rcode, kind: 4, next: 0, alt: 0, cond_id: 0 });
                cur = rst;
                continue;
            }
            if let Stmt::Break = s {
                if break_to < 0 {
                    return Err(ParseError {
                        msg: String::from("'break' ausserhalb einer schleife (async-teilmenge)"),
                        line: 1,
                        col: 1,
                    });
                }
                pending.truncate(0);
                let st: u32 = states.len() as u32;
                states.push(AsyncState {
                    code: Vec::new(),
                    kind: 0,
                    next: break_to as u32,
                    alt: 0,
                    cond_id: 0,
                });
                cur = st;
                continue;
            }
            if let Stmt::Continue = s {
                if cont_to < 0 {
                    return Err(ParseError {
                        msg: String::from("'continue' ausserhalb einer schleife (async-teilmenge)"),
                        line: 1,
                        col: 1,
                    });
                }
                pending.truncate(0);
                let st: u32 = states.len() as u32;
                states.push(AsyncState {
                    code: Vec::new(),
                    kind: 0,
                    next: cont_to as u32,
                    alt: 0,
                    cond_id: 0,
                });
                cur = st;
                continue;
            }
            let mut control: bool = false;
            let mut if_cond: u32 = 0;
            let mut if_then: Vec<Stmt> = Vec::new();
            let mut if_else: Vec<Stmt> = Vec::new();
            let mut if_has: bool = false;
            if let Stmt::Expr { expr } = &s {
                if let Expr::If { cond, then_block, else_block, .. } = &**expr {
                    if_cond = *cond;
                    if_then = then_block.clone();
                    if_else = else_block.clone();
                    if_has = true;
                }
            }
            if let Stmt::Tail { expr } = &s {
                if let Expr::If { cond, then_block, else_block, .. } = &**expr {
                    if_cond = *cond;
                    if_then = then_block.clone();
                    if_else = else_block.clone();
                    if_has = true;
                }
            }
            if if_has {
                if async_has_yield(self, &if_then)
                    || async_has_yield(self, &if_else)
                    || self.async_has_break_cont(&if_then)
                    || self.async_has_break_cont(&if_else)
                    || self.async_has_return(&if_then)
                    || self.async_has_return(&if_else)
                {
                    async_flush_pending(&mut pending, &mut cur, states);
                    let cond_id: u32 = if_cond;
                    let then_entry: u32 = self.async_compile_seq(&if_then, cur, states, break_to, cont_to, cap_names, cap_struct, structs)?;
                    let mut else_entry: u32 = cur;
                    if !if_else.is_empty() {
                        else_entry = self.async_compile_seq(&if_else, cur, states, break_to, cont_to, cap_names, cap_struct, structs)?;
                    }
                    let h: u32 = states.len() as u32;
                    states.push(AsyncState {
                        code: Vec::new(),
                        kind: 1,
                        next: then_entry,
                        alt: else_entry,
                        cond_id,
                    });
                    cur = h;
                    control = true;
                }
            }
            if control {
                continue;
            }
            let wst2: Stmt = s.clone();
            let mut wdone: bool = false;
            if let Stmt::While { cond, body } = wst2 {
                if async_has_yield(self, &body)
                    || self.async_has_break_cont(&body)
                    || self.async_has_return(&body)
                {
                    async_flush_pending(&mut pending, &mut cur, states);
                    let head: u32 = states.len() as u32;
                    states.push(AsyncState { code: Vec::new(), kind: 0, next: 0, alt: 0, cond_id: 0 });
                    let body_entry: u32 = self.async_compile_seq(&body, head, states, cur as i32, head as i32, cap_names, cap_struct, structs)?;
                    let cond_id: u32 = self.px(*cond);
                    states[head as usize] = AsyncState {
                        code: Vec::new(),
                        kind: 1,
                        next: body_entry,
                        alt: cur,
                        cond_id,
                    };
                    cur = head;
                    wdone = true;
                }
            }
            if wdone {
                continue;
            }
            let fst2: Stmt = s.clone();
            let mut fdone: bool = false;
            if let Stmt::For { var, start, end, body } = fst2 {
                if async_has_yield(self, &body)
                    || self.async_has_break_cont(&body)
                    || self.async_has_return(&body)
                {
                    async_flush_pending(&mut pending, &mut cur, states);
                    let head: u32 = states.len() as u32;
                    states.push(AsyncState { code: Vec::new(), kind: 0, next: 0, alt: 0, cond_id: 0 });
                    let inc: u32 = states.len() as u32;
                    states.push(AsyncState { code: Vec::new(), kind: 0, next: head, alt: 0, cond_id: 0 });
                    let body_entry: u32 = self.async_compile_seq(&body, inc, states, cur as i32, inc as i32, cap_names, cap_struct, structs)?;
                    let vv_id: u32 = self.px(Expr::Var(var.clone()));
                    let one_id: u32 = self.px(Expr::IntLit { value: 1, suffix: Ty::Unit });
                    let add_id: u32 = self.px(Expr::Binary {
                        op: BinOp::Add,
                        lhs: vv_id,
                        rhs: one_id,
                    });
                    let add_e: Expr = self.exprs[add_id as usize].clone();
                    let mut xcode: Vec<Stmt> = Vec::new();
                    xcode.push(Stmt::Assign {
                        name: var.clone(),
                        value: Box::new(add_e),
                    });
                    states[inc as usize] = AsyncState {
                        code: xcode,
                        kind: 0,
                        next: head,
                        alt: 0,
                        cond_id: 0,
                    };
                    let fv_id: u32 = self.px(Expr::Var(var.clone()));
                    let fe: Expr = *end;
                    let fe_id: u32 = self.px(fe);
                    let cond_id: u32 = self.px(Expr::Binary {
                        op: BinOp::Lt,
                        lhs: fv_id,
                        rhs: fe_id,
                    });
                    states[head as usize] = AsyncState {
                        code: Vec::new(),
                        kind: 1,
                        next: body_entry,
                        alt: cur,
                        cond_id,
                    };
                    let init: u32 = states.len() as u32;
                    let mut icode: Vec<Stmt> = Vec::new();
                    let start_id: u32 = self.px(*start);
                    let fs0: Expr = self.exprs[start_id as usize].clone();
                    icode.push(Stmt::Assign {
                        name: var.clone(),
                        value: Box::new(fs0),
                    });
                    states.push(AsyncState {
                        code: icode,
                        kind: 0,
                        next: head,
                        alt: 0,
                        cond_id: 0,
                    });
                    cur = init;
                    fdone = true;
                }
            }
            if fdone {
                continue;
            }
            let mst2: Stmt = s.clone();
            let mut mdone: bool = false;
            if let Stmt::Match { scrutinee, field, arms } = mst2 {
                let mut any_y: bool = false;
                let mut ai: usize = 0;
                while ai < arms.len() {
                    let arm0: Arm = arms[ai].clone();
                    if async_has_yield(self, &arm0.body)
                        || self.async_has_break_cont(&arm0.body)
                        || self.async_has_return(&arm0.body)
                    {
                        any_y = true;
                    }
                    ai += 1;
                }
                if any_y {
                    async_flush_pending(&mut pending, &mut cur, states);
                    let mut arms_out: Vec<Arm> = Vec::new();
                    let mut ai2: usize = 0;
                    while ai2 < arms.len() {
                        let arm0: Arm = arms[ai2].clone();
                        let entry: u32 = self.async_compile_seq(&arm0.body, cur, states, break_to, cont_to, cap_names, cap_struct, structs)?;
                        let mut stub: Vec<Stmt> = Vec::new();
                        let mut binds_out: Vec<String> = Vec::new();
                        let mut bi: usize = 0;
                        while bi < arm0.binds.len() {
                            let bn: String = arm0.binds[bi].clone();
                            if bn == "_" {
                                binds_out.push(bn);
                            } else {
                                let fresh: String = format!("\u{1}ab{}_{}", states.len(), bi);
                                if bn != "f" && bn != "r" && bn != "st" && bn != "out" {
                                    self.async_stub_copies(&bn, &fresh, cap_names, cap_struct, structs, &mut stub);
                                }
                                binds_out.push(fresh);
                            }
                            bi += 1;
                        }
                        stub.push(Stmt::AssignField {
                            var: String::from("f"),
                            field: String::from("st"),
                            value: Box::new(Expr::IntLit { value: entry as i64, suffix: Ty::Unit }),
                        });
                        stub.push(Stmt::Return {
                            value: Box::new(Expr::IntLit { value: 0, suffix: Ty::Unit }),
                            has: true,
                        });
                        arms_out.push(Arm {
                            variant: arm0.variant,
                            inner: arm0.inner,
                            at_bind: arm0.at_bind,
                            binds: binds_out,
                            guard: arm0.guard,
                            body: stub,
                        });
                        ai2 += 1;
                    }
                    let dispatch: Stmt = Stmt::Match {
                        scrutinee,
                        field,
                        arms: arms_out,
                    };
                    let h: u32 = states.len() as u32;
                    let mut dcode: Vec<Stmt> = Vec::new();
                    dcode.push(dispatch);
                    states.push(AsyncState { code: dcode, kind: 3, next: 0, alt: 0, cond_id: 0 });
                    cur = h;
                    mdone = true;
                }
            }
            if mdone {
                continue;
            }
            let ist2: Stmt = s.clone();
            let mut idone: bool = false;
            if let Stmt::IfLet { expr, variant, tuple, inner_variant, tuple_vars, binds, then_body, else_body } = ist2 {
                if async_has_yield(self, &then_body)
                    || async_has_yield(self, &else_body)
                    || self.async_has_break_cont(&then_body)
                    || self.async_has_break_cont(&else_body)
                    || self.async_has_return(&then_body)
                    || self.async_has_return(&else_body)
                {
                    async_flush_pending(&mut pending, &mut cur, states);
                    let then_entry: u32 = self.async_compile_seq(&then_body, cur, states, break_to, cont_to, cap_names, cap_struct, structs)?;
                    let else_entry: u32 = self.async_compile_seq(&else_body, cur, states, break_to, cont_to, cap_names, cap_struct, structs)?;
                    let mut stub_t: Vec<Stmt> = Vec::new();
                    let mut binds_out: Vec<String> = Vec::new();
                    let mut bi: usize = 0;
                    while bi < binds.len() {
                        let bn: String = binds[bi].clone();
                        if bn == "_" {
                            binds_out.push(bn);
                        } else {
                            let fresh: String = format!("\u{1}ab{}_{}", states.len(), bi);
                            if bn != "f" && bn != "r" && bn != "st" && bn != "out" {
                                self.async_stub_copies(&bn, &fresh, cap_names, cap_struct, structs, &mut stub_t);
                            }
                            binds_out.push(fresh);
                        }
                        bi += 1;
                    }
                    stub_t.push(Stmt::AssignField {
                        var: String::from("f"),
                        field: String::from("st"),
                        value: Box::new(Expr::IntLit { value: then_entry as i64, suffix: Ty::Unit }),
                    });
                    stub_t.push(Stmt::Return {
                        value: Box::new(Expr::IntLit { value: 0, suffix: Ty::Unit }),
                        has: true,
                    });
                    let mut stub_e: Vec<Stmt> = Vec::new();
                    stub_e.push(Stmt::AssignField {
                        var: String::from("f"),
                        field: String::from("st"),
                        value: Box::new(Expr::IntLit { value: else_entry as i64, suffix: Ty::Unit }),
                    });
                    stub_e.push(Stmt::Return {
                        value: Box::new(Expr::IntLit { value: 0, suffix: Ty::Unit }),
                        has: true,
                    });
                    let ex_id: u32 = self.px(*expr);
                    let ex0: Expr = self.exprs[ex_id as usize].clone();
                    let dispatch: Stmt = Stmt::IfLet {
                        expr: Box::new(ex0),
                        variant,
                        tuple,
                        inner_variant,
                        tuple_vars,
                        binds: binds_out,
                        then_body: stub_t,
                        else_body: stub_e,
                    };
                    let h: u32 = states.len() as u32;
                    let mut dcode: Vec<Stmt> = Vec::new();
                    dcode.push(dispatch);
                    states.push(AsyncState { code: dcode, kind: 3, next: 0, alt: 0, cond_id: 0 });
                    cur = h;
                    idone = true;
                }
            }
            if idone {
                continue;
            }
            let lst2: Stmt = s.clone();
            let mut ldone: bool = false;
            if let Stmt::Loop { body } = lst2 {
                if async_has_yield(self, &body)
                    || self.async_has_break_cont(&body)
                    || self.async_has_return(&body)
                {
                    async_flush_pending(&mut pending, &mut cur, states);
                    let head: u32 = states.len() as u32;
                    states.push(AsyncState { code: Vec::new(), kind: 0, next: 0, alt: 0, cond_id: 0 });
                    let body_entry: u32 = self.async_compile_seq(&body, head, states, cur as i32, head as i32, cap_names, cap_struct, structs)?;
                    states[head as usize] = AsyncState {
                        code: Vec::new(),
                        kind: 0,
                        next: body_entry,
                        alt: 0,
                        cond_id: 0,
                    };
                    cur = head;
                    ldone = true;
                }
            }
            if ldone {
                continue;
            }
            let wl2: Stmt = s.clone();
            let mut wldone: bool = false;
            if let Stmt::WhileLet { expr, variant, tuple, binds, body } = wl2 {
                if async_has_yield(self, &body)
                    || self.async_has_break_cont(&body)
                    || self.async_has_return(&body)
                {
                    if tuple {
                        return Err(ParseError {
                            msg: String::from("while let mit tuple-muster und yield nicht unterstützt"),
                            line: 1,
                            col: 1,
                        });
                    }
                    async_flush_pending(&mut pending, &mut cur, states);
                    let head: u32 = states.len() as u32;
                    states.push(AsyncState { code: Vec::new(), kind: 0, next: 0, alt: 0, cond_id: 0 });
                    let body_entry: u32 = self.async_compile_seq(&body, head, states, cur as i32, head as i32, cap_names, cap_struct, structs)?;
                    let ex_id: u32 = self.px(*expr);
                    let ex0: Expr = self.exprs[ex_id as usize].clone();
                    let mut stub_t: Vec<Stmt> = Vec::new();
                    let mut binds_out: Vec<String> = Vec::new();
                    let mut bi: usize = 0;
                    while bi < binds.len() {
                        let bn: String = binds[bi].clone();
                        if bn == "_" {
                            binds_out.push(bn);
                        } else {
                            let fresh: String = format!("\u{1}wb{}_{}", states.len(), bi);
                            if bn != "f" && bn != "r" && bn != "st" && bn != "out" {
                                self.async_stub_copies(&bn, &fresh, cap_names, cap_struct, structs, &mut stub_t);
                            }
                            binds_out.push(fresh);
                        }
                        bi += 1;
                    }
                    stub_t.push(Stmt::AssignField {
                        var: String::from("f"),
                        field: String::from("st"),
                        value: Box::new(Expr::IntLit { value: body_entry as i64, suffix: Ty::Unit }),
                    });
                    stub_t.push(Stmt::Return {
                        value: Box::new(Expr::IntLit { value: 0, suffix: Ty::Unit }),
                        has: true,
                    });
                    let mut stub_e: Vec<Stmt> = Vec::new();
                    stub_e.push(Stmt::AssignField {
                        var: String::from("f"),
                        field: String::from("st"),
                        value: Box::new(Expr::IntLit { value: cur as i64, suffix: Ty::Unit }),
                    });
                    stub_e.push(Stmt::Return {
                        value: Box::new(Expr::IntLit { value: 0, suffix: Ty::Unit }),
                        has: true,
                    });
                    let dispatch: Stmt = Stmt::IfLet {
                        expr: Box::new(ex0),
                        variant,
                        tuple: false,
                        inner_variant: None,
                        tuple_vars: Vec::new(),
                        binds: binds_out,
                        then_body: stub_t,
                        else_body: stub_e,
                    };
                    let mut dcode: Vec<Stmt> = Vec::new();
                    dcode.push(dispatch);
                    states[head as usize] = AsyncState {
                        code: dcode,
                        kind: 3,
                        next: 0,
                        alt: 0,
                        cond_id: 0,
                    };
                    cur = head;
                    wldone = true;
                }
            }
            if wldone {
                continue;
            }
            let mut s_use: Stmt = s;
            let s_tail: Stmt = s_use.clone();
            if let Stmt::Tail { expr } = s_tail {
                let te: Expr = *expr;
                s_use = Stmt::Expr {
                    expr: Box::new(te),
                };
            }
            let mut np: Vec<Stmt> = Vec::with_capacity(pending.len() + 1);
            np.push(s_use);
            let mut pj: usize = 0;
            while pj < pending.len() {
                np.push(pending[pj].clone());
                pj += 1;
            }
            pending = np;
        }
        if pending.is_empty() {
            return Ok(cur);
        }
        let st: u32 = states.len() as u32;
        states.push(AsyncState { code: pending, kind: 0, next: cur, alt: 0, cond_id: 0 });
        Ok(st)
    }

    fn async_collect_for_vars(
        &self,
        stmts: &Vec<Stmt>,
        cap_names: &mut Vec<String>,
        cap_tys: &mut Vec<Ty>,
        cap_named: &mut Vec<String>,
        cap_struct: &mut Vec<String>,
        callee_names: &Vec<String>,
        callee_tys: &Vec<Ty>,
        callee_named: &Vec<String>,
    ) {
        let mut i: usize = 0;
        while i < stmts.len() {
            let s: Stmt = stmts[i].clone();
            i += 1;
            let s_for: Stmt = s.clone();
            if let Stmt::For { var, start, body, .. } = s_for {
                if async_has_yield(self, &body) {
                    let mut have: bool = false;
                    let mut k: usize = 0;
                    while k < cap_names.len() {
                        if cap_names[k] == var {
                            have = true;
                        }
                        k += 1;
                    }
                    if !have {
                        let mut vt: Ty = Ty::I32;
                        let fse: Expr = *start;
                        if let Expr::IntLit { suffix, .. } = fse {
                            if suffix == Ty::I64 {
                                vt = Ty::I64;
                            }
                        }
                        cap_names.push(var.clone());
                        cap_tys.push(vt);
                        cap_named.push(String::new());
                        cap_struct.push(String::new());
                    }
                }
                self.async_collect_for_vars(&body, cap_names, cap_tys, cap_named, cap_struct, callee_names, callee_tys, callee_named);
                continue;
            }
            let s_while: Stmt = s.clone();
            if let Stmt::While { body, .. } = s_while {
                self.async_collect_for_vars(&body, cap_names, cap_tys, cap_named, cap_struct, callee_names, callee_tys, callee_named);
                continue;
            }
            let s_fi: Stmt = s.clone();
            if let Stmt::ForIter { body, .. } = s_fi {
                self.async_collect_for_vars(&body, cap_names, cap_tys, cap_named, cap_struct, callee_names, callee_tys, callee_named);
                continue;
            }
            let s_loop: Stmt = s.clone();
            if let Stmt::Loop { body } = s_loop {
                self.async_collect_for_vars(&body, cap_names, cap_tys, cap_named, cap_struct, callee_names, callee_tys, callee_named);
                continue;
            }
            let s_wl: Stmt = s.clone();
            if let Stmt::WhileLet { expr, body, binds, .. } = s_wl {
                if async_has_yield(self, &body) {
                    let mut bty: Ty = Ty::I32;
                    let mut bnamed: String = String::new();
                    if let Expr::Call { name, .. } = &*expr {
                        let mut cj: usize = 0;
                        while cj < callee_names.len() {
                            let cnm: String = callee_names[cj].clone();
                            if cnm == *name {
                                let bt0: Ty = callee_tys[cj];
                                bty = bt0;
                                let bn0: String = callee_named[cj].clone();
                                bnamed = bn0;
                            }
                            cj += 1;
                        }
                    }
                    let mut bstruct: String = String::new();
                    if bnamed != "" {
                        let mut is_st: bool = false;
                        let mut sni: usize = 0;
                        while sni < self.struct_names.len() {
                            let nm0: String = self.struct_names[sni].clone();
                            sni += 1;
                            if nm0 == bnamed {
                                is_st = true;
                            }
                        }
                        if is_st {
                            bstruct = bnamed.clone();
                            bnamed = String::new();
                        }
                    }
                    let mut bi: usize = 0;
                    while bi < binds.len() {
                        let bn: String = binds[bi].clone();
                        if bn != "_" {
                            let mut have: bool = false;
                            let mut k: usize = 0;
                            while k < cap_names.len() {
                                if cap_names[k] == bn {
                                    have = true;
                                }
                                k += 1;
                            }
                            if !have {
                                cap_names.push(bn);
                                cap_tys.push(bty);
                                cap_named.push(bnamed.clone());
                                cap_struct.push(bstruct.clone());
                            }
                        }
                        bi += 1;
                    }
                    self.async_collect_for_vars(&body, cap_names, cap_tys, cap_named, cap_struct, callee_names, callee_tys, callee_named);
                }
                continue;
            }
            let s_expr: Stmt = s.clone();
            if let Stmt::Expr { expr } = s_expr {
                if let Expr::If { then_block, else_block, .. } = &*expr {
                    self.async_collect_for_vars(then_block, cap_names, cap_tys, cap_named, cap_struct, callee_names, callee_tys, callee_named);
                    self.async_collect_for_vars(else_block, cap_names, cap_tys, cap_named, cap_struct, callee_names, callee_tys, callee_named);
                }
            }
            let s_iflet: Stmt = s.clone();
            if let Stmt::IfLet { expr, then_body, else_body, binds, .. } = s_iflet {
                if async_has_yield(self, &then_body) || async_has_yield(self, &else_body) {
                    let mut bty: Ty = Ty::I32;
                    let mut bnamed: String = String::new();
                    if let Expr::Call { name, .. } = &*expr {
                        let mut cj: usize = 0;
                        while cj < callee_names.len() {
                            let cnm: String = callee_names[cj].clone();
                            if cnm == *name {
                                let bt0: Ty = callee_tys[cj];
                                bty = bt0;
                                let bn0: String = callee_named[cj].clone();
                                bnamed = bn0;
                            }
                            cj += 1;
                        }
                    }
                    let mut bstruct: String = String::new();
                    if bnamed != "" {
                        let mut is_st: bool = false;
                        let mut sni: usize = 0;
                        while sni < self.struct_names.len() {
                            let nm0: String = self.struct_names[sni].clone();
                            sni += 1;
                            if nm0 == bnamed {
                                is_st = true;
                            }
                        }
                        if is_st {
                            bstruct = bnamed.clone();
                            bnamed = String::new();
                        }
                    }
                    let mut bi: usize = 0;
                    while bi < binds.len() {
                        let bn: String = binds[bi].clone();
                        if bn != "_" {
                            let mut have: bool = false;
                            let mut k: usize = 0;
                            while k < cap_names.len() {
                                if cap_names[k] == bn {
                                    have = true;
                                }
                                k += 1;
                            }
                            if !have {
                                cap_names.push(bn);
                                cap_tys.push(bty);
                                cap_named.push(bnamed.clone());
                                cap_struct.push(bstruct.clone());
                            }
                        }
                        bi += 1;
                    }
                    self.async_collect_for_vars(&then_body, cap_names, cap_tys, cap_named, cap_struct, callee_names, callee_tys, callee_named);
                    self.async_collect_for_vars(&else_body, cap_names, cap_tys, cap_named, cap_struct, callee_names, callee_tys, callee_named);
                }
            }
            let s_match: Stmt = s.clone();
            if let Stmt::Match { arms, .. } = s_match {
                let mut ai: usize = 0;
                while ai < arms.len() {
                    let arm0: Arm = arms[ai].clone();
                    if async_has_yield(self, &arm0.body) {
                        let mut bi: usize = 0;
                        while bi < arm0.binds.len() {
                            let bn: String = arm0.binds[bi].clone();
                            if bn != "_" {
                                let mut have: bool = false;
                                let mut k: usize = 0;
                                while k < cap_names.len() {
                                    if cap_names[k] == bn {
                                        have = true;
                                    }
                                    k += 1;
                                }
                                if !have {
                                    cap_names.push(bn);
                                    cap_tys.push(Ty::I32);
                                    cap_named.push(String::new());
                                }
                            }
                            bi += 1;
                        }
                    }
                    self.async_collect_for_vars(&arm0.body, cap_names, cap_tys, cap_named, cap_struct, callee_names, callee_tys, callee_named);
                    ai += 1;
                }
            }
        }
    }

    fn async_writebacks(
        &mut self,
        names: &Vec<String>,
        cap_struct: &Vec<String>,
        structs: &Vec<StructDecl>,
    ) -> Vec<Stmt> {
        let mut out: Vec<Stmt> = Vec::new();
        let mut i: usize = 0;
        while i < names.len() {
            let nm: String = names[i].clone();
            let sn: String = cap_struct[i].clone();
            if sn != "" {
                let sidx: i32 = async_struct_idx(&sn, structs);
                if sidx >= 0 {
                    let sd: StructDecl = structs[sidx as usize].clone();
                    let mut fi: usize = 0;
                    while fi < sd.field_names.len() {
                        let fnm: String = sd.field_names[fi].clone();
                        out.push(Stmt::AssignField {
                            var: String::from("f"),
                            field: format!("{}${}", nm, fnm),
                            value: Box::new(Expr::FieldGet {
                                var: nm.clone(),
                                field: fnm,
                            }),
                        });
                        fi += 1;
                    }
                }
            } else {
                out.push(Stmt::AssignField {
                    var: String::from("f"),
                    field: nm.clone(),
                    value: Box::new(Expr::Var(nm)),
                });
            }
            i += 1;
        }
        out
    }

    fn async_why_untranslatable(&self, fd: &FuncDecl) -> String {
        if !async_scalar_ok(fd.ret) {
            return format!("rückgabetyp '{}' wird nicht unterstützt", Ty::name(fd.ret));
        }
        if fd.ret_name != "" || fd.ret_vec != Ty::Unit || !fd.ret_tuple.is_empty() || fd.ret_res || fd.ret_opt != Ty::Unit {
            return String::from("nur skalare rückgaben (i32/i64/f32/f64/bool)");
        }
        let mut pi: usize = 0;
        while pi < fd.params.len() {
            let pc: Param = fd.params[pi].clone();
            let p: &Param = &pc;
            if p.mut_ref {
                return format!("parameter '{}': '&mut' wird nicht unterstützt", p.name);
            }
            if p.vec_elem != Ty::Unit || p.ty_name != "" || p.opt_elem != Ty::Unit {
                return format!("parameter '{}': nur skalare typen", p.name);
            }
            if !async_scalar_ok(p.ty) {
                return format!("parameter '{}': typ '{}' wird nicht unterstützt", p.name, Ty::name(p.ty));
            }
            if p.name == "f" || p.name == "r" || p.name == "st" || p.name == "out" {
                return format!("parameter '{}': name reserviert", p.name);
            }
            pi += 1;
        }
        let nb: usize = fd.body.len();
        if nb == 0 {
            return String::from("leerer rumpf");
        }
        let mut tail_ok: bool = false;
        let last: Stmt = fd.body[nb - 1].clone();
        if let Stmt::Tail { .. } = last {
            tail_ok = true;
        }
        if !tail_ok {
            return String::from("rumpf muss mit einem tail-ausdruck enden");
        }
        self.async_block_err(&fd.body, true, false)
    }

    fn async_has_return(&self, stmts: &Vec<Stmt>) -> bool {
        let mut i: usize = 0;
        while i < stmts.len() {
            let s: Stmt = stmts[i].clone();
            i += 1;
            match s {
                Stmt::Return { .. } => {
                    return true;
                }
                Stmt::Expr { expr } => {
                    if let Expr::If { then_block, else_block, .. } = &*expr {
                        if self.async_has_return(then_block) || self.async_has_return(else_block) {
                            return true;
                        }
                    }
                }
                Stmt::Tail { expr } => {
                    if let Expr::If { then_block, else_block, .. } = &*expr {
                        if self.async_has_return(then_block) || self.async_has_return(else_block) {
                            return true;
                        }
                    }
                }
                Stmt::IfLet { then_body, else_body, .. } => {
                    if self.async_has_return(&then_body) || self.async_has_return(&else_body) {
                        return true;
                    }
                }
                Stmt::Match { arms, .. } => {
                    let mut ai: usize = 0;
                    while ai < arms.len() {
                        let arm0: Arm = arms[ai].clone();
                        if self.async_has_return(&arm0.body) {
                            return true;
                        }
                        ai += 1;
                    }
                }
                Stmt::While { body, .. } => {
                    if self.async_has_return(&body) {
                        return true;
                    }
                }
                Stmt::For { body, .. } => {
                    if self.async_has_return(&body) {
                        return true;
                    }
                }
                Stmt::ForIter { body, .. } => {
                    if self.async_has_return(&body) {
                        return true;
                    }
                }
                Stmt::Loop { body } => {
                    if self.async_has_return(&body) {
                        return true;
                    }
                }
                Stmt::WhileLet { body, .. } => {
                    if self.async_has_return(&body) {
                        return true;
                    }
                }
                Stmt::LetElse { else_body, .. } => {
                    if self.async_has_return(&else_body) {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn async_has_break_cont(&self, stmts: &Vec<Stmt>) -> bool {
        let mut i: usize = 0;
        while i < stmts.len() {
            let s: Stmt = stmts[i].clone();
            i += 1;
            match s {
                Stmt::Break => {
                    return true;
                }
                Stmt::Continue => {
                    return true;
                }
                Stmt::Expr { expr } => {
                    if let Expr::If { then_block, else_block, .. } = &*expr {
                        if self.async_has_break_cont(then_block) || self.async_has_break_cont(else_block) {
                            return true;
                        }
                    }
                }
                Stmt::IfLet { then_body, else_body, .. } => {
                    if self.async_has_break_cont(&then_body) || self.async_has_break_cont(&else_body) {
                        return true;
                    }
                }
                Stmt::Match { arms, .. } => {
                    let mut ai: usize = 0;
                    while ai < arms.len() {
                        let arm0: Arm = arms[ai].clone();
                        if self.async_has_break_cont(&arm0.body) {
                            return true;
                        }
                        ai += 1;
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn async_has_break(&self, stmts: &Vec<Stmt>) -> bool {
        let mut i: usize = 0;
        while i < stmts.len() {
            let s: Stmt = stmts[i].clone();
            i += 1;
            match s {
                Stmt::Break => {
                    return true;
                }
                Stmt::Expr { expr } => {
                    if let Expr::If { then_block, else_block, .. } = &*expr {
                        if self.async_has_break(then_block) || self.async_has_break(else_block) {
                            return true;
                        }
                    }
                }
                Stmt::IfLet { then_body, else_body, .. } => {
                    if self.async_has_break(&then_body) || self.async_has_break(&else_body) {
                        return true;
                    }
                }
                Stmt::Match { arms, .. } => {
                    let mut ai: usize = 0;
                    while ai < arms.len() {
                        let arm0: Arm = arms[ai].clone();
                        if self.async_has_break(&arm0.body) {
                            return true;
                        }
                        ai += 1;
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn async_block_err(&self, stmts: &Vec<Stmt>, top: bool, in_loop: bool) -> String {
        let mut i: usize = 0;
        while i < stmts.len() {
            let s: Stmt = stmts[i].clone();
            i += 1;
            match s {
                Stmt::Let { name, ty, ty_name, vec_elem, opt_elem, init_has, .. } => {
                    if !top {
                        return String::from("let in einem block mit yield: variable ausserhalb deklarieren");
                    }
                    if !init_has {
                        return format!("let '{name}': initialisierung nötig");
                    }
                    if ty_name.is_some() || vec_elem.is_some() || opt_elem.is_some() {
                        return format!("let '{name}': nur skalare typen");
                    }
                    let mut t0: Ty = Ty::Unit;
                    let mut have_t: bool = false;
                    if let Some(t) = ty {
                        t0 = t;
                        have_t = true;
                    }
                    if !have_t || !async_scalar_ok(t0) {
                        return format!("let '{name}': typ-annotation (skalar) nötig");
                    }
                    if name == "f" || name == "r" || name == "st" || name == "out" {
                        return format!("let '{name}': name reserviert");
                    }
                }
                Stmt::LetElse { .. } => {
                    return String::from("return/break/continue/let-else im rumpf");
                }
                Stmt::Break | Stmt::Continue => {
                    if !in_loop {
                        return String::from("return/break/continue im rumpf");
                    }
                }
                Stmt::Expr { expr } => {
                    if let Expr::If { then_block, else_block, .. } = &*expr {
                        if async_has_yield(self, then_block) || async_has_yield(self, else_block) {
                            let e1: String = self.async_block_err(then_block, false, in_loop);
                            if !e1.is_empty() {
                                return e1;
                            }
                            let e2: String = self.async_block_err(else_block, false, in_loop);
                            if !e2.is_empty() {
                                return e2;
                            }
                        }
                    }
                }
                Stmt::While { body, .. } => {
                    if async_has_yield(self, &body) {
                        let e: String = self.async_block_err(&body, false, true);
                        if !e.is_empty() {
                            return e;
                        }
                    }
                }
                Stmt::For { var, body, .. } => {
                    if async_has_yield(self, &body) {
                        if var == "_" {
                            return String::from("for-schleife mit yield braucht einen namen");
                        }
                        let e: String = self.async_block_err(&body, false, true);
                        if !e.is_empty() {
                            return e;
                        }
                    }
                }
                Stmt::ForIter { body, .. } => {
                    if async_has_yield(self, &body) {
                        return String::from("yield in einer iterator-schleife nicht unterstützt");
                    }
                    if self.async_has_return(&body) {
                        return String::from("return in einer iterator-schleife nicht unterstützt");
                    }
                }
                Stmt::WhileLet { tuple, body, .. } => {
                    if async_has_yield(self, &body) {
                        if tuple {
                            return String::from("while let mit tuple-muster und yield nicht unterstützt");
                        }
                        let e: String = self.async_block_err(&body, false, true);
                        if !e.is_empty() {
                            return e;
                        }
                    }
                }
                Stmt::Loop { body } => {
                    if async_has_yield(self, &body) {
                        if !self.async_has_break(&body) {
                            return String::from("loop mit yield braucht ein 'break' (future terminiert nie)");
                        }
                        let e: String = self.async_block_err(&body, false, true);
                        if !e.is_empty() {
                            return e;
                        }
                    }
                }
                Stmt::Match { arms, .. } => {
                    let mut ai: usize = 0;
                    while ai < arms.len() {
                        let arm0: Arm = arms[ai].clone();
                        if async_has_yield(self, &arm0.body) {
                            let e: String = self.async_block_err(&arm0.body, false, in_loop);
                            if !e.is_empty() {
                                return e;
                            }
                        }
                        ai += 1;
                    }
                }
                Stmt::IfLet { then_body, else_body, .. } => {
                    if async_has_yield(self, &then_body) || async_has_yield(self, &else_body) {
                        let e1: String = self.async_block_err(&then_body, false, in_loop);
                        if !e1.is_empty() {
                            return e1;
                        }
                        let e2: String = self.async_block_err(&else_body, false, in_loop);
                        if !e2.is_empty() {
                            return e2;
                        }
                    }
                }
                _ => {}
            }
        }
        String::new()
    }

}

fn src_bytes_str(s: &str) -> Vec<u8> {
    let sb = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(sb.len());
    let mut i: usize = 0;
    while i < sb.len() {
        out.push(sb[i]);
        i += 1;
    }
    out
}

fn src_is_ident_start(c: u8) -> bool {
    c == b'_'
        || (c >= b'a' && c <= b'z')
        || (c >= b'A' && c <= b'Z')
}

fn src_is_ident_cont(c: u8) -> bool {
    src_is_ident_start(c) || (c >= b'0' && c <= b'9')
}

fn src_has_word(s: &str, w: &str) -> bool {
    let b = s.as_bytes();
    let wb = w.as_bytes();
    let n: usize = b.len();
    let m: usize = wb.len();
    if m == 0 || m > n {
        return false;
    }
    let mut i: usize = 0;
    while i + m <= n {
        let mut hit: bool = true;
        let mut k: usize = 0;
        while k < m {
            if b[i + k] != wb[k] {
                hit = false;
                k = m;
            } else {
                k += 1;
            }
        }
        if hit {
            return true;
        }
        i += 1;
    }
    false
}

fn src_has_dollar(ab: &Vec<u8>) -> bool {
    let n: usize = ab.len();
    let mut i: usize = 0;
    while i < n {
        let c: u8 = ab[i];
        if c == b'"' {
            i = src_skip_string(ab, i);
            continue;
        }
        if c == b'\'' {
            i = src_skip_char_or_lifetime(ab, i);
            continue;
        }
        if c == b'$' {
            return true;
        }
        i += 1;
    }
    false
}

fn src_line_col(s: &str, pos: usize) -> (usize, usize) {
    let b: Vec<u8> = src_bytes_str(s);
    let mut line: usize = 1;
    let mut col: usize = 1;
    let mut i: usize = 0;
    while i < pos && i < b.len() {
        if b[i] == b'\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
        i += 1;
    }
    (line, col)
}

fn src_skip_comment(b: &Vec<u8>, i: usize) -> usize {
    let n: usize = b.len();
    if i + 1 < n && b[i + 1] == b'/' {
        let mut j: usize = i + 2;
        while j < n && b[j] != b'\n' {
            j += 1;
        }
        return j;
    }
    if i + 1 < n && b[i + 1] == b'*' {
        let mut j: usize = i + 2;
        while j + 1 < n {
            if b[j] == b'*' && b[j + 1] == b'/' {
                return j + 2;
            }
            j += 1;
        }
        return n;
    }
    i
}

fn src_skip_string(b: &Vec<u8>, i: usize) -> usize {
    let n: usize = b.len();
    let mut j: usize = i + 1;
    while j < n {
        if b[j] == b'\\' {
            j += 2;
            continue;
        }
        if b[j] == b'"' {
            return j + 1;
        }
        j += 1;
    }
    j
}

fn src_skip_char_or_lifetime(b: &Vec<u8>, i: usize) -> usize {
    let n: usize = b.len();
    if i + 1 < n && b[i + 1] == b'\\' {
        let mut j: usize = i + 2;
        while j < n {
            if b[j] == b'\'' {
                return j + 1;
            }
            j += 1;
        }
        return n;
    }
    if i + 2 < n && b[i + 2] == b'\'' {
        return i + 3;
    }
    i + 1
}

fn src_skip_ws_comments(b: &Vec<u8>, i: usize) -> usize {
    let n: usize = b.len();
    let mut j: usize = i;
    loop {
        if j >= n {
            return j;
        }
        let c: u8 = b[j];
        if c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' {
            j += 1;
            continue;
        }
        if c == b'/' && j + 1 < n && (b[j + 1] == b'/' || b[j + 1] == b'*') {
            let k: usize = src_skip_comment(b, j);
            if k > j {
                j = k;
                continue;
            }
        }
        return j;
    }
}

fn src_find_close(b: &Vec<u8>, open: usize) -> usize {
    let n: usize = b.len();
    let oc: u8 = b[open];
    let mut cc: u8 = b')';
    if oc == b'[' {
        cc = b']';
    } else if oc == b'{' {
        cc = b'}';
    }
    let mut d: i32 = 0;
    let mut j: usize = open;
    while j < n {
        let c: u8 = b[j];
        if c == b'"' {
            j = src_skip_string(b, j);
            continue;
        }
        if c == b'\'' {
            j = src_skip_char_or_lifetime(b, j);
            continue;
        }
        if c == b'/' && j + 1 < n && (b[j + 1] == b'/' || b[j + 1] == b'*') {
            j = src_skip_comment(b, j);
            continue;
        }
        if c == oc {
            d += 1;
        } else if c == cc {
            d -= 1;
            if d == 0 {
                return j;
            }
        }
        j += 1;
    }
    n
}

fn src_trim(ab: &Vec<u8>, s0: usize, e0: usize, out: &mut String) {
    let mut a: usize = s0;
    let mut e: usize = e0;
    while a < e && (ab[a] == b' ' || ab[a] == b'\t' || ab[a] == b'\n' || ab[a] == b'\r') {
        a += 1;
    }
    while e > a && (ab[e - 1] == b' ' || ab[e - 1] == b'\t' || ab[e - 1] == b'\n' || ab[e - 1] == b'\r') {
        e -= 1;
    }
    let mut i: usize = a;
    while i < e {
        out.push(ab[i] as char);
        i += 1;
    }
}

fn src_strip_float_suffix(t: &String) -> String {
    let mut out: String = t.clone();
    let ob: Vec<u8> = src_bytes_str(out.as_str());
    let n: usize = ob.len();
    if n > 3 {
        let mut suf3: String = String::new();
        suf3.push(ob[n - 3] as char);
        suf3.push(ob[n - 2] as char);
        suf3.push(ob[n - 1] as char);
        if suf3 == "f32" || suf3 == "f64" {
            out.truncate(n - 3);
        }
    }
    out
}

fn src_digit_val(c: u8, base: i64) -> i64 {
    let mut v: i64 = -1;
    if c >= b'0' && c <= b'9' {
        v = (c - b'0') as i64;
    } else if c >= b'a' && c <= b'f' {
        v = (c - b'a' + 10) as i64;
    } else if c >= b'A' && c <= b'F' {
        v = (c - b'A' + 10) as i64;
    }
    if v >= base {
        return -1;
    }
    v
}

fn src_strip_int_suffix(t: &String) -> String {
    let mut out: String = t.clone();
    let mut done: bool = false;
    if out.ends_with("isize") {
        let n: usize = out.len();
        out.truncate(n - 5);
        done = true;
    }
    if !done && out.ends_with("usize") {
        let n: usize = out.len();
        out.truncate(n - 5);
        done = true;
    }
    if !done && (out.ends_with("i128") || out.ends_with("u128")) {
        let n: usize = out.len();
        out.truncate(n - 4);
        done = true;
    }
    if !done && (out.ends_with("i64") || out.ends_with("u64")) {
        let n: usize = out.len();
        out.truncate(n - 3);
        done = true;
    }
    if !done && (out.ends_with("i32") || out.ends_with("u32")) {
        let n: usize = out.len();
        out.truncate(n - 3);
        done = true;
    }
    if !done && (out.ends_with("i16") || out.ends_with("u16")) {
        let n: usize = out.len();
        out.truncate(n - 3);
        done = true;
    }
    if !done && (out.ends_with("i8") || out.ends_with("u8")) {
        let n: usize = out.len();
        out.truncate(n - 2);
    }
    out
}

fn src_concat_num(p: &String, neg: bool) -> Result<String, String> {
    let t: String = src_strip_int_suffix(p);
    let tb: Vec<u8> = src_bytes_str(t.as_str());
    let n: usize = tb.len();
    if n == 0 {
        return Err(format!("kein zahlen-literal: '{p}'"));
    }
    let mut is_float: bool = false;
    if n >= 2 && tb[0] == b'0' {
        if tb[1] == b'x' || tb[1] == b'X' || tb[1] == b'o' || tb[1] == b'O' || tb[1] == b'b' || tb[1] == b'B' {
            is_float = false;
        } else {
            let mut k: usize = 0;
            while k < n {
                if tb[k] == b'.' || tb[k] == b'e' || tb[k] == b'E' {
                    is_float = true;
                }
                k += 1;
            }
        }
    } else {
        let mut k: usize = 0;
        while k < n {
            if tb[k] == b'.' || tb[k] == b'e' || tb[k] == b'E' {
                is_float = true;
            }
            k += 1;
        }
    }
    if is_float {
        let mut fs: String = src_strip_float_suffix(&t);
        if neg {
            fs = format!("-{fs}");
        }
        return Ok(fs);
    }
    let mut base: i64 = 10;
    let mut st: usize = 0;
    if n >= 2 && tb[0] == b'0' {
        if tb[1] == b'x' || tb[1] == b'X' {
            base = 16;
            st = 2;
        } else if tb[1] == b'o' || tb[1] == b'O' {
            base = 8;
            st = 2;
        } else if tb[1] == b'b' || tb[1] == b'B' {
            base = 2;
            st = 2;
        }
    }
    let mut v: i64 = 0;
    let mut nd: usize = 0;
    let mut k: usize = st;
    while k < n {
        let c: u8 = tb[k];
        if c == b'_' {
            k += 1;
            continue;
        }
        let d: i64 = src_digit_val(c, base);
        if d < 0 {
            return Err(format!("kein zahlen-literal: '{p}'"));
        }
        v = v * base + d;
        nd += 1;
        k += 1;
    }
    if nd == 0 {
        return Err(format!("kein zahlen-literal: '{p}'"));
    }
    if neg {
        return Ok(format!("-{v}"));
    }
    Ok(format!("{v}"))
}

fn src_decode_quoted(raw: &String) -> Result<String, String> {
    let rb: Vec<u8> = src_bytes_str(raw.as_str());
    let n: usize = rb.len();
    if n < 2 {
        return Err(format!("kein vollstaendiges literal: '{raw}'"));
    }
    let q: u8 = rb[0];
    if q != b'"' && q != b'\'' {
        return Err(format!("kein literal: '{raw}'"));
    }
    if rb[n - 1] != q {
        return Err(format!("literal nicht geschlossen: '{raw}'"));
    }
    let mut out: String = String::new();
    let mut i: usize = 1;
    while i + 1 < n || (i + 1 == n && false) {
        if i >= n - 1 {
            break;
        }
        let c: u8 = rb[i];
        if c != b'\\' {
            out.push(c as char);
            i += 1;
            continue;
        }
        i += 1;
        if i >= n - 1 {
            return Err(format!("unbekannte escape in '{raw}'"));
        }
        let e: u8 = rb[i];
        if e == b'n' {
            out.push('\n');
            i += 1;
            continue;
        }
        if e == b't' {
            out.push('\t');
            i += 1;
            continue;
        }
        if e == b'r' {
            out.push('\r');
            i += 1;
            continue;
        }
        if e == b'0' {
            out.push(0 as char);
            i += 1;
            continue;
        }
        if e == b'\\' {
            out.push('\\');
            i += 1;
            continue;
        }
        if e == b'\'' {
            out.push('\'');
            i += 1;
            continue;
        }
        if e == b'"' {
            out.push('"');
            i += 1;
            continue;
        }
        if e == b'u' {
            i += 1;
            if i >= n - 1 || rb[i] != b'{' {
                return Err(format!("erwartet '{{' nach '\\u' in '{raw}'"));
            }
            i += 1;
            let mut v: i64 = 0;
            let mut nd: usize = 0;
            while i < n - 1 && rb[i] != b'}' {
                if rb[i] != b'_' {
                    let d: i64 = src_digit_val(rb[i], 16);
                    if d < 0 {
                        return Err(format!("unbekannte escape in '{raw}'"));
                    }
                    v = v * 16 + d;
                    nd += 1;
                }
                i += 1;
            }
            if i >= n - 1 || rb[i] != b'}' || nd == 0 || v > 127 {
                return Err(format!("nicht-ascii escape in '{raw}'"));
            }
            i += 1;
            out.push((v as u8) as char);
            continue;
        }
        return Err(format!("unbekannte escape in '{raw}'"));
    }
    Ok(out)
}

fn src_concat_piece(p: &String, nested: &mut bool) -> Result<String, String> {
    let ab: Vec<u8> = src_bytes_str(p.as_str());
    if ab.is_empty() {
        return Err(String::from("leeres argument"));
    }
    if ab[0] == b'"' {
        let sv: String = src_decode_quoted(p)?;
        return Ok(sv);
    }
    if ab.len() >= 2 && ab[0] == b'b' && ab[1] == b'\'' {
        return Err(String::from("byte-zeichen-literal in concat nicht unterstützt"));
    }
    if ab[0] == b'\'' {
        let cv: String = src_decode_quoted(p)?;
        if cv.len() != 1 {
            return Err(format!("zeichen-literal erwartet: '{p}'"));
        }
        return Ok(cv);
    }
    if p == "true" || p == "false" {
        return Ok(p.clone());
    }
    if ab[0] == b'-' {
        let mut rest: String = String::new();
        let mut k: usize = 1;
        while k < ab.len() {
            rest.push(ab[k] as char);
            k += 1;
        }
        return Ok(src_concat_num(&rest, true)?);
    }
    if src_is_ident_start(ab[0]) {
        if p.starts_with("concat") || p.starts_with("stringify") {
            *nested = true;
            return Ok(String::new());
        }
        return Err(format!("kein literales argument: '{p}'"));
    }
    return Ok(src_concat_num(p, false)?);
}

fn src_concat_arg(arg: &String, nested: &mut bool) -> Result<String, String> {
    let ab: Vec<u8> = src_bytes_str(arg.as_str());
    let mut pieces: Vec<String> = Vec::new();
    let mut start: usize = 0;
    let mut j: usize = 0;
    let mut d: i32 = 0;
    while j < ab.len() {
        let c: u8 = ab[j];
        if c == b'"' {
            let mut k: usize = j + 1;
            while k < ab.len() {
                if ab[k] == b'\\' {
                    k += 2;
                    continue;
                }
                if ab[k] == b'"' {
                    k += 1;
                    break;
                }
                k += 1;
            }
            j = k;
            continue;
        }
        if c == b'\'' {
            let mut k: usize = j + 1;
            if k < ab.len() && ab[k] == b'\\' {
                k += 2;
                while k < ab.len() {
                    if ab[k] == b'\'' {
                        k += 1;
                        break;
                    }
                    k += 1;
                }
            } else if k + 1 < ab.len() && ab[k + 1] == b'\'' {
                k += 2;
            } else {
                k += 1;
            }
            j = k;
            continue;
        }
        if c == b'(' || c == b'[' || c == b'{' {
            d += 1;
        } else if c == b')' || c == b']' || c == b'}' {
            d -= 1;
        } else if c == b',' && d == 0 {
            let mut pc: String = String::new();
            src_trim(&ab, start, j, &mut pc);
            pieces.push(pc);
            start = j + 1;
        }
        j += 1;
    }
    let mut lastp: String = String::new();
    src_trim(&ab, start, ab.len(), &mut lastp);
    if lastp != "" {
        pieces.push(lastp);
    }
    if pieces.len() == 0 {
        return Ok(String::new());
    }
    let mut out: String = String::new();
    let mut pi: usize = 0;
    while pi < pieces.len() {
        let pc: String = pieces[pi].clone();
        if pc == "" {
            return Err(String::from("leeres argument"));
        }
        let part: String = src_concat_piece(&pc, nested)?;
        if *nested {
            return Ok(String::new());
        }
        out.push_str(&part);
        pi += 1;
    }
    Ok(out)
}

fn src_collapse_ws(arg: &String) -> String {
    let ab: Vec<u8> = src_bytes_str(arg.as_str());
    let mut out: String = String::new();
    let mut pending: bool = false;
    let mut j: usize = 0;
    while j < ab.len() {
        let c: u8 = ab[j];
        if c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' {
            pending = true;
            j += 1;
            continue;
        }
        if c == b'/' && j + 1 < ab.len() && (ab[j + 1] == b'/' || ab[j + 1] == b'*') {
            pending = true;
            j = src_skip_comment(&ab, j);
            continue;
        }
        if pending && out.len() > 0 {
            out.push(' ');
        }
        pending = false;
        if c == b'"' {
            let mut k: usize = j;
            while k < ab.len() {
                out.push(ab[k] as char);
                if ab[k] == b'\\' && k + 1 < ab.len() {
                    out.push(ab[k + 1] as char);
                    k += 2;
                    continue;
                }
                if ab[k] == b'"' && k > j {
                    k += 1;
                    break;
                }
                k += 1;
            }
            j = k;
            continue;
        }
        if c == b'\'' {
            let mut k: usize = j;
            while k < ab.len() {
                out.push(ab[k] as char);
                if ab[k] == b'\\' && k + 1 < ab.len() {
                    out.push(ab[k + 1] as char);
                    k += 2;
                    continue;
                }
                if ab[k] == b'\'' && k > j {
                    k += 1;
                    break;
                }
                k += 1;
            }
            j = k;
            continue;
        }
        out.push(c as char);
        j += 1;
    }
    out
}

fn src_quote(s: &String) -> String {
    let mut out: String = String::new();
    out.push('"');
    let b: Vec<u8> = src_bytes_str(s.as_str());
    let mut i: usize = 0;
    while i < b.len() {
        let c: u8 = b[i];
        if c == b'"' {
            out.push('\\');
            out.push('"');
        } else if c == b'\\' {
            out.push('\\');
            out.push('\\');
        } else if c == b'\n' {
            out.push('\\');
            out.push('n');
        } else if c == b'\r' {
            out.push('\\');
            out.push('r');
        } else if c == b'\t' {
            out.push('\\');
            out.push('t');
        } else {
            out.push(c as char);
        }
        i += 1;
    }
    out.push('"');
    out
}

fn src_text_replacement(
    name: &String,
    arg: &String,
    nested: &mut bool,
) -> Result<String, String> {
    if name == "concat" {
        let v: String = src_concat_arg(arg, nested)?;
        if *nested {
            return Ok(String::new());
        }
        return Ok(src_quote(&v));
    }
    let v: String = src_collapse_ws(arg);
    Ok(src_quote(&v))
}

fn expand_src_pass(s: &str) -> Result<String, String> {
    let b: Vec<u8> = src_bytes_str(s);
    let n: usize = b.len();
    let mut out: String = String::new();
    let mut last: usize = 0;
    let mut i: usize = 0;
    let mut changed: bool = false;
    while i < n {
        let c: u8 = b[i];
        if c == b'"' {
            i = src_skip_string(&b, i);
            continue;
        }
        if c == b'\'' {
            i = src_skip_char_or_lifetime(&b, i);
            continue;
        }
        if c == b'/' && i + 1 < n && (b[i + 1] == b'/' || b[i + 1] == b'*') {
            i = src_skip_comment(&b, i);
            continue;
        }
        if !src_is_ident_start(c) {
            i += 1;
            continue;
        }
        let mut j: usize = i + 1;
        while j < n && src_is_ident_cont(b[j]) {
            j += 1;
        }
        let name: String = s[i..j].to_string();
        let mut is_tm: bool = false;
        if name == "concat" || name == "stringify" {
            is_tm = true;
        }
        if !is_tm {
            i = j;
            continue;
        }
        let mut k: usize = src_skip_ws_comments(&b, j);
        if k >= n || b[k] != b'!' {
            i = j;
            continue;
        }
        k += 1;
        k = src_skip_ws_comments(&b, k);
        if k >= n || (b[k] != b'(' && b[k] != b'[' && b[k] != b'{') {
            i = j;
            continue;
        }
        let close: usize = src_find_close(&b, k);
        if close >= n {
            let (ln, cl) = src_line_col(s, i);
            return Err(format!("{name}! ohne schließende klammer (zeile {ln}, spalte {cl})"));
        }
        let arg: String = s[k + 1..close].to_string();
        let db: Vec<u8> = src_bytes_str(arg.as_str());
        if src_has_dollar(&db) {
            i = j;
            continue;
        }
        let mut nested: bool = false;
        let replacement: String = src_text_replacement(&name, &arg, &mut nested)?;
        if nested || replacement == "" {
            i = j;
            continue;
        }
        out.push_str(&s[last..i]);
        out.push_str(&replacement);
        last = close + 1;
        i = close + 1;
        changed = true;
    }
    if !changed {
        return Ok(String::new());
    }
    out.push_str(&s[last..]);
    Ok(out)
}

fn expand_src_text_macros(src: &str) -> Result<String, String> {
    let mut any_tm: bool = false;
    if src_has_word(src, "concat!(")
        || src_has_word(src, "concat![")
        || src_has_word(src, "concat!{")
        || src_has_word(src, "stringify!(")
        || src_has_word(src, "stringify![")
        || src_has_word(src, "stringify!{")
    {
        any_tm = true;
    }
    if !any_tm {
        return Ok(String::new());
    }
    let ns0: String = expand_src_pass(src)?;
    if ns0 == "" {
        return Ok(String::new());
    }
    let mut cur: String = ns0;
    let mut round: usize = 1;
    while round < 16 {
        let ns: String = expand_src_pass(cur.as_str())?;
        if ns == "" {
            break;
        }
        cur = ns;
        round += 1;
    }
    Ok(cur)
}

pub struct IncFiles {
    pub names: Vec<String>,
    pub datas: Vec<u8>,
    pub offs: Vec<u32>,
    pub lens: Vec<u32>,
}

fn inc_find(files: &IncFiles, path: &String) -> i32 {
    let mut i: usize = 0;
    while i < files.names.len() {
        let n0: String = files.names[i].clone();
        if n0 == *path {
            return i as i32;
        }
        i += 1;
    }
    -1
}

fn inc_norm(base: &str, rel: &str) -> Result<String, String> {
    let rb = rel.as_bytes();
    if rb.len() > 0 && rb[0] == b'/' {
        return Err(String::from("absoluter include-pfad nicht unterstützt"));
    }
    let mut abs: bool = false;
    let bb = base.as_bytes();
    if bb.len() > 0 && bb[0] == b'/' {
        abs = true;
    }
    let mut parts: Vec<String> = Vec::new();
    let mut cur: String = String::new();
    let mut i: usize = 0;
    while i <= bb.len() {
        if i == bb.len() || bb[i] == b'/' {
            if cur != "" && cur != "." {
                if cur == ".." {
                    if parts.len() == 0 {
                        return Err(String::from("include-pfad verlässt die basis"));
                    }
                    let pl: usize = parts.len();
                    parts.truncate(pl - 1);
                } else {
                    parts.push(cur.clone());
                }
            }
            cur = String::new();
        } else {
            cur.push(bb[i] as char);
        }
        i += 1;
    }
    i = 0;
    while i <= rb.len() {
        if i == rb.len() || rb[i] == b'/' {
            if cur != "" && cur != "." {
                if cur == ".." {
                    if parts.len() == 0 {
                        return Err(String::from("include-pfad verlässt die basis"));
                    }
                    let pl: usize = parts.len();
                    parts.truncate(pl - 1);
                } else {
                    parts.push(cur.clone());
                }
            }
            cur = String::new();
        } else {
            cur.push(rb[i] as char);
        }
        i += 1;
    }
    let mut out: String = String::new();
    if abs {
        out.push('/');
    }
    let mut pi: usize = 0;
    while pi < parts.len() {
        if pi > 0 {
            out.push('/');
        }
        out.push_str(&parts[pi]);
        pi += 1;
    }
    Ok(out)
}

fn inc_dir_of(path: &String) -> String {
    let pb: Vec<u8> = src_bytes_str(path.as_str());
    let mut i: usize = pb.len();
    while i > 0 {
        i -= 1;
        if pb[i] == b'/' {
            return path[0..i].to_string();
        }
    }
    String::new()
}

fn inc_bytes_helper(name: &String, data: &Vec<u8>, off: u32, len: u32) -> String {
    let mut out: String = String::new();
    out.push_str("fn ");
    out.push_str(name);
    out.push_str("() -> Vec<u8> {\n    let mut v: Vec<u8> = Vec::new();\n");
    let mut i: usize = 0;
    while i < len as usize {
        let bv: i32 = data[off as usize + i] as i32;
        out.push_str("    v.push(");
        out.push_str(&format!("{}u8", bv));
        out.push_str(");\n");
        i += 1;
    }
    out.push_str("    v\n}\n");
    out
}

fn inc_replacement(
    want_str: bool,
    want_code: bool,
    full: &String,
    files: &IncFiles,
    off: u32,
    len: u32,
    tag: &str,
    depth: u32,
    counter: &mut u32,
    helpers: &mut String,
) -> Result<String, String> {
    if want_code {
        let mut cs: String = String::new();
        let mut ci: usize = 0;
        while ci < len as usize {
            let cv: u8 = files.datas[off as usize + ci];
            if cv > 127 {
                return Err(format!(
                    "include!: nicht-ASCII in '{full}' nicht unterstützt"
                ));
            }
            cs.push(cv as char);
            ci += 1;
        }
        let ctag: String = format!("{tag}c{counter}");
        *counter += 1;
        let cb: String = inc_dir_of(full);
        return expand_includes_depth(&cs, &cb, files, &ctag, depth + 1);
    }
    if want_str {
        let mut sv: String = String::new();
        let mut di: usize = 0;
        while di < len as usize {
            let dv: u8 = files.datas[off as usize + di];
            if dv > 127 {
                return Err(format!(
                    "include_str: nicht-ASCII in '{full}' nicht unterstützt"
                ));
            }
            sv.push(dv as char);
            di += 1;
        }
        return Ok(src_quote(&sv));
    }
    let hn: String = format!("__wasmrustwasm_incb_{tag}_{counter}");
    *counter += 1;
    let hs: String = inc_bytes_helper(&hn, &files.datas, off, len);
    helpers.push_str(&hs);
    Ok(format!("{hn}()"))
}

fn inc_path_eval(arg: &String) -> Result<String, String> {
    let ab: Vec<u8> = src_bytes_str(arg.as_str());
    let mut a: usize = 0;
    let mut e: usize = ab.len();
    while a < e && (ab[a] == b' ' || ab[a] == b'\t' || ab[a] == b'\n' || ab[a] == b'\r') {
        a += 1;
    }
    while e > a && (ab[e - 1] == b' ' || ab[e - 1] == b'\t' || ab[e - 1] == b'\n' || ab[e - 1] == b'\r') {
        e -= 1;
    }
    let t: String = arg[a..e].to_string();
    if t.starts_with("\"") {
        return src_decode_quoted(&t);
    }
    if t.starts_with("concat") {
        let tb: Vec<u8> = src_bytes_str(t.as_str());
        let mut i: usize = 6;
        i = src_skip_ws_comments(&tb, i);
        if i >= tb.len() || tb[i] != b'!' {
            return Err(format!("include-pfad: concat! erwartet ('{}')", t));
        }
        i += 1;
        i = src_skip_ws_comments(&tb, i);
        if i >= tb.len() || (tb[i] != b'(' && tb[i] != b'[' && tb[i] != b'{') {
            return Err(format!("include-pfad: concat! ohne klammer ('{}')", t));
        }
        let close: usize = src_find_close(&tb, i);
        if close >= tb.len() {
            return Err(format!("include-pfad: concat! ohne schließende klammer ('{}')", t));
        }
        let inner: String = t[i + 1..close].to_string();
        let mut nested: bool = false;
        let v: String = src_concat_arg(&inner, &mut nested)?;
        if nested {
            return Err(String::from("include-pfad: verschachtelte concat!/stringify! nicht unterstützt"));
        }
        return Ok(v);
    }
    Err(format!(
        "include-pfad muss string-literal oder concat!(...) mit literalen sein ('{}')",
        t
    ))
}

pub fn expand_includes(
    src: &str,
    base: &str,
    files: &IncFiles,
    tag: &str,
) -> Result<String, String> {
    expand_includes_depth(src, base, files, tag, 0)
}

fn expand_includes_depth(
    src: &str,
    base: &str,
    files: &IncFiles,
    tag: &str,
    depth: u32,
) -> Result<String, String> {
    let mut any_inc: bool = false;
    if src_has_word(src, "include_str!(")
        || src_has_word(src, "include_bytes!(")
        || src_has_word(src, "include!(")
        || src_has_word(src, "include_str![")
        || src_has_word(src, "include_bytes![")
        || src_has_word(src, "include![")
        || src_has_word(src, "include_str!{")
        || src_has_word(src, "include_bytes!{")
        || src_has_word(src, "include!{")
    {
        any_inc = true;
    }
    if !any_inc {
        return Ok(src.to_string());
    }
    if depth > 8 {
        return Err(String::from("include: verschachtelungstiefe > 8"));
    }
    let b: Vec<u8> = src_bytes_str(src);
    let n: usize = b.len();
    let mut out: String = String::new();
    let mut helpers: String = String::new();
    let mut last: usize = 0;
    let mut i: usize = 0;
    let mut counter: u32 = 0;
    while i < n {
        let c: u8 = b[i];
        if c == b'"' {
            i = src_skip_string(&b, i);
            continue;
        }
        if c == b'\'' {
            i = src_skip_char_or_lifetime(&b, i);
            continue;
        }
        if c == b'/' && i + 1 < n && (b[i + 1] == b'/' || b[i + 1] == b'*') {
            i = src_skip_comment(&b, i);
            continue;
        }
        if !src_is_ident_start(c) {
            i += 1;
            continue;
        }
        let mut j: usize = i + 1;
        while j < n && src_is_ident_cont(b[j]) {
            j += 1;
        }
        let name: String = src[i..j].to_string();
        let mut is_inc: bool = false;
        let mut want_str: bool = false;
        let mut want_code: bool = false;
        if name == "include_str" {
            is_inc = true;
            want_str = true;
        }
        if name == "include_bytes" {
            is_inc = true;
        }
        if name == "include" {
            is_inc = true;
            want_code = true;
        }
        if !is_inc {
            i = j;
            continue;
        }
        let mut k: usize = src_skip_ws_comments(&b, j);
        if k >= n || b[k] != b'!' {
            i = j;
            continue;
        }
        k += 1;
        k = src_skip_ws_comments(&b, k);
        if k >= n || (b[k] != b'(' && b[k] != b'[' && b[k] != b'{') {
            i = j;
            continue;
        }
        let close: usize = src_find_close(&b, k);
        if close >= n {
            return Err(format!("{name}! ohne schließende klammer"));
        }
        let mut arg_raw: String = String::new();
        let mut ai: usize = k + 1;
        while ai < close {
            arg_raw.push(b[ai] as char);
            ai += 1;
        }
        let rel: String = inc_path_eval(&arg_raw)
            .map_err(|m: String| format!("{name}!: {m}"))?;
        let full: String = inc_norm(base, &rel)?;
        let fi: i32 = inc_find(files, &full);
        if fi < 0 {
            let (ln, cl) = src_line_col(src, i);
            return Err(format!(
                "{name}: datei '{full}' nicht gefunden (zeile {ln}, spalte {cl})"
            ));
        }
        let off: u32 = files.offs[fi as usize];
        let len: u32 = files.lens[fi as usize];
        let replacement: String = inc_replacement(
            want_str, want_code, &full, files, off, len, tag, depth, &mut counter, &mut helpers,
        )?;
        let seg: String = src[last..i].to_string();
        out.push_str(&seg);
        out.push_str(&replacement);
        last = close + 1;
        i = close + 1;
    }
    let mut res: String = String::new();
    res.push_str(&helpers);
    res.push_str(&out);
    let tail: String = src[last..n].to_string();
    res.push_str(&tail);
    Ok(res)
}

fn line_start_of(b: &Vec<u8>, pos: usize) -> usize {
    let mut i: usize = pos;
    while i > 0 {
        if b[i - 1] == b'\n' {
            return i;
        }
        i -= 1;
    }
    0
}

fn inline_cfg_pred(attr: &String) -> String {
    let ab: Vec<u8> = src_bytes_str(attr.as_str());
    let n: usize = ab.len();
    let mut i: usize = 0;
    while i + 4 <= n {
        if ab[i] == b'c' && ab[i + 1] == b'f' && ab[i + 2] == b'g' && ab[i + 3] == b'(' {
            let start: usize = i + 4;
            let mut dd: i32 = 1;
            let mut j: usize = start;
            while j < n {
                if ab[j] == b'(' {
                    dd += 1;
                } else if ab[j] == b')' {
                    dd -= 1;
                    if dd == 0 {
                        break;
                    }
                }
                j += 1;
            }
            let mut a2: usize = start;
            let mut e2: usize = j;
            while a2 < e2 && (ab[a2] == b' ' || ab[a2] == b'\t' || ab[a2] == b'\n' || ab[a2] == b'\r') {
                a2 += 1;
            }
            while e2 > a2 && (ab[e2 - 1] == b' ' || ab[e2 - 1] == b'\t' || ab[e2 - 1] == b'\n' || ab[e2 - 1] == b'\r') {
                e2 -= 1;
            }
            return attr[a2..e2].to_string();
        }
        i += 1;
    }
    String::new()
}

fn inline_mod_expand(
    src: &str,
    parent: &str,
    depth: u32,
) -> Result<String, String> {
    if depth > 8 {
        return Err(String::from("inline-mod: verschachtelung > 8"));
    }
    let b: Vec<u8> = src_bytes_str(src);
    let n: usize = b.len();
    let mut out: String = String::new();
    let mut last: usize = 0;
    let mut changed: bool = false;
    let mut cur: String = parent.to_string();
    let mut d: i32 = 0;
    let mut i: usize = 0;
    while i < n {
        let c: u8 = b[i];
        if c == b'"' {
            i = src_skip_string(&b, i);
            continue;
        }
        if c == b'\'' {
            i = src_skip_char_or_lifetime(&b, i);
            continue;
        }
        if c == b'/' && i + 1 < n && (b[i + 1] == b'/' || b[i + 1] == b'*') {
            i = src_skip_comment(&b, i);
            continue;
        }
        if c == b'(' || c == b'[' || c == b'{' {
            d += 1;
            i += 1;
            continue;
        }
        if c == b')' || c == b']' || c == b'}' {
            d -= 1;
            i += 1;
            continue;
        }
        if d != 0 || !src_is_ident_start(c) {
            i += 1;
            continue;
        }
        let mut j: usize = i + 1;
        while j < n && src_is_ident_cont(b[j]) {
            j += 1;
        }
        let w: String = src[i..j].to_string();
        if w == "use" {
            let mut k: usize = src_skip_ws_comments(&b, j);
            if k < n && b[k] == b'"' {
                let ks: usize = k;
                k = src_skip_string(&b, k);
                let lit: String = src[ks..k].to_string();
                let k2: usize = src_skip_ws_comments(&b, k);
                if k2 < n && b[k2] == b';' {
                    let dec: String = src_decode_quoted(&lit)?;
                    cur = dec;
                    i = k2 + 1;
                    continue;
                }
            }
            i = j;
            continue;
        }
        if w != "mod" {
            i = j;
            continue;
        }
        let mut k: usize = src_skip_ws_comments(&b, j);
        if k >= n || !src_is_ident_start(b[k]) {
            i = j;
            continue;
        }
        let ns: usize = k;
        while k < n && src_is_ident_cont(b[k]) {
            k += 1;
        }
        let name: String = src[ns..k].to_string();
        let p: usize = src_skip_ws_comments(&b, k);
        if p >= n || b[p] != b'{' {
            i = j;
            continue;
        }
        let ls: usize = line_start_of(&b, i);
        let mut pre: String = String::new();
        src_trim(&b, ls, i, &mut pre);
        let mut attr: String = String::new();
        let mut attr_start: usize = ls;
        if pre.starts_with("#[cfg") {
            attr = pre.clone();
        }
        if attr.is_empty() {
            let mut pe: usize = ls;
            while pe > 0 {
                let pls: usize = line_start_of(&b, pe - 1);
                let mut pl: String = String::new();
                src_trim(&b, pls, pe - 1, &mut pl);
                if pl.is_empty() {
                    pe = pls;
                    continue;
                }
                if pl.starts_with("#[cfg") {
                    attr = pl.clone();
                    attr_start = pls;
                }
                break;
            }
        }
        let mut drop_mod: bool = false;
        if !attr.is_empty() {
            if attr.starts_with("#[cfg_attr") {
                return Err(String::from("inline-mod mit cfg_attr wird nicht unterstützt"));
            }
            let pred: String = inline_cfg_pred(&attr);
            if pred == "test" {
                drop_mod = true;
            } else if pred == "not(test)" {
                drop_mod = false;
            } else {
                return Err(String::from("inline-mod: cfg auf inline-modulen nur als cfg(test)/cfg(not(test)) unterstützt"));
            }
        }
        let mut dd: i32 = 1;
        let mut q: usize = p + 1;
        while q < n {
            let cq: u8 = b[q];
            if cq == b'"' {
                q = src_skip_string(&b, q);
                continue;
            }
            if cq == b'\'' {
                q = src_skip_char_or_lifetime(&b, q);
                continue;
            }
            if cq == b'/' && q + 1 < n && (b[q + 1] == b'/' || b[q + 1] == b'*') {
                q = src_skip_comment(&b, q);
                continue;
            }
            if cq == b'{' {
                dd += 1;
            } else if cq == b'}' {
                dd -= 1;
                if dd == 0 {
                    break;
                }
            }
            q += 1;
        }
        if q >= n {
            return Err(String::from("inline-mod ohne schließende klammer"));
        }
        if drop_mod {
            let dseg: String = src[last..attr_start].to_string();
            out.push_str(dseg.as_str());
            last = q + 1;
            i = q + 1;
            changed = true;
            continue;
        }
        let inner: String = src[p + 1..q].to_string();
        let mut child: String = name.clone();
        if !cur.is_empty() {
            child = format!("{}::{}", cur, name);
        }
        let iv: String = inline_mod_expand(inner.as_str(), child.as_str(), depth + 1)?;
        let inn2: String = if iv.is_empty() { inner.to_string() } else { iv };
        let seg: String = src[last..i].to_string();
        out.push_str(seg.as_str());
        let open_m: String = format!("use \"{}\";\n", child);
        out.push_str(open_m.as_str());
        out.push_str(inn2.as_str());
        let close_m: String = format!("\nuse \"{}\";\n", cur);
        out.push_str(close_m.as_str());
        last = q + 1;
        i = q + 1;
        changed = true;
    }
    if !changed {
        return Ok(String::new());
    }
    let tail: String = src[last..n].to_string();
    out.push_str(tail.as_str());
    Ok(out)
}

fn msg_quoted_tail(msg: &str) -> String {
    let b = msg.as_bytes();
    let mut last_start: i32 = -1;
    let mut i: usize = 0;
    while i < b.len() {
        if b[i] == 39 {
            let s: usize = i + 1;
            let mut j: usize = s;
            while j < b.len() && b[j] != 39 {
                j += 1;
            }
            if j < b.len() {
                last_start = s as i32;
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    if last_start < 0 {
        return String::new();
    }
    let s0: usize = last_start as usize;
    let mut j: usize = s0;
    while j < b.len() && b[j] != 39 {
        j += 1;
    }
    msg[s0..j].to_string()
}

fn src_pos_of(src: &str, frag: &str) -> (usize, usize) {
    if frag.is_empty() {
        return (0, 0);
    }
    let b = src.as_bytes();
    let f = frag.as_bytes();
    let mut i: usize = 0;
    while i + f.len() <= b.len() {
        let mut k: usize = 0;
        let mut ok: bool = true;
        while k < f.len() {
            if b[i + k] != f[k] {
                ok = false;
            }
            k += 1;
        }
        if ok {
            let mut ln: usize = 1;
            let mut col: usize = 1;
            let mut q: usize = 0;
            while q < i {
                if b[q] == 10 {
                    ln += 1;
                    col = 1;
                } else {
                    col += 1;
                }
                q += 1;
            }
            return (ln, col);
        }
        i += 1;
    }
    (0, 0)
}

fn parse_expand_err(msg: String, src: &str) -> ParseError {
    let frag: String = msg_quoted_tail(&msg);
    let (ln, cl) = src_pos_of(src, frag.as_str());
    ParseError {
        msg,
        line: ln,
        col: cl,
    }
}

pub fn parse(src: &str) -> Result<AstProgram, ParseError> {
    let msrc0: String = inline_mod_expand(src, "", 0)
        .map_err(|msg: String| parse_expand_err(msg, src))?;
    let msrc_ref: &str = if msrc0.is_empty() {
        src
    } else {
        msrc0.as_str()
    };
    let esrc0: String = expand_src_text_macros(msrc_ref)
        .map_err(|msg: String| parse_expand_err(msg, msrc_ref))?;
    let esrc_ref: &str = if esrc0.is_empty() {
        msrc_ref
    } else {
        esrc0.as_str()
    };
    let lxr: LexOut = lex_with_flag(esrc_ref).map_err(|e: LexError| ParseError {
        msg: e.msg,
        line: e.line,
        col: e.col,
    })?;
    let mut toks: Vec<TokPos> = lxr.toks;
    let has_mr: bool = lxr.has_macro;
    if has_mr {
        toks = expand_macros(toks)?;
    } else if lxr.has_unknown_bang {
        let mut ui: usize = 0;
        let mut uname: String = String::new();
        while ui + 1 < toks.len() {
            let tp: TokPos = toks[ui].clone();
            let nm: String = tok_ident(&tp.tok);
            if !nm.is_empty() && !macro_builtin(&nm) {
                let tn: TokPos = toks[ui + 1].clone();
                if tok_is_punct(&tn.tok, Punct::Not) {
                    uname = nm.clone();
                    break;
                }
            }
            ui += 1;
        }
        return Err(ParseError {
            msg: format!("unbekanntes makro '{uname}' (nicht definiert)"),
            line: 1,
            col: 1,
        });
    }
    let fut_marker: String = format!("{}{}", "Future", "<");
    if src.contains(&fut_marker) && toks_has_ident(&toks, "Future") {
        toks = norm_future_types(toks);
    }
    let self_marker: String = format!("{}{}", "Self", "::");
    if src.contains(&self_marker) && toks_has_ident(&toks, "Self") {
        toks = norm_assoc_types(toks);
    }
    let dyn_marker: String = format!("{}{}", "dy", "n ");
    if src.contains(&dyn_marker) && toks_has_ident(&toks, "dyn") {
        toks = norm_dyn_params(toks);
    }
    let ecap: usize = src.len() / 36 + 256;
    let pexprs: Vec<Expr> = Vec::with_capacity(ecap);
    let mut p: Parser = Parser {
        toks,
        cur_module: String::new(),
        opt_vec_names: Vec::new(),
        features: Vec::new(),
        deref_ok: false,
        ret_scalar_ctx: false,
        iter_ret: false,
        saw_canonicalize: false,
        saw_env_var: false,
        marker_mode: false,
        use_alias: Vec::new(),
        use_path: Vec::new(),
        use_globs: Vec::new(),
        use_glob_mods: Vec::new(),
        type_vis: Vec::new(),
        impl_consts: Vec::new(),
        trait_assoc_tr: Vec::new(),
        trait_assoc_name: Vec::new(),
        trait_const_tr: Vec::new(),
        trait_const_name: Vec::new(),
        exprs: pexprs,
        pos: 0,
        nest: 0,
        struct_free: 0,
        struct_names: Vec::new(),
        union_names: Vec::new(),
        packed_names: Vec::new(),
        union_field_names_flat: Vec::new(),
        union_field_off: Vec::new(),
        enum_names: Vec::new(),
        methods: Vec::new(),
        const_names: Vec::new(),
        cur_tparams: Vec::new(),
        trait_methods: Vec::new(),
        trait_def_names: Vec::new(),
        trait_def_trait: Vec::new(),
        trait_def_meth: Vec::new(),
        pending_impls: Vec::new(),
        esf_keys: Vec::new(),
        esf_fields_flat: Vec::new(),
        esf_fields_off: Vec::new(),
        synth_structs: Vec::new(),
        pending_tuple_binds: Vec::new(),
        synth_name: String::new(),
        debug_names: Vec::new(),
        rng_gid: NO_EXPR,
        has_rng_guard: false,
        async_depth: 0,
        async_vars: Vec::new(),
        clo_names: Vec::new(),
        clo_params: Vec::new(),
        clo_poff: Vec::new(),
        clo_body: Vec::new(),
        repr_names: Vec::new(),
        repr_sizes: Vec::new(),
        repr_aligns: Vec::new(),
        repr_fnames: Vec::new(),
        repr_foffs: Vec::new(),
        repr_fty: Vec::new(),
        var_struct_keys: Vec::new(),
        var_struct_vals: Vec::new(),
        in_unsafe: false,
        last_cast_ptr: false,
        last_cast_elem: Ty::Unit,
    };
    p.exprs.push(Expr::Unreachable);
    let mut pi9: usize = 0;
    while pi9 < p.toks.len() {
        let t9: TokPos = p.toks[pi9].clone();
        pi9 += 1;
        if let Tok::Kw(Kw::Const) = t9.tok {
            if let Some(Tok::Ident(n)) = p.tok_at(pi9) {
                p.const_names.push(n.clone());
                let mut j: usize = pi9 + 1;
                let mut eq: i64 = -1;
                while j < p.toks.len() {
                    let tp: TokPos = p.toks[j].clone();
                    if let Tok::Punct(Punct::Assign) = tp.tok {
                        eq = j as i64;
                        break;
                    }
                    if let Tok::Punct(Punct::Semicolon) = tp.tok {
                        break;
                    }
                    j += 1;
                }
                if eq >= 0 {
                    let mut etoks: Vec<Tok> = Vec::new();
                    let mut k9: usize = eq as usize + 1;
                    while k9 < p.toks.len() {
                        let tp: TokPos = p.toks[k9].clone();
                        if let Tok::Punct(Punct::Semicolon) = tp.tok {
                            break;
                        }
                        if let Tok::Punct(Punct::LBrace) = tp.tok {
                            break;
                        }
                        etoks.push(tp.tok);
                        k9 += 1;
                    }
                    let val9: i64 = p.arr_eval_full(&etoks);
                    if val9 >= 0 {
                        p.synth_structs.push(StructDecl {
                            derive_mask: 0,
                            name: format!("__const_val#{}", n),
                            tparams: Vec::new(),
                            const_names: Vec::new(),
                            field_arr: vec![format!("{}", val9)],
                            fields: Vec::new(),
                            field_names: Vec::new(),
                            field_tys: Vec::new(),
                            field_custom: Vec::new(),
                            field_custom_flat: Vec::new(),
                            field_vec: Vec::new(),
                            field_vec_name: Vec::new(),
                            field_opt_elem: Vec::new(),
                            field_opt_name: Vec::new(),
                        });
                    }
                }
            }
        }
        if let Tok::Kw(Kw::Static) = t9.tok {
            if let Some(Tok::Ident(n)) = p.tok_at(pi9) {
                p.const_names.push(n);
            }
        }
        if let Tok::Kw(Kw::Struct) = t9.tok {
            if let Some(Tok::Ident(n)) = p.tok_at(pi9) {
                p.struct_names.push(n);
            }
        }
        if let Tok::Kw(Kw::Enum) = t9.tok {
            if let Some(Tok::Ident(n)) = p.tok_at(pi9) {
                if !p.enum_names.contains(&n) {
                    p.enum_names.push(n);
                }
            }
        }
    }
    let mut structs: Vec<StructDecl> = Vec::new();
    let mut enums: Vec<EnumDecl> = Vec::new();
    let mut consts: Vec<ConstDecl> = Vec::new();
    let mut static_muts: Vec<StaticMutDecl> = Vec::new();
    let mut fns: Vec<FuncDecl> = Vec::new();
    let mut imports: Vec<ImportDecl> = Vec::new();
    let mut copy_types: Vec<String> = Vec::new();
    while p.more() {
        let mut dbg_flag: bool = false;
        let mut copy_flag: bool = false;
        let mut clone_flag: bool = false;
        let mut peq_flag: bool = false;
        let mut pord_flag: bool = false;
        let mut eq_flag: bool = false;
        let mut ord_flag: bool = false;
        let mut skip_cfg: bool = false;
        let mut repr_attr: String = String::new();
        let mut link_module: String = String::new();
        loop {
            let at0: Option<Tok> = p.tok_at(p.pos);
            let mut is_skippable = false;
            let mut has_dbg = false;
            if let Some(tp0) = at0 {
                if let Tok::Attr(text) = tp0 {
                    if text.starts_with("repr(") {
                        repr_attr = text.clone();
                    }
                    if text.starts_with("link(") {
                        link_module = link_import_module(&text);
                    }
                    is_skippable = text.starts_with("derive(")
                        || text.starts_with("link(")
                        || text.starts_with("cfg(")
                        || text.starts_with("cfg_attr(")
                        || text.starts_with("allow(")
                        || text == "macro_export"
                        || text == "macro_use"
                        || attr_ignorable(&text);
                    if text.starts_with("cfg(") && !cfg_item_keep_f(text.clone(), &p.features) {
                        skip_cfg = true;
                    }
                    if text.starts_with("cfg_attr(") {
                        let mut cattr_i: String = String::new();
                        let ck_i: bool = cfg_attr_keep(&text, &p.features, &mut cattr_i);
                        if ck_i && cattr_i.starts_with("derive(") && attr_has_debug(cattr_i.clone()) {
                            has_dbg = true;
                        }
                        if ck_i && cattr_i.starts_with("derive(") {
                            if attr_has_word(cattr_i.clone(), String::from("Clone")) {
                                clone_flag = true;
                            }
                            if attr_has_word(cattr_i.clone(), String::from("PartialEq")) {
                                peq_flag = true;
                            }
                            if attr_has_word(cattr_i.clone(), String::from("PartialOrd")) {
                                pord_flag = true;
                            }
                            if attr_has_word(cattr_i.clone(), String::from("Eq")) {
                                eq_flag = true;
                            }
                            if attr_has_word(cattr_i.clone(), String::from("Ord")) {
                                ord_flag = true;
                            }
                        }
                        if ck_i
                            && cattr_i.starts_with("cfg(")
                            && !cfg_item_keep_f(cattr_i.clone(), &p.features)
                        {
                            skip_cfg = true;
                        }
                    }
                    if is_skippable && text.starts_with("derive(") && attr_has_debug(text.clone()) {
                        has_dbg = true;
                    }
                    if is_skippable && text.starts_with("derive(") && attr_has_copy(text.clone()) {
                        copy_flag = true;
                    }
                    if is_skippable && text.starts_with("derive(") {
                        if attr_has_word(text.clone(), String::from("Clone")) {
                            clone_flag = true;
                        }
                        if attr_has_word(text.clone(), String::from("PartialEq")) {
                            peq_flag = true;
                        }
                        if attr_has_word(text.clone(), String::from("PartialOrd")) {
                            pord_flag = true;
                        }
                        if attr_has_word(text.clone(), String::from("Eq")) {
                            eq_flag = true;
                        }
                        if attr_has_word(text.clone(), String::from("Ord")) {
                            ord_flag = true;
                        }
                    }
                }
            }
            if is_skippable {
                if has_dbg {
                    dbg_flag = true;
                }
                p.bump();
            } else {
                break;
            }
        }
        if !p.more() {
            break;
        }
        if p.is_punct(Punct::Semicolon) {
            p.bump();
            continue;
        }
        let tp0: TokPos = p.toks[p.pos].clone();
        let tk0: Tok = tp0.tok;
        if let Tok::Attr(atext) = &tk0 {
            if atext.starts_with("features(") {
                let fs0: Vec<String> = parse_features_attr(atext);
                p.features = fs0;
                p.bump();
                continue;
            }
            if atext.starts_with("profile(") && atext.ends_with(")") {
                let n: usize = atext.len();
                let inner: String = atext[8..n - 1].trim().to_string();
                if inner == "debug_assertions" && !feat_has(&p.features, &String::from("\u{1}debug_assertions")) {
                    p.features.push(String::from("\u{1}debug_assertions"));
                }
                p.bump();
                continue;
            }
        }
        if skip_cfg {
            p.skip_item()?;
            continue;
        }
        let mut item_vis: String = String::new();
        let mut ec_pub: bool = false;
        let mut ec_here: bool = false;
        if p.is_kw(Kw::Extern) && matches!(p.tok_at(p.pos + 1), Some(Tok::Ident(n)) if n == "crate")
        {
            ec_here = true;
        }
        if p.is_kw(Kw::Pub)
            && p.peek_kw(1) == Some(Kw::Extern)
            && matches!(p.tok_at(p.pos + 2), Some(Tok::Ident(n2)) if n2 == "crate")
        {
            ec_pub = true;
            ec_here = true;
        }
        if ec_here {
            if ec_pub {
                p.bump();
            }
            p.bump();
            p.bump();
            while p.more() && !p.is_punct(Punct::Semicolon) && !p.is_kw(Kw::As) {
                p.bump();
            }
            if p.is_kw(Kw::As) {
                p.bump();
                p.bump();
            }
            p.expect_punct(Punct::Semicolon, "';' nach extern crate")?;
            continue;
        }
        if p.is_kw(Kw::Extern)
            && matches!(p.tok_at(p.pos + 1), Some(Tok::Str(s0)) if s0 == "C")
            && p.peek_punct(2) == Some(Punct::LBrace)
        {
            let mut mod0: String = link_module.clone();
            if mod0.is_empty() {
                mod0 = String::from("env");
            }
            p.parse_extern_imports(&mod0, &mut imports)?;
            continue;
        }
        if p.is_kw(Kw::Pub) {
            let mut k2: Option<Kw> = p.peek_kw(1);
            if p.peek_punct(1) == Some(Punct::LParen) {
                k2 = p.kw_after_pub_scope();
            }
            let mut consume: bool = false;
            if let Some(k3) = k2 {
                if k3 == Kw::Struct
                    || k3 == Kw::Enum
                    || k3 == Kw::Impl
                    || k3 == Kw::Const
                    || k3 == Kw::Static
                    || k3 == Kw::Use
                    || k3 == Kw::Mod
                {
                    consume = true;
                }
            }
            if consume {
                let mut keep_pub: bool = false;
                if k2 == Some(Kw::Const) && p.peek_kw(2) == Some(Kw::Fn) {
                    keep_pub = true;
                }
                if !keep_pub {
                    item_vis = p.pub_scope_text();
                    p.bump();
                    if p.is_punct(Punct::LParen) {
                        p.skip_balanced_parens()?;
                    }
                }
            }
        }
        if (p.is_kw(Kw::Const) && p.peek_kw(1) != Some(Kw::Fn))
            || p.is_kw(Kw::Static)
            || (p.is_kw(Kw::Pub)
                && (p.peek_kw(1) == Some(Kw::Static)
                    || (p.peek_kw(1) == Some(Kw::Const)
                        && p.peek_kw(2) != Some(Kw::Fn))))
        {
            p.parse_const_decl(&mut consts, &mut static_muts)?;
            continue;
        }
        if p.is_kw(Kw::Use) {
            p.skip_use()?;
            continue;
        }
        if p.is_kw(Kw::Mod) || (p.is_kw(Kw::Pub) && p.peek_kw(1) == Some(Kw::Mod)) {
            p.skip_mod()?;
            continue;
        }
        if p.is_trait_start() {
            p.parse_trait_item()?;
            continue;
        }
        let mut is_union_item: bool = false;
        if let Some(Tok::Ident(un0)) = p.tok_at(p.pos) {
            if un0 == "union" {
                is_union_item = true;
            }
        }
        if p.is_kw(Kw::Struct) || is_union_item {
            let mut repr_c_flag: bool = false;
            if repr_attr.starts_with("repr(C)") || repr_attr.starts_with("repr(C,") {
                repr_c_flag = true;
            }
            p.parse_struct(&mut structs, dbg_flag, item_vis.clone(), repr_c_flag, is_union_item)?;
            if !repr_attr.is_empty() {
                let nf: usize = structs[structs.len() - 1].fields.len();
                validate_repr_attr(&repr_attr, nf)?;
            }
            if repr_attr.contains("packed") && !is_union_item {
                let pn0: String = structs[structs.len() - 1].name.clone();
                p.packed_names.push(pn0);
            }
            let mut dm0: u32 = 0;
            if copy_flag {
                dm0 = dm0 | 1;
                let cn0: String = structs[structs.len() - 1].name.clone();
                copy_types.push(cn0);
            }
            if clone_flag {
                dm0 = dm0 | 2;
            }
            if peq_flag {
                dm0 = dm0 | 4;
            }
            if pord_flag {
                dm0 = dm0 | 8;
            }
            if eq_flag {
                dm0 = dm0 | 16;
            }
            if ord_flag {
                dm0 = dm0 | 32;
            }
            let sl0: usize = structs.len() - 1;
            structs[sl0].derive_mask = dm0;
            let mut want_al: i64 = 0;
            if let Some(ap) = repr_attr.find("align(") {
                let mut nb: Vec<u8> = Vec::new();
                let mut ai: usize = ap + 6;
                let rb = repr_attr.as_bytes();
                while ai < rb.len() {
                    if rb[ai] >= 48 && rb[ai] <= 57 {
                        nb.push(rb[ai]);
                    } else {
                        break;
                    }
                    ai += 1;
                }
                let mut vv: i64 = 0;
                for b0 in nb.iter() {
                    vv = vv * 10 + (*b0 as i64 - 48);
                }
                want_al = vv;
            }
            if want_al > 0 {
                let sname: String = structs[structs.len() - 1].name.clone();
                let mut ri2: usize = 0;
                while ri2 < p.repr_names.len() {
                    if p.repr_names[ri2] == sname {
                        if want_al > p.repr_aligns[ri2] {
                            p.repr_aligns[ri2] = want_al;
                        }
                        let al0: i64 = p.repr_aligns[ri2];
                        let mut sz0: i64 = p.repr_sizes[ri2];
                        if sz0 % al0 != 0 {
                            sz0 = (sz0 / al0 + 1) * al0;
                        }
                        p.repr_sizes[ri2] = sz0;
                    }
                    ri2 += 1;
                }
            }
            continue;
        }
        if p.is_kw(Kw::Enum) {
            p.parse_enum(&mut enums, dbg_flag, item_vis.clone())?;
            let mut repr_c_e: bool = false;
            if repr_attr.starts_with("repr(C)") || repr_attr.starts_with("repr(C,") {
                repr_c_e = true;
            }
            if repr_c_e && !enums.is_empty() {
                let ed: EnumDecl = enums[enums.len() - 1].clone();
                let mut psz: i64 = 0;
                let mut pal: i64 = 1;
                let eok: bool = true;
                let mut vi: usize = 0;
                while vi < ed.variant_ptys_off.len() {
                    let pi0: usize = ed.variant_ptys_off[vi] as usize;
                    let mut pi1: usize = ed.variant_ptys_flat.len();
                    if vi + 1 < ed.variant_ptys_off.len() {
                        pi1 = ed.variant_ptys_off[vi + 1] as usize;
                    }
                    let mut pj: usize = pi0;
                    while pj < pi1 {
                        let tv: Ty = ed.variant_ptys_flat[pj];
                        let mut csz: i64 = 0;
                        let mut cal: i64 = 0;
                        let mut have_c: bool = false;
                        let mut cs: Option<String> = None;
                        if pj < ed.variant_custom_flat.len() {
                            let pc2: Option<String> = ed.variant_custom_flat[pj].clone();
                            cs = pc2;
                        }
                        {
                            if let Some(cn) = &cs {
                                if cn == "String" {
                                    csz = 12;
                                    cal = 4;
                                    have_c = true;
                                } else {
                                    let mut ri: usize = 0;
                                    while ri < p.repr_names.len() {
                                        if p.repr_names[ri] == *cn {
                                            csz = p.repr_sizes[ri];
                                            cal = p.repr_aligns[ri];
                                            have_c = true;
                                        }
                                        ri += 1;
                                    }
                                }
                            }
                        }
                        if !have_c {
                            if tv == Ty::I64 || tv == Ty::F64 {
                                csz = 8;
                                cal = 8;
                            } else if tv == Ty::Str {
                                csz = 8;
                                cal = 4;
                            } else if tv == Ty::Bool || tv == Ty::U8 {
                                csz = 1;
                                cal = 1;
                            } else if tv == Ty::Unit {
                                csz = 0;
                                cal = 1;
                            } else {
                                csz = 4;
                                cal = 4;
                            }
                        }
                        if csz > psz {
                            psz = csz;
                        }
                        if cal > pal {
                            pal = cal;
                        }
                        pj += 1;
                    }
                    vi += 1;
                }
                if eok {
                    let mut off: i64 = 4;
                    if off % pal != 0 {
                        off = (off / pal + 1) * pal;
                    }
                    let mut al: i64 = pal;
                    if al < 4 {
                        al = 4;
                    }
                    let mut szv: i64 = off + psz;
                    if szv % al != 0 {
                        szv = (szv / al + 1) * al;
                    }
                    let mut want_al2: i64 = 0;
                    if let Some(ap2) = repr_attr.find("align(") {
                        let mut nb2: Vec<u8> = Vec::new();
                        let rb2 = repr_attr.as_bytes();
                        let mut ai2: usize = ap2 + 6;
                        while ai2 < rb2.len() {
                            if rb2[ai2] >= 48 && rb2[ai2] <= 57 {
                                nb2.push(rb2[ai2]);
                            } else {
                                break;
                            }
                            ai2 += 1;
                        }
                        let mut vv2: i64 = 0;
                        for b2 in nb2.iter() {
                            vv2 = vv2 * 10 + (*b2 as i64 - 48);
                        }
                        want_al2 = vv2;
                    }
                    if want_al2 > al {
                        al = want_al2;
                    }
                    if szv % al != 0 {
                        szv = (szv / al + 1) * al;
                    }
                    p.repr_names.push(ed.name.clone());
                    p.repr_sizes.push(szv);
                    p.repr_aligns.push(al);
                }
            }
            let mut dme: u32 = 0;
            if copy_flag && !enums.is_empty() {
                dme = dme | 1;
                let ce0: String = enums[enums.len() - 1].name.clone();
                copy_types.push(ce0);
            }
            if clone_flag {
                dme = dme | 2;
            }
            if peq_flag {
                dme = dme | 4;
            }
            if pord_flag {
                dme = dme | 8;
            }
            if eq_flag {
                dme = dme | 16;
            }
            if ord_flag {
                dme = dme | 32;
            }
            if !enums.is_empty() {
                let el0: usize = enums.len() - 1;
                enums[el0].derive_mask = dme;
            }
            continue;
        }
        if p.is_kw(Kw::Impl) {
            p.parse_impl(&mut fns)?;
            continue;
        }
        let mut fd_top: FuncDecl = p.parse_fn()?;
        let mut need_mangle: bool = false;
        if !p.cur_module.is_empty() && !fd_top.export {
            let n0: String = fd_top.name.clone();
            let nb0 = n0.as_bytes();
            let mut has_dc: bool = false;
            let mut i: usize = 0;
            while i + 1 < nb0.len() {
                if nb0[i] == b':' && nb0[i + 1] == b':' {
                    has_dc = true;
                }
                i += 1;
            }
            if !has_dc {
                need_mangle = true;
            }
        }
        if need_mangle {
            fd_top.name = format!("{}::{}", p.cur_module, fd_top.name);
        }
        fns.push(fd_top);
    }
    let mut cinsts: Vec<StructDecl> = Vec::new();
    let mut cseen_names: Vec<String> = Vec::new();
    let mut cseen_vals: Vec<i64> = Vec::new();
    let mut kept: Vec<StructDecl> = Vec::new();
    let mut qi: usize = 0;
    while qi < p.synth_structs.len() {
        let sdq: StructDecl = p.synth_structs[qi].clone();
        let req: String = sdq.name.clone();
        qi += 1;
        if !req.starts_with("__const_req#") {
            kept.push(sdq);
            continue;
        }
        let mut val: i64 = 0;
        let mut h1: i32 = -1;
        let mut h2: i32 = -1;
        let rb = req.as_bytes();
        let mut ri: usize = 0;
        while ri < rb.len() {
            if rb[ri] == b'#' {
                if h1 < 0 {
                    h1 = ri as i32;
                } else if h2 < 0 {
                    h2 = ri as i32;
                }
            }
            ri += 1;
        }
        if h1 < 0 || h2 < 0 || h2 <= h1 {
            return Err(ParseError {
                msg: format!("const-generic: ungültige anforderung '{req}'"),
                line: 1,
                col: 1,
            });
        }
        let base: String = req[h1 as usize + 1..h2 as usize].to_string();
        let mut di: usize = h2 as usize + 1;
        while di < rb.len() {
            val = val * 10 + (rb[di] - b'0') as i64;
            di += 1;
        }
        let mut dup: bool = false;
        let mut si0: usize = 0;
        while si0 < cseen_names.len() {
            if cseen_names[si0] == base {
                if cseen_vals[si0] == val {
                    dup = true;
                }
            }
            si0 += 1;
        }
        if dup {
            continue;
        }
        cseen_names.push(base.clone());
        cseen_vals.push(val);
        let mut tpl_i: i32 = -1;
        let mut ti0: usize = 0;
        while ti0 < structs.len() {
            let sd0: StructDecl = structs[ti0].clone();
            if sd0.name == base && !sd0.const_names.is_empty() {
                tpl_i = ti0 as i32;
            }
            ti0 += 1;
        }
        if tpl_i < 0 {
            return Err(ParseError {
                msg: format!(
                    "const-generic '{}': kein struct mit 'const'-parameter gefunden",
                    base
                ),
                line: 1,
                col: 1,
            });
        }
        let tpl: StructDecl = structs[tpl_i as usize].clone();
        let cname: String = tpl.const_names[0].clone();
        let vstr: String = format!("{}", val);
        let mut farr: Vec<String> = Vec::new();
        let mut fi0: usize = 0;
        while fi0 < tpl.field_arr.len() {
            let spec: String = tpl.field_arr[fi0].clone();
            if spec == cname {
                farr.push(vstr.clone());
            } else {
                farr.push(spec);
            }
            fi0 += 1;
        }
        cinsts.push(StructDecl {
            derive_mask: 0,
            name: format!("{}${}", base, vstr),
            tparams: Vec::new(),
            const_names: Vec::new(),
            field_arr: farr,
            fields: tpl.fields.clone(),
            field_names: tpl.field_names.clone(),
            field_tys: tpl.field_tys.clone(),
            field_custom: tpl.field_custom.clone(),
            field_custom_flat: tpl.field_custom_flat.clone(),
            field_vec: tpl.field_vec.clone(),
            field_vec_name: tpl.field_vec_name.clone(),
            field_opt_elem: tpl.field_opt_elem.clone(),
            field_opt_name: tpl.field_opt_name.clone(),
        });
    }
    p.synth_structs = kept;
    structs.extend(cinsts);
    let mut ekept: Vec<StructDecl> = Vec::new();
    let mut ei9: usize = 0;
    while ei9 < p.synth_structs.len() {
        let sdq: StructDecl = p.synth_structs[ei9].clone();
        let req: String = sdq.name.clone();
        ei9 += 1;
        if !req.starts_with("__const_ereq#") {
            ekept.push(sdq);
            continue;
        }
        let mut val: i64 = 0;
        let mut h1: i32 = -1;
        let mut h2: i32 = -1;
        let rb = req.as_bytes();
        let mut ri: usize = 0;
        while ri < rb.len() {
            if rb[ri] == b'#' {
                if h1 < 0 {
                    h1 = ri as i32;
                } else if h2 < 0 {
                    h2 = ri as i32;
                }
            }
            ri += 1;
        }
        if h1 < 0 || h2 < 0 || h2 <= h1 {
            return Err(ParseError {
                msg: format!("const-enum: ungültige anforderung '{req}'"),
                line: 1,
                col: 1,
            });
        }
        let ebase: String = req[h1 as usize + 1..h2 as usize].to_string();
        let mut di8: usize = h2 as usize + 1;
        while di8 < rb.len() {
            val = val * 10 + (rb[di8] - b'0') as i64;
            di8 += 1;
        }
        let mut tpl_i: i32 = -1;
        let mut ti9: usize = 0;
        while ti9 < enums.len() {
            let ed0: EnumDecl = enums[ti9].clone();
            if ed0.name == ebase && !ed0.const_names.is_empty() {
                tpl_i = ti9 as i32;
            }
            ti9 += 1;
        }
        if tpl_i < 0 {
            return Err(ParseError {
                msg: format!(
                    "const-enum '{}': kein enum mit 'const'-parameter gefunden",
                    ebase
                ),
                line: 1,
                col: 1,
            });
        }
        let tpl: EnumDecl = enums[tpl_i as usize].clone();
        let vstr: String = format!("{}", val);
        enums.push(EnumDecl {
            derive_mask: 0,
            name: format!("{}${}", ebase, vstr),
            tparams: Vec::new(),
            const_names: Vec::new(),
            default_variant: tpl.default_variant,
            variants: tpl.variants.clone(),
            zero_variant: tpl.zero_variant.clone(),
            zero_ptys: tpl.zero_ptys.clone(),
            variant_name_flat: tpl.variant_name_flat.clone(),
            variant_ptys_flat: tpl.variant_ptys_flat.clone(),
            variant_ptys_off: tpl.variant_ptys_off.clone(),
            variant_custom: tpl.variant_custom.clone(),
            variant_custom_flat: tpl.variant_custom_flat.clone(),
            variant_named: tpl.variant_named.clone(),
            variant_widths: tpl.variant_widths.clone(),
            variant_vec_scalar: tpl.variant_vec_scalar.clone(),
            variant_vec_named: tpl.variant_vec_named.clone(),
            variant_widths_flat: tpl.variant_widths_flat.clone(),
            variant_vec_scalar_flat: tpl.variant_vec_scalar_flat.clone(),
            variant_vec_named_flat: tpl.variant_vec_named_flat.clone(),
            variant_named_flat: tpl.variant_named_flat.clone(),
            variant_named_off: tpl.variant_named_off.clone(),
            variant_flat_off: tpl.variant_flat_off.clone(),
        });
    }
    p.synth_structs = ekept;
    let mut fkept: Vec<StructDecl> = Vec::new();
    let mut fi8: usize = 0;
    while fi8 < p.synth_structs.len() {
        let sdq: StructDecl = p.synth_structs[fi8].clone();
        let req: String = sdq.name.clone();
        fi8 += 1;
        if req.starts_with("__const_val#") {
            continue;
        }
        if !req.starts_with("__const_freq#") {
            fkept.push(sdq);
            continue;
        }
        let mut segs: Vec<String> = Vec::new();
        for sg in req.split("#") {
            segs.push(sg.to_string());
        }
        if segs.len() < 3 {
            return Err(ParseError {
                msg: format!("const-fn: ungültige anforderung '{req}'"),
                line: 1,
                col: 1,
            });
        }
        let fbase: String = segs[1].clone();
        let mut vals: Vec<i64> = Vec::new();
        let mut sgi: usize = 2;
        while sgi < segs.len() {
            let vs: String = segs[sgi].clone();
            sgi += 1;
            let vb = vs.as_bytes();
            let mut vv: i64 = 0;
            let mut neg: bool = false;
            let mut vk: usize = 0;
            if vk < vb.len() && vb[vk] == b'-' {
                neg = true;
                vk += 1;
            }
            if vk >= vb.len() {
                return Err(ParseError {
                    msg: format!("const-fn: ungültiger wert '{vs}'"),
                    line: 1,
                    col: 1,
                });
            }
            while vk < vb.len() {
                vv = vv * 10 + (vb[vk] - b'0') as i64;
                vk += 1;
            }
            if neg {
                vv = 0 - vv;
            }
            vals.push(vv);
        }
        let mut iname: String = fbase.clone();
        let mut vni: usize = 0;
        while vni < vals.len() {
            let vv2: i64 = vals[vni];
            iname = format!("{iname}${vv2}");
            vni += 1;
        }
        let mut have: bool = false;
        let mut fi7: usize = 0;
        while fi7 < fns.len() {
            let fd0: FuncDecl = fns[fi7].clone();
            if fd0.name == iname {
                have = true;
            }
            fi7 += 1;
        }
        if have {
            continue;
        }
        let mut tpl_i: i32 = -1;
        let mut ti7: usize = 0;
        while ti7 < fns.len() {
            let fd0: FuncDecl = fns[ti7].clone();
            if fd0.name == fbase && !fd0.const_names.is_empty() {
                tpl_i = ti7 as i32;
            }
            ti7 += 1;
        }
        if tpl_i < 0 {
            return Err(ParseError {
                msg: format!(
                    "const-fn '{}': kein fn mit 'const'-parameter gefunden",
                    fbase
                ),
                line: 1,
                col: 1,
            });
        }
        let tpl: FuncDecl = fns[tpl_i as usize].clone();
        fns.push(FuncDecl {
            name: iname,
            tparams: Vec::new(),
            bound_names: Vec::new(),
            bound_traits: Vec::new(),
            const_names: tpl.const_names.clone(),
            const_vals: vals.clone(),
            export: false,
            ..tpl
        });
    }
    p.synth_structs = fkept;
    let mut fkeep2: Vec<FuncDecl> = Vec::new();
    let mut fk2: usize = 0;
    while fk2 < fns.len() {
        let fd7: FuncDecl = fns[fk2].clone();
        fk2 += 1;
        let mut keep7: bool = fd7.const_names.is_empty();
        if !fd7.const_vals.is_empty() {
            keep7 = true;
        }
        if keep7 {
            fkeep2.push(fd7);
        }
    }
    fns = fkeep2;
    let mut tm_keep: Vec<FuncDecl> = Vec::new();
    let mut abi: usize = 0;
    while abi < p.trait_methods.len() {
        let tf: FuncDecl = p.trait_methods[abi].clone();
        let tfn: String = tf.name.clone();
        if tfn.starts_with("__ab$") {
            fns.push(tf);
        } else {
            tm_keep.push(tf);
        }
        abi += 1;
    }
    p.trait_methods = tm_keep;
    p.prepare_fs_canonicalize(&mut fns);
    p.materialize_trait_defaults(&mut fns)?;
    p.materialize_trait_consts();
    p.expand_hm_entries(&structs, &enums);
    let mut extra_structs: Vec<StructDecl> = Vec::new();
    let mut extra_fns: Vec<FuncDecl> = Vec::new();
    p.synth_async_machines(&enums, &structs, &mut fns, &mut extra_structs, &mut extra_fns)?;
    fns.extend(extra_fns);
    let mut esi: usize = 0;
    while esi < extra_structs.len() {
        let s0: StructDecl = extra_structs[esi].clone();
        let mut fv: Vec<String> = Vec::new();
        let mut fi: usize = 0;
        while fi < s0.field_names.len() {
            fv.push(String::from("pub"));
            fi += 1;
        }
        p.type_vis.push(TypeVis {
            name: s0.name,
            module: String::new(),
            vis: String::from("pub"),
            field_vis: fv,
        });
        esi += 1;
    }
    structs.extend(extra_structs);
    let mut ssi: usize = 0;
    while ssi < p.synth_structs.len() {
        let s0: StructDecl = p.synth_structs[ssi].clone();
        let mut fv: Vec<String> = Vec::new();
        let mut fi: usize = 0;
        while fi < s0.field_names.len() {
            fv.push(String::from("pub"));
            fi += 1;
        }
        p.type_vis.push(TypeVis {
            name: s0.name,
            module: String::new(),
            vis: String::from("pub"),
            field_vis: fv,
        });
        ssi += 1;
    }
    structs.extend(p.synth_structs);
    consts.extend(p.impl_consts);
    Ok(AstProgram {
        structs,
        enums,
        consts,
        use_globs: p.use_globs,
        use_glob_mods: p.use_glob_mods,
        static_muts,
        funcs: fns,
        exprs: p.exprs,
        ffi_strict: false,
        debug_types: p.debug_names,
        tr_names: p.trait_def_names,
        tr_req_trait: p.trait_def_trait,
        tr_req_name: p.trait_def_meth,
        type_vis: p.type_vis,
        imports,
        copy_types,
        opt_vec_names: p.opt_vec_names,
    })
}

#[derive(Clone)]
struct PendingTraitImpl {
    tr_name: String,
    tname: String,
    impl_tparams: Vec<String>,
    impl_args: Vec<String>,
    impl_bnames: Vec<String>,
    impl_btraits: Vec<String>,
    mnames: Vec<String>,
}

struct Parser {
    toks: Vec<TokPos>,
    cur_module: String,
    opt_vec_names: Vec<String>,
    deref_ok: bool,
    ret_scalar_ctx: bool,
    iter_ret: bool,
    saw_canonicalize: bool,
    saw_env_var: bool,
    features: Vec<String>,
    marker_mode: bool,
    use_alias: Vec<String>,
    use_path: Vec<String>,
    use_globs: Vec<String>,
    use_glob_mods: Vec<String>,
    type_vis: Vec<TypeVis>,
    impl_consts: Vec<ConstDecl>,
    trait_assoc_tr: Vec<String>,
    trait_assoc_name: Vec<String>,
    trait_const_tr: Vec<String>,
    trait_const_name: Vec<String>,
    exprs: Vec<Expr>,
    pos: usize,
    nest: i32,
    struct_free: usize,
    struct_names: Vec<String>,
    union_names: Vec<String>,
    packed_names: Vec<String>,
    union_field_names_flat: Vec<String>,
    union_field_off: Vec<u32>,
    enum_names: Vec<String>,
    methods: Vec<String>,
    const_names: Vec<String>,
    cur_tparams: Vec<String>,
    trait_methods: Vec<FuncDecl>,
    trait_def_names: Vec<String>,
    trait_def_trait: Vec<String>,
    trait_def_meth: Vec<String>,
    pending_impls: Vec<PendingTraitImpl>,
    esf_keys: Vec<String>,
    esf_fields_flat: Vec<String>,
    esf_fields_off: Vec<u32>,
    synth_structs: Vec<StructDecl>,
    pending_tuple_binds: Vec<Stmt>,
    synth_name: String,
    debug_names: Vec<String>,
    rng_gid: u32,
    has_rng_guard: bool,
    async_depth: usize,
    async_vars: Vec<String>,
    clo_names: Vec<String>,
    clo_params: Vec<String>,
    clo_poff: Vec<u32>,
    clo_body: Vec<u32>,
    repr_names: Vec<String>,
    repr_sizes: Vec<i64>,
    repr_aligns: Vec<i64>,
    repr_fnames: Vec<String>,
    repr_foffs: Vec<i64>,
    repr_fty: Vec<String>,
    var_struct_keys: Vec<String>,
    var_struct_vals: Vec<String>,
    in_unsafe: bool,
    last_cast_ptr: bool,
    last_cast_elem: Ty,
}

struct ArrSym {
    a: i64,
    b: i64,
    has: bool,
    name: String,
    name2: String,
    bad: bool,
}

#[derive(Clone)]
struct AsyncState {
    code: Vec<Stmt>,
    kind: u32,
    next: u32,
    alt: u32,
    cond_id: u32,
}

struct PEntry {
    ty: Ty,
    custom: Option<String>,
    ve: Ty,
    vn: String,
    oe: Ty,
    on: String,
}

struct MatchAlt {
    variant: String,
    inner: Option<String>,
    binds: Vec<String>,
}

#[derive(Clone)]
struct SlicePat {
    pre: Vec<String>,
    suf: Vec<String>,
    dots: bool,
    rest: String,
}

struct SliceArm {
    pat: SlicePat,
    body: Vec<Stmt>,
}

struct IntArm {
    conds: Vec<Expr>,
    body: Vec<Stmt>,
    bind: String,
    guard: Expr,
    has_guard: bool,
}

struct MatchArmGroup {
    alts: Vec<MatchAlt>,
    at_bind: String,
    binds: Vec<String>,
    body: Vec<Stmt>,
    val: Option<Expr>,
    guard: Option<Expr>,
}

fn vec_like_name(n: &String) -> bool {
    n == "Vec" || n == "VecDeque" || n == "LinkedList" || n == "BinaryHeap"
}

fn hm_value_name(v: &String) -> String {
    if v == "String" || v == "str" {
        return "String".to_string();
    }
    if let Some(t) = parse_type_name(v) {
        return Ty::name(t).to_string();
    }
    v.clone()
}

fn payload_ty_of(e: PEntry) -> PayloadTy {
    if e.ve != Ty::Unit {
        if e.vn.is_empty() {
            return PayloadTy::VecScalar(e.ve);
        }
        return PayloadTy::VecNamed(e.vn);
    }
    if let Some(cn) = e.custom {
        if cn == "String" {
            return PayloadTy::Str;
        }
        return PayloadTy::Named(cn);
    }
    if e.ty == Ty::Unit {
        return PayloadTy::Unit;
    }
    PayloadTy::Scalar(e.ty)
}

enum TPat {
    Wild,
    NonePat,
    SomeAny,
    SomeLit(Expr),
    Eq(Expr),
}


const L_OR: u8 = 1;
const L_AND: u8 = 2;
const L_CMP: u8 = 3;
const L_BITOR: u8 = 4;
const L_BITXOR: u8 = 5;
const L_BITAND: u8 = 6;
const L_SHIFT: u8 = 7;
const L_ADD: u8 = 8;
const L_MUL: u8 = 9;

fn op_level(t: &Tok) -> Option<(u8, BinOp)> {
    let p = match t {
        Tok::Punct(p) => *p,
        _ => return None,
    };
    if p == Punct::OrOr {
        return Some((L_OR, BinOp::Or));
    }
    if p == Punct::AndAnd {
        return Some((L_AND, BinOp::And));
    }
    if p == Punct::Eq {
        return Some((L_CMP, BinOp::Eq));
    }
    if p == Punct::Ne {
        return Some((L_CMP, BinOp::Ne));
    }
    if p == Punct::Lt {
        return Some((L_CMP, BinOp::Lt));
    }
    if p == Punct::Le {
        return Some((L_CMP, BinOp::Le));
    }
    if p == Punct::Gt {
        return Some((L_CMP, BinOp::Gt));
    }
    if p == Punct::Ge {
        return Some((L_CMP, BinOp::Ge));
    }
    if p == Punct::Pipe {
        return Some((L_BITOR, BinOp::BitOr));
    }
    if p == Punct::Caret {
        return Some((L_BITXOR, BinOp::BitXor));
    }
    if p == Punct::Amp {
        return Some((L_BITAND, BinOp::BitAnd));
    }
    if p == Punct::Shl {
        return Some((L_SHIFT, BinOp::Shl));
    }
    if p == Punct::Shr {
        return Some((L_SHIFT, BinOp::Shr));
    }
    if p == Punct::Plus {
        return Some((L_ADD, BinOp::Add));
    }
    if p == Punct::Minus {
        return Some((L_ADD, BinOp::Sub));
    }
    if p == Punct::Star {
        return Some((L_MUL, BinOp::Mul));
    }
    if p == Punct::Slash {
        return Some((L_MUL, BinOp::Div));
    }
    if p == Punct::Percent {
        return Some((L_MUL, BinOp::Mod));
    }
    None
}

impl Parser {
    fn more(&self) -> bool {
        self.pos < self.toks.len()
    }

    fn peek(&self) -> Option<&TokPos> {
        if self.pos < self.toks.len() {
            let t: &TokPos = &self.toks[self.pos];
            return Some(t);
        }
        None
    }

    fn tok_at(&self, i: usize) -> Option<Tok> {
        if i < self.toks.len() {
            let t: TokPos = self.toks[i].clone();
            return Some(t.tok);
        }
        None
    }

    fn err_here(&self, msg: &str) -> ParseError {
        let mut line: usize = 1;
        let mut col: usize = 1;
        if let Some(t) = self.peek() {
            line = t.line;
            col = t.col;
        } else {
            let n = self.toks.len();
            if n > 0 {
                let t2: TokPos = self.toks[n - 1].clone();
                line = t2.line;
                col = t2.col;
            }
        }
        ParseError {
            msg: format!("{}", msg),
            line,
            col,
        }
    }

    fn err_at(&self, i: usize, msg: &str) -> ParseError {
        if i < self.toks.len() {
            let t: TokPos = self.toks[i].clone();
            return ParseError {
                msg: format!("{}", msg),
                line: t.line,
                col: t.col,
            };
        }
        self.err_here(msg)
    }

    fn bump(&mut self) -> TokPos {
        if self.pos < self.toks.len() {
            let t = self.toks[self.pos].clone();
            self.pos += 1;
            return t;
        }
        let mut line: usize = 1;
        let mut col: usize = 1;
        if !self.toks.is_empty() {
            let last: TokPos = self.toks[self.toks.len() - 1].clone();
            line = last.line;
            col = last.col;
        }
        TokPos {
            tok: Tok::Punct(Punct::Semicolon),
            line,
            col,
        }
    }

    fn is_kw(&self, kw: Kw) -> bool {
        if let Some(t) = self.peek() {
            if let Tok::Kw(k) = t.tok {
                return k == kw;
            }
        }
        false
    }

    fn is_punct(&self, p: Punct) -> bool {
        if let Some(t) = self.peek() {
            if let Tok::Punct(q) = t.tok {
                return q == p;
            }
        }
        false
    }

    fn eat_kw(&mut self, kw: Kw) -> bool {
        if self.is_kw(kw) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn eat_punct(&mut self, p: Punct) -> bool {
        if self.is_punct(p) {
            self.bump();
            true
        } else {
            false
        }
    }

    fn expect_kw(&mut self, kw: Kw, what: &str) -> Result<(), ParseError> {
        if !self.eat_kw(kw) {
            return Err(self.err_here(&format!("erwartet {what}")));
        }
        Ok(())
    }

    fn expect_punct(&mut self, p: Punct, what: &str) -> Result<(), ParseError> {
        if self.eat_punct(p) {
            return Ok(());
        }
        Err(self.err_here(&format!("erwartet {what}")))
    }

    fn ident(&mut self) -> Result<String, ParseError> {
        let t: TokPos = self.bump();
        if let Tok::Ident(name) = &t.tok {
            return Ok(name.clone());
        }
        Err(ParseError {
            msg: "erwartet bezeichner".to_string(),
            line: t.line,
            col: t.col,
        })
    }

    fn skip_item(&mut self) -> Result<(), ParseError> {
        let mut depth: i32 = 0;
        let mut seen: bool = false;
        loop {
            if !self.more() {
                return Err(self.err_here("item nach '#[cfg]' erwartet"));
            }
            if self.is_punct(Punct::LBrace) {
                depth += 1;
                seen = true;
                self.bump();
                continue;
            }
            if self.is_punct(Punct::RBrace) {
                depth -= 1;
                self.bump();
                if seen && depth == 0 {
                    return Ok(());
                }
                continue;
            }
            if self.is_punct(Punct::Semicolon) && depth == 0 && !seen {
                self.bump();
                return Ok(());
            }
            self.bump();
        }
    }

    fn use_register(&mut self, segs: &Vec<String>, alias: &String) {
        if segs.len() > 0
            && (segs[0] == "std" || segs[0] == "core" || segs[0] == "alloc")
        {
            return;
        }
        let mut s0: usize = 0;
        if segs.len() > 0 && (segs[0] == "crate" || segs[0] == "self") {
            s0 = 1;
        }
        let mut full: String = String::new();
        let mut i: usize = s0;
        while i < segs.len() {
            if full.len() > 0 {
                full.push_str("::");
            }
            full.push_str(&segs[i]);
            i += 1;
        }
        if full.is_empty() {
            return;
        }
        let mut al: String = alias.clone();
        if al.is_empty() {
            al = segs[segs.len() - 1].clone();
        }
        let key: String = format!("{}\u{1}{}", self.cur_module, al);
        self.use_alias.push(key);
        self.use_path.push(full);
    }

    fn skip_use(&mut self) -> Result<(), ParseError> {
        self.eat_kw(Kw::Pub);
        if self.is_punct(Punct::LParen) {
            self.skip_balanced_parens()?;
        }
        self.eat_kw(Kw::Use);
        if let Some(tp0) = self.tok_at(self.pos) {
            if let Tok::Str(md) = tp0 {
                let mname: String = md.clone();
                self.marker_mode = true;
                self.cur_module = mname;
                self.bump();
                self.expect_punct(Punct::Semicolon, "';' nach modul-marker")?;
                return Ok(());
            }
        }
        if !self.marker_mode {
            while self.more() {
                if self.eat_punct(Punct::Semicolon) {
                    return Ok(());
                }
                self.bump();
            }
            return Err(self.err_here("';' fehlt nach use"));
        }
        let mut segs: Vec<String> = Vec::new();
        loop {
            if !self.more() {
                return Err(self.err_here("';' fehlt nach use"));
            }
            if self.eat_punct(Punct::Semicolon) {
                if segs.len() > 0 {
                    let noal: String = String::new();
                    self.use_register(&segs, &noal);
                }
                return Ok(());
            }
            if self.eat_punct(Punct::PathSep) {
                continue;
            }
            if self.is_punct(Punct::Star) {
                self.bump();
                let mut pre: Vec<String> = Vec::new();
                let mut si: usize = 0;
                while si < segs.len() {
                    pre.push(segs[si].clone());
                    si += 1;
                }
                let mut s0: usize = 0;
                if pre.len() > 0 && (pre[0] == "crate" || pre[0] == "self") {
                    s0 = 1;
                }
                let mut full: String = String::new();
                let mut pi: usize = s0;
                while pi < pre.len() {
                    if full.len() > 0 {
                        full.push_str("::");
                    }
                    full.push_str(&pre[pi]);
                    pi += 1;
                }
                if !full.is_empty() {
                    self.use_globs.push(full);
                    self.use_glob_mods.push(self.cur_module.clone());
                }
                self.expect_punct(Punct::Semicolon, "';' nach use-glob")?;
                return Ok(());
            }
            if self.is_kw(Kw::As) {
                self.bump();
                let al: String = self.ident()?;
                self.use_register(&segs, &al);
                self.expect_punct(Punct::Semicolon, "';' nach use-alias")?;
                return Ok(());
            }
            if self.is_punct(Punct::LBrace) {
                self.bump();
                loop {
                    if !self.more() {
                        return Err(self.err_here("'}' fehlt in use-gruppe"));
                    }
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    if self.is_punct(Punct::RBrace) {
                        self.bump();
                        self.eat_punct(Punct::Semicolon);
                        return Ok(());
                    }
                    if self.is_punct(Punct::LBrace) || self.is_punct(Punct::Star) {
                        while self.more() {
                            if self.eat_punct(Punct::Semicolon) {
                                return Ok(());
                            }
                            self.bump();
                        }
                        return Ok(());
                    }
                    let mut esegs: Vec<String> = Vec::new();
                    let mut eal: String = String::new();
                    loop {
                        if !self.more() {
                            return Err(self.err_here("'}' fehlt in use-gruppe"));
                        }
                        if self.eat_punct(Punct::Comma) {
                            break;
                        }
                        if self.is_punct(Punct::RBrace) {
                            break;
                        }
                        if self.is_kw(Kw::As) {
                            self.bump();
                            eal = self.ident()?;
                            continue;
                        }
                        if self.eat_punct(Punct::PathSep) {
                            continue;
                        }
                        if let Some(tp) = self.tok_at(self.pos) {
                            if let Tok::Ident(n) = tp {
                                esegs.push(n.clone());
                                self.bump();
                                continue;
                            }
                        }
                        self.bump();
                    }
                    if esegs.len() > 0 {
                        let mut full: Vec<String> = Vec::new();
                        let mut sf: usize = 0;
                        while sf < segs.len() {
                            full.push(segs[sf].clone());
                            sf += 1;
                        }
                        let mut ef: usize = 0;
                        while ef < esegs.len() {
                            full.push(esegs[ef].clone());
                            ef += 1;
                        }
                        self.use_register(&full, &eal);
                    }
                }
            }
            if let Some(tp) = self.tok_at(self.pos) {
                if let Tok::Ident(n) = tp {
                    segs.push(n.clone());
                    self.bump();
                    continue;
                }
            }
            self.bump();
        }
    }

    fn use_lookup(&self, alias: &str) -> Option<String> {
        let key: String = format!("{}\u{1}{}", self.cur_module, alias);
        let mut i: usize = 0;
        while i < self.use_alias.len() {
            if self.use_alias[i] == key {
                return Some(self.use_path[i].clone());
            }
            i += 1;
        }
        None
    }

    fn kw_after_pub_scope(&self) -> Option<Kw> {
        let mut off: usize = 1;
        if self.peek_punct(off) == Some(Punct::LParen) {
            let mut depth: i32 = 0;
            loop {
                let pk: Option<Punct> = self.peek_punct(off);
                if pk == Some(Punct::LParen) {
                    depth += 1;
                    off += 1;
                    continue;
                }
                if pk == Some(Punct::RParen) {
                    depth -= 1;
                    if depth == 0 {
                        off += 1;
                        break;
                    }
                    off += 1;
                    continue;
                }
                if self.pos + off >= self.toks.len() {
                    return None;
                }
                off += 1;
            }
        }
        self.peek_kw(off)
    }

    fn pub_scope_text(&self) -> String {
        let mut off: usize = 1;
        if self.peek_punct(off) != Some(Punct::LParen) {
            return String::from("pub");
        }
        off += 1;
        let mut inside: String = String::new();
        loop {
            if self.pos + off >= self.toks.len() {
                return String::from("pub");
            }
            let tp: TokPos = self.toks[self.pos + off].clone();
            let t: Tok = tp.tok;
            let mut done: bool = false;
            match t {
                Tok::Punct(q) => {
                    if q == Punct::RParen {
                        done = true;
                    }
                    if q == Punct::PathSep {
                        inside.push_str("::");
                    }
                }
                Tok::Ident(s) => {
                    inside.push_str(&s);
                }
                Tok::Kw(k) => {
                    if k == Kw::In {
                        if !inside.is_empty() {
                            inside.push(' ');
                        }
                        inside.push_str("in ");
                    }
                }
                _ => {}
            }
            if done {
                break;
            }
            off += 1;
        }
        if inside.starts_with("in ") {
            return format!("in:{}", &inside[3..inside.len()]);
        }
        if inside.is_empty() {
            return String::from("pub");
        }
        inside
    }

    fn peek_punct(&self, off: usize) -> Option<Punct> {
        if let Some(t) = self.tok_at(self.pos + off) {
            if let Tok::Punct(q) = t {
                return Some(q);
            }
        }
        None
    }

    fn peek_kw(&self, off: usize) -> Option<Kw> {
        if let Some(t) = self.tok_at(self.pos + off) {
            if let Tok::Kw(k) = t {
                return Some(k);
            }
        }
        None
    }

    fn skip_mod(&mut self) -> Result<(), ParseError> {
        self.eat_kw(Kw::Pub);
        self.eat_kw(Kw::Mod);
        while self.more() {
            if self.eat_punct(Punct::Semicolon) {
                return Ok(());
            }
            self.bump();
        }
        Err(self.err_here("';' fehlt nach mod"))
    }

    fn skip_arm_if_cfg(&mut self) -> Result<bool, ParseError> {
        let mut keep: bool = true;
        while matches!(self.tok_at(self.pos), Some(Tok::Attr(_))) {
            let tpos0: TokPos = self.toks[self.pos].clone();
            if let Tok::Attr(at0) = tpos0.tok {
                if at0.starts_with("cfg(") && !cfg_item_keep_f(at0.clone(), &self.features) {
                    keep = false;
                }
                if at0.starts_with("cfg_attr(") {
                    let mut cattr: String = String::new();
                    let ck: bool = cfg_attr_keep(&at0, &self.features, &mut cattr);
                    if ck
                        && cattr.starts_with("cfg(")
                        && !cfg_item_keep_f(cattr.clone(), &self.features)
                    {
                        keep = false;
                    }
                }
            }
            self.bump();
        }
        if keep {
            return Ok(false);
        }
        self.skip_item_tokens("match-arm nach #[cfg] erwartet")?;
        self.eat_punct(Punct::Comma);
        Ok(true)
    }

    fn skip_method_tokens(&mut self) -> Result<(), ParseError> {
        let mut par: i32 = 0;
        let mut br: i32 = 0;
        loop {
            if !self.more() {
                return Err(self.err_here("methode nach #[cfg] erwartet"));
            }
            let t: TokPos = self.toks[self.pos].clone();
            match t.tok {
                Tok::Punct(Punct::Semicolon) => {
                    if par <= 0 && br <= 0 {
                        self.bump();
                        return Ok(());
                    }
                }
                Tok::Punct(Punct::LBrace) => {
                    br += 1;
                }
                Tok::Punct(Punct::RBrace) => {
                    if par <= 0 && br <= 0 {
                        return Ok(());
                    }
                    br -= 1;
                    if br == 0 && par == 0 {
                        self.bump();
                        return Ok(());
                    }
                }
                Tok::Punct(Punct::LParen) | Tok::Punct(Punct::LBracket) => {
                    par += 1;
                }
                Tok::Punct(Punct::RParen) | Tok::Punct(Punct::RBracket) => {
                    par -= 1;
                }
                _ => {}
            }
            self.bump();
        }
    }

    fn skip_item_tokens(&mut self, ctx: &str) -> Result<(), ParseError> {
        let mut angle: i32 = 0;
        let mut par: i32 = 0;
        let mut br: i32 = 0;
        loop {
            if !self.more() {
                return Err(self.err_here(ctx));
            }
            let t: TokPos = self.toks[self.pos].clone();
            match t.tok {
                Tok::Punct(Punct::Comma) => {
                    if angle <= 0 && par <= 0 && br <= 0 {
                        return Ok(());
                    }
                }
                Tok::Punct(Punct::RBrace) => {
                    if angle <= 0 && par <= 0 && br <= 0 {
                        return Ok(());
                    }
                    br -= 1;
                    self.bump();
                    if br <= 0 && angle <= 0 && par <= 0 {
                        return Ok(());
                    }
                    continue;
                }
                Tok::Punct(Punct::Lt) => {
                    angle += 1;
                }
                Tok::Punct(Punct::Gt) => {
                    if angle > 0 {
                        angle -= 1;
                    }
                }
                Tok::Punct(Punct::Shr) => {
                    angle -= 2;
                }
                Tok::Punct(Punct::LParen) | Tok::Punct(Punct::LBracket) => {
                    par += 1;
                }
                Tok::Punct(Punct::RParen) | Tok::Punct(Punct::RBracket) => {
                    par -= 1;
                }
                Tok::Punct(Punct::LBrace) => {
                    br += 1;
                }
                _ => {}
            }
            self.bump();
        }
    }

    fn parse_struct(
        &mut self,
        out: &mut Vec<StructDecl>,
        dbg: bool,
        vis: String,
        repr_c: bool,
        is_union: bool,
    ) -> Result<(), ParseError> {
        self.bump();
        let mut csz: Vec<u8> = Vec::new();
        let mut cal: Vec<u8> = Vec::new();
        let name = self.ident()?;
        if dbg {
            self.debug_names.push(name.clone());
        }
        let mut stparams: Vec<String> = Vec::new();
        let mut const_names: Vec<String> = Vec::new();
        if self.is_punct(Punct::Lt) {
            self.bump();
            let mut depth: usize = 0;
            let mut want_name: bool = true;
            let mut want_const: bool = false;
            loop {
                if !self.more() {
                    return Err(self.err_here("'>' nach typparametern fehlt"));
                }
                if self.is_punct(Punct::Gt) {
                    self.bump();
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                    continue;
                }
                if self.is_punct(Punct::Lt) {
                    depth += 1;
                    self.bump();
                    continue;
                }
                if depth == 0 && self.is_punct(Punct::Comma) {
                    want_name = true;
                    self.bump();
                    continue;
                }
                if matches!(self.tok_at(self.pos), Some(Tok::Kw(Kw::Const))) {
                    want_const = true;
                    self.bump();
                    continue;
                }
                if let Some(Tok::Ident(tn)) = self.tok_at(self.pos) {
                    let plain: bool = !tn.starts_with("'");
                    if depth == 0 && want_name && plain {
                        if want_const {
                            const_names.push(tn.clone());
                            want_const = false;
                        }
                        stparams.push(tn);
                        want_name = false;
                    }
                    self.bump();
                    continue;
                }
                self.bump();
            }
        }
        self.cur_tparams = stparams.clone();
        self.expect_punct(Punct::LBrace, "'{' nach struct-name")?;
        let mut fields: Vec<(String, Ty)> = Vec::new();
        let mut field_custom: Vec<Option<String>> = Vec::new();
        let mut field_vec: Vec<Ty> = Vec::new();
        let mut field_vec_name: Vec<String> = Vec::new();
        let mut field_arr: Vec<String> = Vec::new();
        let mut field_opt_elem: Vec<Ty> = Vec::new();
        let mut field_opt_name: Vec<String> = Vec::new();
        let mut field_vis: Vec<String> = Vec::new();
        loop {
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            if !self.more() {
                return Err(self.err_here("erwartet '}'"));
            }
            let mut keep_field: bool = true;
            while matches!(self.tok_at(self.pos), Some(Tok::Attr(_))) {
                let tpos0: TokPos = self.toks[self.pos].clone();
                let mut f_ok: bool = true;
                if let Tok::Attr(at0) = tpos0.tok {
                    if at0.starts_with("cfg(") {
                        f_ok = cfg_item_keep_f(at0.clone(), &self.features);
                    } else if at0.starts_with("cfg_attr(") {
                        let mut cattr: String = String::new();
                        let ck: bool = cfg_attr_keep(&at0, &self.features, &mut cattr);
                        if ck && cattr.starts_with("cfg(") {
                            f_ok = cfg_item_keep_f(cattr.clone(), &self.features);
                        }
                    }
                }
                if !f_ok {
                    keep_field = false;
                }
                self.bump();
            }
            if !keep_field {
                self.skip_item_tokens("feld nach #[cfg] erwartet")?;
                self.eat_punct(Punct::Comma);
                continue;
            }
            let mut fvis: String = String::new();
            if self.is_kw(Kw::Pub) {
                fvis = self.pub_scope_text();
                self.bump();
                if self.is_punct(Punct::LParen) {
                    self.skip_balanced_parens()?;
                }
            }
            field_vis.push(fvis);
            let fname = self.ident()?;
            self.expect_punct(Punct::Colon, "':' hinter feldname")?;
            if self.is_punct(Punct::Amp) {
                self.bump();
                let mut is_mutref: bool = false;
                if self.eat_kw(Kw::Mut) {
                    is_mutref = true;
                }
                let mut lt_skip: bool = false;
                if let Some(Tok::Ident(lt0)) = self.tok_at(self.pos) {
                    if lt0.starts_with("'") {
                        lt_skip = true;
                    }
                }
                if lt_skip {
                    self.bump();
                }
                if is_mutref {
                    if !matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "dyn") {
                        return Err(self.err_here("&mut feld nur für dyn unterstützt"));
                    }
                }
            }
            if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "dyn") {
                self.bump();
                let mut trn0: String = self.ident()?;
                while self.is_punct(Punct::PathSep) {
                    self.bump();
                    trn0 = self.ident()?;
                }
                self.parse_dyn_bindings(&trn0)?;
                if fields.iter().any(|(n, _)| *n == fname) {
                    return Err(self.err_here(&format!("feld '{fname}' doppelt")));
                }
                fields.push((fname, Ty::I32));
                field_custom.push(Some(format!("\u{1}dyn {}", trn0)));
                field_vec.push(Ty::Unit);
                field_vec_name.push(String::new());
                field_arr.push(String::new());
                field_opt_elem.push(Ty::Unit);
                field_opt_name.push(String::new());
                if self.eat_punct(Punct::Comma) {
                    continue;
                }
                if self.is_punct(Punct::RBrace) {
                    self.bump();
                    break;
                }
                return Err(self.err_here("',' oder '}' nach feld"));
            }
            if self.peek_is_hm_start() {
                let mut hn = self.try_parse_hm()?;
                if hn.is_empty() {
                    hn = self.try_parse_hs()?;
                }
                if !hn.is_empty() {
                    self.push_hm_entry(hn.clone());
                    if fields.iter().any(|(n, _)| *n == fname) {
                        return Err(self.err_here(&format!("feld '{fname}' doppelt")));
                    }
                    fields.push((fname, Ty::I32));
                    field_custom.push(None);
                    field_vec.push(Ty::I32);
                    field_vec_name.push(hn);
                    field_arr.push(String::new());
                    field_opt_elem.push(Ty::Unit);
                    field_opt_name.push(String::new());
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    if self.is_punct(Punct::RBrace) {
                        self.bump();
                        break;
                    }
                    return Err(self.err_here("',' oder '}' nach feld"));
                }
            }
            if self.is_punct(Punct::LBracket) {
                self.bump();
                let etn: String = self.ident()?;
                let mut elem_ty: Ty = Ty::Unit;
                let mut elem_ok: bool = false;
                if let Some(et) = parse_type_name(&etn) {
                    elem_ty = et;
                    elem_ok = true;
                }
                if !elem_ok || !Ty::is_num(elem_ty) && elem_ty != Ty::Bool {
                    return Err(self.err_here(
                        "array-element-typ nicht unterstützt (nur skalar)",
                    ));
                }
                self.expect_punct(Punct::Semicolon, "';' im array-typ")?;
                let mut len_spec: String = String::new();
                if let Some(Tok::Ident(ln)) = self.tok_at(self.pos) {
                    let mut is_cp: bool = false;
                    let mut ci: usize = 0;
                    while ci < stparams.len() {
                        if stparams[ci] == ln {
                            is_cp = true;
                        }
                        ci += 1;
                    }
                    if !is_cp {
                        return Err(self.err_here(&format!(
                            "array-länge '{ln}': const-parameter oder literales maß nötig"
                        )));
                    }
                    len_spec.push_str(&ln);
                    self.bump();
                } else if let Some(Tok::Int(lv, _)) = self.tok_at(self.pos) {
                    let lvs: String = format!("{lv}");
                    len_spec.push_str(&lvs);
                    self.bump();
                } else {
                    return Err(self.err_here("array-länge erwartet"));
                }
                self.expect_punct(Punct::RBracket, "']' im array-typ")?;
                if fields.iter().any(|(n, _)| *n == fname) {
                    return Err(self.err_here(&format!("feld '{fname}' doppelt")));
                }
                fields.push((fname, Ty::I32));
                field_custom.push(None);
                field_vec.push(elem_ty);
                field_vec_name.push(String::new());
                field_arr.push(len_spec.clone());
                field_opt_elem.push(Ty::Unit);
                field_opt_name.push(String::new());
                let (se, sa) = c_size_align_name(&etn);
                let mut lnum: i64 = -1;
                let lb = len_spec.as_bytes();
                let mut li: usize = 0;
                let mut lok: bool = lb.len() > 0;
                while li < lb.len() {
                    if lb[li] < 48 || lb[li] > 57 { lok = false; }
                    li += 1;
                }
                if lok {
                    let mut lv: i64 = 0;
                    let mut lj: usize = 0;
                    while lj < lb.len() {
                        let b0: i32 = lb[lj] as i32;
                        let d0: i32 = b0 - 48;
                        lv = lv * 10 + d0 as i64;
                        lj += 1;
                    }
                    lnum = lv;
                }
                if se > 0 && lnum > 0 {
                    let mut tot: i64 = se as i64 * lnum;
                    if tot > 255 { tot = 0; }
                    csz.push(tot as u8);
                    cal.push(sa);
                } else {
                    csz.push(0);
                    cal.push(0);
                }
                if self.eat_punct(Punct::Comma) {
                    continue;
                }
                if self.is_punct(Punct::RBrace) {
                    self.bump();
                    break;
                }
                return Err(self.err_here("',' oder '}' nach feld"));
            }
            let is_vec = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if vec_like_name(&n))
                && self.peek_punct(1) == Some(Punct::Lt);
            if is_vec {
                self.bump();
                self.expect_punct(Punct::Lt, "'<'")?;
                let (elem, vname) = self.parse_vec_elem2()?;
                self.expect_punct(Punct::Gt, "'>'")?;
                if fields.iter().any(|(n, _)| *n == fname) {
                    return Err(self.err_here(&format!("feld '{fname}' doppelt")));
                }
                fields.push((fname, Ty::I32));
                field_custom.push(None);
                field_vec.push(elem);
                field_vec_name.push(vname);
                field_arr.push(String::new());
                field_opt_elem.push(Ty::Unit);
                field_opt_name.push(String::new());
                csz.push(12);
                cal.push(4);
                if self.eat_punct(Punct::Comma) {
                    continue;
                }
                if self.is_punct(Punct::RBrace) {
                    self.bump();
                    break;
                }
                return Err(self.err_here("',' oder '}' nach feld"));
            }
            let is_opt = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Option")
                && self.peek_punct(1) == Some(Punct::Lt);
            if is_opt {
                self.bump();
                self.expect_punct(Punct::Lt, "'<'")?;
                let (oelem, oname) = self.parse_opt_payload()?;
                self.expect_punct(Punct::Gt, "'>'")?;
                if oname.is_empty()
                    && !Ty::is_num(oelem)
                    && oelem != Ty::Bool
                    && oelem != Ty::Str
                {
                    return Err(self.err_here(
                        "option-feld-typ nicht unterstützt (nur skalar/String/enum)",
                    ));
                }
                if fields.iter().any(|(n, _)| *n == fname) {
                    return Err(self.err_here(&format!("feld '{fname}' doppelt")));
                }
                fields.push((fname, Ty::I32));
                field_custom.push(None);
                field_vec.push(Ty::Unit);
                field_vec_name.push(String::new());
                field_arr.push(String::new());
                field_opt_elem.push(oelem);
                field_opt_name.push(oname);
                csz.push(0);
                cal.push(0);
                if self.eat_punct(Punct::Comma) {
                    continue;
                }
                if self.is_punct(Punct::RBrace) {
                    self.bump();
                    break;
                }
                return Err(self.err_here("',' oder '}' nach feld"));
            }
            let is_box = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Box")
                && self.peek_punct(1) == Some(Punct::Lt);
            if is_box {
                self.bump();
                self.bump();
                let mut binner: String = String::new();
                if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
                    binner = n.clone();
                    self.bump();
                }
                if binner.is_empty() {
                    return Err(self.err_here("Box-feld: innerer typ erwartet"));
                }
                if binner == "str" {
                    binner = String::from("String");
                }
                let bmarker: String = if binner == "dyn" {
                    let mut trn0: String = self.ident()?;
                    while self.is_punct(Punct::PathSep) {
                        self.bump();
                        trn0 = self.ident()?;
                    }
                    self.parse_dyn_bindings(&trn0)?;
                    self.expect_punct(Punct::Gt, "'>' nach Box<dyn ...>")?;
                    format!("\u{1}dyn {}", trn0)
                } else {
                    let is_vb: bool =
                        vec_like_name(&binner) && self.peek_punct(0) == Some(Punct::Lt);
                    let mut vb_enc: String = String::new();
                    if is_vb {
                        self.bump();
                        let (ielem, ivname) = self.parse_vec_elem2()?;
                        if ivname.starts_with('@') {
                            return Err(self.err_here(
                                "Box<Vec<...>>: verschachtelte vec-elemente nicht unterstützt",
                            ));
                        }
                        self.close_generic()?;
                        self.close_generic()?;
                        vb_enc = if !ivname.is_empty() {
                            ivname
                        } else if ielem == Ty::Str {
                            String::from("String")
                        } else {
                            Ty::name(ielem).to_string()
                        };
                    } else {
                        self.skip_generic_args()?;
                    }
                    if is_vb {
                        format!("Box:@vbox({})", vb_enc)
                    } else {
                        format!("Box:{}", binner)
                    }
                };
                if fields.iter().any(|(n, _)| *n == fname) {
                    return Err(self.err_here(&format!("feld '{fname}' doppelt")));
                }
                fields.push((fname, Ty::I32));
                field_custom.push(Some(bmarker));
                field_vec.push(Ty::Unit);
                field_vec_name.push(String::new());
                field_arr.push(String::new());
                field_opt_elem.push(Ty::Unit);
                field_opt_name.push(String::new());
                csz.push(4);
                cal.push(4);
                if self.eat_punct(Punct::Comma) {
                    continue;
                }
                if self.is_punct(Punct::RBrace) {
                    self.bump();
                    break;
                }
                return Err(self.err_here("',' oder '}' nach feld"));
            }
            let mut custom: Option<String> = None;
            if let Some(t) = self.peek() {
                if let Tok::Ident(tn) = &t.tok {
                    if tn == "String" || tn == "str" {
                        custom = Some("String".to_string());
                    } else if self.struct_names.contains(tn)
                        || self.enum_names.contains(tn)
                    {
                        custom = Some(tn.clone());
                    } else if parse_type_name(tn).is_none() {
                        custom = Some(tn.clone());
                    }
                }
            }
            let mut ty: Ty = Ty::I32;
            let mut cust: Option<String> = None;
            let mut ty_text: String = String::new();
            if let Some(cn) = custom {
                self.bump();
                cust = Some(cn);
            } else {
                if let Some(Tok::Ident(tn)) = self.tok_at(self.pos) {
                    ty_text = tn.clone();
                }
                ty = self.parse_ty()?;
            }
            if fields.iter().any(|(n, _)| *n == fname) {
                return Err(self.err_here(&format!("feld '{fname}' doppelt")));
            }
            fields.push((fname, ty));
            field_custom.push(cust.clone());
            field_vec.push(Ty::Unit);
            field_vec_name.push(String::new());
            field_arr.push(String::new());
            field_opt_elem.push(Ty::Unit);
            field_opt_name.push(String::new());
            let mut psz: u8 = 0;
            let mut pal: u8 = 0;
            let mut have_cn: bool = false;
            let mut cn0: String = String::new();
            if let Some(cn) = &cust {
                have_cn = true;
                cn0 = cn.clone();
            }
            if have_cn {
                if cn0 == "String" {
                    psz = 12;
                    pal = 4;
                } else {
                    let mut ri: usize = 0;
                    while ri < self.repr_names.len() {
                        if self.repr_names[ri] == cn0 {
                            let sz0: i64 = self.repr_sizes[ri];
                            let al0: i64 = self.repr_aligns[ri];
                            if sz0 > 0 && sz0 < 256 && al0 > 0 && al0 < 256 {
                                psz = sz0 as u8;
                                pal = al0 as u8;
                            }
                        }
                        ri += 1;
                    }
                }
            } else {
                let (s0, a0) = c_size_align_name(&ty_text);
                psz = s0;
                pal = a0;
            }
            csz.push(psz);
            cal.push(pal);
            if self.eat_punct(Punct::Comma) {
                continue;
            }
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            return Err(self.err_here("',' oder '}' nach feld"));
        }
        if fields.is_empty() {
            return Err(self.err_here("leerer struct nicht unterstützt"));
        }
        let mut sd_names: Vec<String> = Vec::new();
        let mut sd_tys: Vec<Ty> = Vec::new();
        for (n0, t0) in fields.iter() {
            sd_names.push(n0.clone());
            sd_tys.push(*t0);
        }
        if repr_c && csz.len() == fields.len() {
            let mut all_ok: bool = true;
            let mut ci: usize = 0;
            while ci < csz.len() {
                if csz[ci] == 0 || cal[ci] == 0 {
                    all_ok = false;
                }
                ci += 1;
            }
            if all_ok {
                if is_union {
                    let mut al: i64 = 1;
                    let mut mx: i64 = 0;
                    let mut fi: usize = 0;
                    while fi < fields.len() {
                        let a0: i64 = cal[fi] as i64;
                        if a0 > al { al = a0; }
                        let s0: i64 = csz[fi] as i64;
                        if s0 > mx { mx = s0; }
                        fi += 1;
                    }
                    let mut usz: i64 = mx;
                    if usz % al != 0 {
                        usz = (usz / al + 1) * al;
                    }
                    self.repr_names.push(name.clone());
                    self.repr_sizes.push(usz);
                    self.repr_aligns.push(al);
                    let mut fj: usize = 0;
                    while fj < fields.len() {
                        let fnm0: String = fields[fj].0.clone();
                        let fk: String = format!("{}\u{1}{}", name, fnm0);
                        self.repr_fnames.push(fk);
                        self.repr_foffs.push(0);
                        let mut ftyu: String = String::new();
                        if fj < field_custom.len() {
                            let fcu: Option<String> = field_custom[fj].clone();
                            if let Some(cnu) = fcu {
                                ftyu = cnu;
                            }
                        }
                        if ftyu.is_empty() {
                            let fp0 = fields[fj].clone();
                            let ftv: Ty = fp0.1;
                            ftyu = Ty::name(ftv).to_string();
                        }
                        self.repr_fty.push(ftyu);
                        fj += 1;
                    }
                } else {
                let mut off: i64 = 0;
                let mut al: i64 = 1;
                let mut offs: Vec<i64> = Vec::new();
                let mut fi: usize = 0;
                while fi < fields.len() {
                    let a0: i64 = cal[fi] as i64;
                    if a0 > al { al = a0; }
                    let mut r0: i64 = off;
                    if r0 % a0 != 0 {
                        r0 = (r0 / a0 + 1) * a0;
                    }
                    offs.push(r0);
                    off = r0 + csz[fi] as i64;
                    fi += 1;
                }
                if off % al != 0 {
                    off = (off / al + 1) * al;
                }
                self.repr_names.push(name.clone());
                self.repr_sizes.push(off);
                self.repr_aligns.push(al);
                let mut fj: usize = 0;
                while fj < fields.len() {
                    let fnm0: String = fields[fj].0.clone();
                    let fk: String = format!("{}\u{1}{}", name, fnm0);
                    self.repr_fnames.push(fk);
                    self.repr_foffs.push(offs[fj]);
                    let mut ftyn: String = String::new();
                    if fj < field_custom.len() {
                        let fcn: Option<String> = field_custom[fj].clone();
                        if let Some(cnn) = fcn {
                            ftyn = cnn;
                        }
                    }
                    if ftyn.is_empty() {
                        let fp1 = fields[fj].clone();
                        let ftv2: Ty = fp1.1;
                        ftyn = Ty::name(ftv2).to_string();
                    }
                    self.repr_fty.push(ftyn);
                    fj += 1;
                }
                }
            }
        }
        if is_union {
            self.union_names.push(name.clone());
            self.union_field_off
                .push(self.union_field_names_flat.len() as u32);
            let mut ufj: usize = 0;
            while ufj < fields.len() {
                let fnm1: String = fields[ufj].0.clone();
                self.union_field_names_flat.push(fnm1);
                ufj += 1;
            }
        }
        self.cur_tparams = Vec::new();
        let field_custom_flat: Vec<String> = custom_flat(&field_custom);
        let vname: String = name.clone();
        self.type_vis.push(TypeVis {
            name: vname,
            module: self.cur_module.clone(),
            vis,
            field_vis,
        });
        out.push(StructDecl {
            derive_mask: 0,
            name,
            tparams: stparams,
            const_names,
            field_arr,
            field_custom_flat,
            fields,
            field_names: sd_names,
            field_tys: sd_tys,
            field_custom,
            field_vec,
            field_vec_name,
            field_opt_elem,
            field_opt_name,
        });
        Ok(())
    }

    fn is_trait_start(&self) -> bool {
        let mut i: usize = 0;
        loop {
            let is_pre: bool = match self.tok_at(self.pos + i) {
                Some(Tok::Kw(Kw::Pub)) => true,
                Some(Tok::Kw(Kw::Unsafe)) => true,
                _ => false,
            };
            if !is_pre {
                break;
            }
            i += 1;
        }
        if let Some(Tok::Ident(t)) = self.tok_at(self.pos + i) {
            if t == "trait" {
                return true;
            }
        }
        false
    }

    fn skip_balanced_braces(&mut self) -> Result<(), ParseError> {
        let mut depth: i32 = 1;
        loop {
            if !self.more() {
                return Err(self.err_here("erwartet '}'"));
            }
            let bt = self.bump();
            match bt.tok {
                Tok::Punct(Punct::LBrace) => depth += 1,
                Tok::Punct(Punct::RBrace) => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(());
                    }
                }
                _ => {}
            }
        }
    }

    fn parse_trait_item(&mut self) -> Result<(), ParseError> {
        while self.is_kw(Kw::Pub) || self.is_kw(Kw::Unsafe) {
            self.bump();
        }
        self.bump();
        let tr_name = self.ident()?;
        self.trait_def_names.push(tr_name.clone());
        if self.is_punct(Punct::Colon) {
            self.bump();
            loop {
                if !matches!(self.tok_at(self.pos), Some(Tok::Ident(_))) {
                    break;
                }
                let mut b0: String = self.ident()?;
                while self.is_punct(Punct::PathSep) {
                    self.bump();
                    b0 = self.ident()?;
                }
                if self.is_punct(Punct::Lt) {
                    self.skip_generic_args()?;
                }
                self.trait_def_trait.push(tr_name.clone());
                self.trait_def_meth.push(format!("\u{1}super:{}", b0));
                if self.eat_punct(Punct::Plus) {
                    continue;
                }
                break;
            }
        }
        while self.more() {
            if self.is_punct(Punct::LBrace) {
                self.bump();
                break;
            }
            if self.is_punct(Punct::Semicolon) {
                self.bump();
                return Ok(());
            }
            if self.is_punct(Punct::Lt) {
                self.skip_generic_args()?;
                continue;
            }
            self.bump();
        }
        loop {
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            if !self.more() {
                return Err(self.err_here("erwartet '}'"));
            }
            if self.eat_punct(Punct::Semicolon) {
                continue;
            }
            while matches!(self.tok_at(self.pos), Some(Tok::Attr(_))) {
                self.bump();
            }
            if matches!(self.tok_at(self.pos), Some(Tok::Ident(tk_t)) if tk_t == "type") {
                self.bump();
                if let Some(Tok::Ident(tn_t)) = self.tok_at(self.pos) {
                    self.trait_assoc_tr.push(tr_name.clone());
                    self.trait_assoc_name.push(tn_t);
                    self.bump();
                }
                while self.more() && !self.is_punct(Punct::Semicolon) {
                    self.bump();
                }
                self.eat_punct(Punct::Semicolon);
                continue;
            }
            if self.is_kw(Kw::Const) && self.peek_kw(1) != Some(Kw::Fn) {
                self.bump();
                let cname0: String = self.ident()?;
                self.expect_punct(Punct::Colon, "':' hinter const-name")?;
                let cty0: Ty = self.parse_ty()?;
                if self.eat_punct(Punct::Assign) {
                    let cexpr0: Expr = self.parse_const_expr()?;
                    let full0: String = format!("{}::{}", tr_name, cname0);
                    self.impl_consts.push(ConstDecl {
                        name: full0,
                        ty: cty0,
                        expr: cexpr0,
                    });
                    self.trait_const_tr.push(tr_name.clone());
                    self.trait_const_name.push(cname0);
                }
                self.expect_punct(Punct::Semicolon, "';' nach const-wert")?;
                continue;
            }
            if self.is_kw(Kw::Fn) {
                let start: usize = self.pos;
                let mut k: usize = start;
                let ntok: usize = self.toks.len();
                let mut depth: i32 = 0;
                let mut has_body: bool = false;
                let mut done: bool = false;
                while !done && k < ntok {
                    let mut is_lp: bool = false;
                    let mut is_rp: bool = false;
                    let mut is_lb: bool = false;
                    let mut is_semi: bool = false;
                    if let Some(tk0) = self.tok_at(k) {
                        if let Tok::Punct(sp0) = tk0 {
                            if sp0 == Punct::LParen {
                                is_lp = true;
                            }
                            if sp0 == Punct::RParen {
                                is_rp = true;
                            }
                            if sp0 == Punct::LBrace {
                                is_lb = true;
                            }
                            if sp0 == Punct::Semicolon {
                                is_semi = true;
                            }
                        }
                    }
                    if is_lp {
                        depth += 1;
                    }
                    if is_rp {
                        depth -= 1;
                    }
                    if depth == 0 {
                        if is_lb {
                            has_body = true;
                            done = true;
                        }
                        if is_semi {
                            done = true;
                        }
                    }
                    k += 1;
                }
                if start + 1 < ntok {
                    let tpn0: TokPos = self.toks[start + 1].clone();
                    let mut mname0: String = tok_ident(&tpn0.tok);
                    if matches!(self.tok_at(start + 2), Some(Tok::Punct(Punct::Lt))) {
                        mname0 = format!("\u{1}gen:{}", mname0);
                    }
                    if !mname0.is_empty() {
                        self.trait_def_trait.push(tr_name.clone());
                        self.trait_def_meth.push(mname0);
                    }
                }
                if has_body {
                    self.pos = start;
                    let mut f: FuncDecl = self.parse_fn()?;
                    if f.has_self {
                        let self_mut: bool = f.self_mut;
                        let p0: Param = Param {
                            name: "self".to_string(),
                            ty: Ty::I32,
                            vec_elem: Ty::Unit,
                            vec_name: String::new(),
                            ty_name: String::from("%SELF%"),
                            opt_elem: Ty::Unit,
                            opt_name: String::new(),
                            mutable: self_mut,
                            mut_ref: false,
                            by_ref: false,
                        };
                        let mut np: Vec<Param> = Vec::new();
                        np.push(p0);
                        let mut qi: usize = 0;
                        while qi < f.params.len() {
                            let q: Param = f.params[qi].clone();
                            np.push(q);
                            qi += 1;
                        }
                        f.params = np;
                        f.has_self = false;
                    }
                    f.name = format!("{}::{}", tr_name, f.name);
                    self.trait_methods.push(f);
                } else {
                    self.pos = start;
                    while self.more() && !self.is_punct(Punct::Semicolon) {
                        self.bump();
                    }
                    self.eat_punct(Punct::Semicolon);
                }
                continue;
            }
            if self.is_punct(Punct::LBrace) {
                self.bump();
                self.skip_balanced_braces()?;
                continue;
            }
            self.bump();
        }
        Ok(())
    }

    fn parse_tparam_list(
        &mut self,
        out_names: &mut Vec<String>,
        out_bnames: &mut Vec<String>,
        out_btraits: &mut Vec<String>,
        out_consts: &mut Vec<String>,
    ) -> Result<(), ParseError> {
        self.expect_punct(Punct::Lt, "'<' nach typparametern")?;
        let mut depth: usize = 0;
        let mut want_name: bool = true;
        let mut cur: String = String::new();
        loop {
            if !self.more() {
                return Err(self.err_here("'>' nach typparametern fehlt"));
            }
            if self.is_punct(Punct::Shr) {
                if depth >= 2 {
                    self.bump();
                    depth -= 2;
                    continue;
                }
                if depth == 1 {
                    self.bump();
                    break;
                }
                self.toks[self.pos].tok = Tok::Punct(Punct::Gt);
                break;
            }
            if self.is_punct(Punct::Gt) {
                self.bump();
                if depth == 0 {
                    break;
                }
                depth -= 1;
                continue;
            }
            if self.is_punct(Punct::Lt) {
                depth += 1;
                self.bump();
                continue;
            }
            if depth == 0 && self.is_punct(Punct::Comma) {
                want_name = true;
                self.bump();
                continue;
            }
            if matches!(self.tok_at(self.pos), Some(Tok::Kw(Kw::Const))) {
                self.bump();
                if let Some(Tok::Ident(cn0)) = self.tok_at(self.pos) {
                    out_consts.push(cn0);
                    want_name = false;
                    self.bump();
                }
                continue;
            }
            if let Some(Tok::Ident(tn)) = self.tok_at(self.pos) {
                let plain: bool = !tn.starts_with("'");
                if depth == 0 && want_name && plain {
                    out_names.push(tn.clone());
                    cur = tn;
                    want_name = false;
                } else if depth == 0 && !want_name && plain && !cur.is_empty() {
                    let mut last: String = tn;
                    self.bump();
                    while self.is_punct(Punct::PathSep) {
                        self.bump();
                        if let Some(Tok::Ident(t2)) = self.tok_at(self.pos) {
                            last = t2;
                            self.bump();
                        }
                    }
                    out_bnames.push(cur.clone());
                    out_btraits.push(last);
                    continue;
                }
                self.bump();
                continue;
            }
            self.bump();
        }
        Ok(())
    }

    fn capture_where_bounds(
        &mut self,
        out_bnames: &mut Vec<String>,
        out_btraits: &mut Vec<String>,
    ) -> Result<(), ParseError> {
        let mut is_where: bool = false;
        if let Some(Tok::Ident(w0)) = self.tok_at(self.pos) {
            if w0 == "where" {
                is_where = true;
            }
        }
        if !is_where {
            return Ok(());
        }
        self.bump();
        loop {
            if !self.more() || self.is_punct(Punct::LBrace) {
                break;
            }
            if self.is_punct(Punct::Comma) {
                self.bump();
                continue;
            }
            let mut tn: String = String::new();
            let mut have_tn: bool = false;
            if let Some(Tok::Ident(t0)) = self.tok_at(self.pos) {
                tn = t0;
                have_tn = true;
            }
            if have_tn {
                self.bump();
                let mut is_assoc: bool = false;
                while self.is_punct(Punct::PathSep) {
                    is_assoc = true;
                    self.bump();
                    if let Some(Tok::Ident(_)) = self.tok_at(self.pos) {
                        self.bump();
                    }
                }
                if self.is_punct(Punct::Lt) {
                    self.bump();
                    self.skip_generic_args()?;
                }
                if is_assoc {
                    if self.is_punct(Punct::Colon) {
                        self.bump();
                        while self.more()
                            && !self.is_punct(Punct::Comma)
                            && !self.is_punct(Punct::LBrace)
                        {
                            if self.is_punct(Punct::Lt) {
                                self.bump();
                                self.skip_generic_args()?;
                            } else {
                                self.bump();
                            }
                        }
                    }
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    continue;
                }
                if self.is_punct(Punct::Colon) {
                    self.bump();
                    loop {
                        if let Some(Tok::Ident(b0)) = self.tok_at(self.pos) {
                            let mut last: String = b0;
                            self.bump();
                            while self.is_punct(Punct::PathSep) {
                                self.bump();
                                if let Some(Tok::Ident(t2)) = self.tok_at(self.pos) {
                                    last = t2;
                                    self.bump();
                                }
                            }
                            out_bnames.push(tn.clone());
                            out_btraits.push(last);
                            if self.is_punct(Punct::Lt) {
                                self.bump();
                                self.skip_generic_args()?;
                            }
                        }
                        if self.eat_punct(Punct::Plus) {
                            continue;
                        }
                        break;
                    }
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                }
            } else {
                self.bump();
                continue;
            }
        }
        Ok(())
    }

    fn parse_impl(&mut self, out: &mut Vec<FuncDecl>) -> Result<(), ParseError> {
        self.eat_kw(Kw::Impl);
        let mut impl_tparams: Vec<String> = Vec::new();
        let mut impl_bnames: Vec<String> = Vec::new();
        let mut impl_btraits: Vec<String> = Vec::new();
        if self.is_punct(Punct::Lt) {
            let mut impl_consts: Vec<String> = Vec::new();
            self.parse_tparam_list(&mut impl_tparams, &mut impl_bnames, &mut impl_btraits, &mut impl_consts)?;
        }
        let mut tname = self.ident()?;
        while self.is_punct(Punct::PathSep) {
            self.bump();
            tname = self.ident()?;
        }
        let mut tr_name: String = String::new();
        let mut impl_args: Vec<String> = Vec::new();
        if self.is_punct(Punct::Lt) {
            self.bump();
            loop {
                let mut got: bool = false;
                if let Some(Tok::Ident(an)) = self.tok_at(self.pos) {
                    impl_args.push(an);
                    self.bump();
                    got = true;
                }
                if let Some(Tok::Int(v, _)) = self.tok_at(self.pos) {
                    impl_args.push(format!("{v}"));
                    self.bump();
                    got = true;
                }
                if got {
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                }
                break;
            }
            self.expect_punct(Punct::Gt, "'>' nach impl-typargumenten")?;
        }
        if impl_args.len() > 0 {
            let a0: String = impl_args[0].clone();
            let ab = a0.as_bytes();
            let mut all_d: bool = ab.len() > 0;
            let mut ai9: usize = 0;
            while ai9 < ab.len() {
                if ab[ai9] < b'0' || ab[ai9] > b'9' {
                    all_d = false;
                }
                ai9 += 1;
            }
            if all_d {
                tname = format!("{}${}", tname, a0);
            }
        }
        if self.is_kw(Kw::For) {
            tr_name = tname.clone();
            self.bump();
            while self.is_punct(Punct::Amp) || self.is_kw(Kw::Mut) {
                self.bump();
            }
            tname = self.ident()?;
            while self.is_punct(Punct::PathSep) {
                self.bump();
                tname = self.ident()?;
            }
            impl_args = Vec::new();
            if self.is_punct(Punct::Lt) {
                self.bump();
                loop {
                    let mut got2: bool = false;
                    if let Some(Tok::Ident(an)) = self.tok_at(self.pos) {
                        impl_args.push(an);
                        self.bump();
                        got2 = true;
                    }
                    if let Some(Tok::Int(v, _)) = self.tok_at(self.pos) {
                        impl_args.push(format!("{v}"));
                        self.bump();
                        got2 = true;
                    }
                    if got2 {
                        if self.eat_punct(Punct::Comma) {
                            continue;
                        }
                    }
                    break;
                }
                self.expect_punct(Punct::Gt, "'>' nach ziel-typargumenten")?;
            }
        if impl_args.len() > 0 {
            let a0: String = impl_args[0].clone();
            let ab = a0.as_bytes();
            let mut all_d: bool = ab.len() > 0;
            let mut ai9: usize = 0;
            while ai9 < ab.len() {
                if ab[ai9] < b'0' || ab[ai9] > b'9' {
                    all_d = false;
                }
                ai9 += 1;
            }
            if all_d {
                tname = format!("{}${}", tname, a0);
            }
        }
        }
        self.capture_where_bounds(&mut impl_bnames, &mut impl_btraits)?;
        self.expect_punct(Punct::LBrace, "'{' nach impl-name")?;
        let out_start: usize = out.len();
        let mut mnames: Vec<String> = Vec::new();
        loop {
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            if !self.more() {
                return Err(self.err_here("erwartet '}'"));
            }
            if self.eat_punct(Punct::Semicolon) {
                continue;
            }
            if matches!(self.tok_at(self.pos), Some(Tok::Ident(tk0)) if tk0 == "type") {
                while self.more() && !self.is_punct(Punct::Semicolon) {
                    self.bump();
                }
                self.eat_punct(Punct::Semicolon);
                continue;
            }
            let mut is_const_fn: bool = false;
            if self.is_kw(Kw::Const) {
                let mut cofs: usize = 1;
                if self.peek_kw(cofs) == Some(Kw::Unsafe) {
                    cofs += 1;
                }
                if self.peek_kw(cofs) == Some(Kw::Fn) {
                    is_const_fn = true;
                }
            }
            if self.is_kw(Kw::Const) && !is_const_fn {
                self.bump();
                let cname: String = self.ident()?;
                self.expect_punct(Punct::Colon, "':' hinter const-name")?;
                let cty: Ty = self.parse_ty()?;
                self.expect_punct(Punct::Assign, "'=' hinter const-typ")?;
                let cexpr: Expr = self.parse_const_expr()?;
                self.expect_punct(Punct::Semicolon, "';' nach const-wert")?;
                let full: String = format!("{}::{}", tname, cname);
                self.const_names.push(full.clone());
                self.impl_consts.push(ConstDecl {
                    name: full,
                    ty: cty,
                    expr: cexpr,
                });
                continue;
            }
            let mut keep_method: bool = true;
            while matches!(self.tok_at(self.pos), Some(Tok::Attr(_))) {
                let tpos0: TokPos = self.toks[self.pos].clone();
                if let Tok::Attr(at0) = tpos0.tok {
                    if at0.starts_with("cfg(") && !cfg_item_keep_f(at0.clone(), &self.features) {
                        keep_method = false;
                    }
                    if at0.starts_with("cfg_attr(") {
                        let mut cattr: String = String::new();
                        let ck: bool = cfg_attr_keep(&at0, &self.features, &mut cattr);
                        if ck
                            && cattr.starts_with("cfg(")
                            && !cfg_item_keep_f(cattr.clone(), &self.features)
                        {
                            keep_method = false;
                        }
                    }
                }
                self.bump();
            }
            if !keep_method {
                self.skip_method_tokens()?;
                continue;
            }
            let mut f = self.parse_fn()?;
            if !tr_name.is_empty() {
                f.vis_pub = true;
                f.vis_scope = String::from("pub");
            }
            if f.has_self {
                let self_mut = f.self_mut;
                let p0: Param = Param {
                    name: "self".to_string(),
                    ty: Ty::I32,
                    vec_elem: Ty::Unit,
                    vec_name: String::new(),
                    ty_name: tname.clone(),
                    opt_elem: Ty::Unit,
                    opt_name: String::new(),
                    mutable: self_mut,
                    mut_ref: false,
                    by_ref: false,
                };
                let mut np: Vec<Param> = Vec::new();
                np.push(p0);
                for qi in 0..f.params.len() {
                    let q: Param = f.params[qi].clone();
                    np.push(q);
                }
                f.params = np;
                f.has_self = false;
            }
            let mut mname: String = f.name.clone();
            if tr_name == "Debug" && mname == "fmt" {
                mname = String::from("fmt_debug");
            }
            let mangled = format!("{}::{}", tname, mname);
            mnames.push(mname.clone());
            if !self.methods.iter().any(|n| n == &mangled) {
                self.methods.push(mangled.clone());
            }
            f.impl_tparams = impl_tparams.clone();
            f.impl_args = impl_args.clone();
            let mut bni: usize = 0;
            while bni < impl_bnames.len() {
                let bnv: String = impl_bnames[bni].clone();
                f.bound_names.push(bnv);
                bni += 1;
            }
            let mut bti: usize = 0;
            while bti < impl_btraits.len() {
                let btv: String = impl_btraits[bti].clone();
                f.bound_traits.push(btv);
                bti += 1;
            }
            out.push(FuncDecl { name: mangled, ..f });
        }
        if !tr_name.is_empty() {
            let mut pends: PendingTraitImpl = PendingTraitImpl {
                tr_name: tr_name.clone(),
                tname: tname.clone(),
                impl_tparams: impl_tparams.clone(),
                impl_args: impl_args.clone(),
                impl_bnames: Vec::new(),
                impl_btraits: Vec::new(),
                mnames: Vec::new(),
            };
            let mut bi3: usize = 0;
            while bi3 < impl_bnames.len() {
                let bnv3: String = impl_bnames[bi3].clone();
                pends.impl_bnames.push(bnv3);
                bi3 += 1;
            }
            let mut bt3: usize = 0;
            while bt3 < impl_btraits.len() {
                let btv3: String = impl_btraits[bt3].clone();
                pends.impl_btraits.push(btv3);
                bt3 += 1;
            }
            let mut mn3: usize = 0;
            while mn3 < mnames.len() {
                let mnv3: String = mnames[mn3].clone();
                pends.mnames.push(mnv3);
                mn3 += 1;
            }
            self.pending_impls.push(pends);
        }
        let _ = out_start;
        Ok(())
    }

    fn prepare_fs_canonicalize(&mut self, out: &mut Vec<FuncDecl>) {
        if !self.saw_canonicalize && !self.saw_env_var {
            return;
        }
        if !self.saw_canonicalize {
            self.push_env_var_fn(out);
            return;
        }
        let zero: u32 = self.px(Expr::IntLit {
            value: 0,
            suffix: Ty::Unit,
        });
        let p0: Param = Param {
            name: String::from("p"),
            ty: Ty::Str,
            vec_elem: Ty::Unit,
            vec_name: String::new(),
            ty_name: String::new(),
            opt_elem: Ty::Unit,
            opt_name: String::new(),
            mutable: false,
            mut_ref: false,
            by_ref: false,
        };
        let mut ps: Vec<Param> = Vec::new();
        ps.push(p0);
        let body: Vec<Stmt> = vec![Stmt::Return {
            value: Box::new(Expr::ResLit { ok: false, arg: zero }),
            has: true,
        }];
        out.push(FuncDecl {
            name: String::from("fs::canonicalize"),
            module: String::new(),
            vis_pub: false,
            vis_scope: String::new(),
            tparams: Vec::new(),
            bound_names: Vec::new(),
            bound_traits: Vec::new(),
            const_names: Vec::new(),
            const_vals: Vec::new(),
            impl_tparams: Vec::new(),
            impl_args: Vec::new(),
            export: false,
            params: ps,
            ret: Ty::Unit,
            ret_name: String::new(),
            ret_gen: Vec::new(),
            ret_opt: Ty::Unit,
            ret_opt_name: String::new(),
            ret_opt_tuple: Vec::new(),
            ret_vec: Ty::Unit,
            ret_vec_name: String::new(),
            ret_tuple: Vec::new(),
            ret_res: true,
            ret_ok: PayloadTy::Scalar(Ty::I32),
            ret_err: PayloadTy::Scalar(Ty::I32),
            has_self: false,
            self_mut: false,
            is_async: false,
            is_const: false,
            body,
        });
        self.push_env_var_fn(out);
    }

    fn push_env_var_fn(&mut self, out: &mut Vec<FuncDecl>) {

            let p1: Param = Param {
                name: String::from("k"),
                ty: Ty::Str,
                vec_elem: Ty::Unit,
                vec_name: String::new(),
                ty_name: String::new(),
                opt_elem: Ty::Unit,
                opt_name: String::new(),
                mutable: false,
                mut_ref: false,
                by_ref: false,
            };
            let mut ps1: Vec<Param> = Vec::new();
            ps1.push(p1);
            let zero1: u32 = self.px(Expr::IntLit {
                value: 0,
                suffix: Ty::Unit,
            });
            let body1: Vec<Stmt> = vec![Stmt::Return {
                value: Box::new(Expr::ResLit { ok: false, arg: zero1 }),
                has: true,
            }];
            out.push(FuncDecl {
                name: String::from("env::var"),
                module: String::new(),
                vis_pub: false,
                vis_scope: String::new(),
                tparams: Vec::new(),
                bound_names: Vec::new(),
                bound_traits: Vec::new(),
                const_names: Vec::new(),
                const_vals: Vec::new(),
                impl_tparams: Vec::new(),
                impl_args: Vec::new(),
                export: false,
                params: ps1,
                ret: Ty::Unit,
                ret_name: String::new(),
                ret_gen: Vec::new(),
                ret_opt: Ty::Unit,
                ret_opt_name: String::new(),
                ret_opt_tuple: Vec::new(),
                ret_vec: Ty::Unit,
                ret_vec_name: String::new(),
                ret_tuple: Vec::new(),
                ret_res: true,
                ret_ok: PayloadTy::Scalar(Ty::I32),
                ret_err: PayloadTy::Scalar(Ty::I32),
                has_self: false,
                self_mut: false,
                is_async: false,
                is_const: false,
                body: body1,
            });
    }

    fn materialize_trait_defaults(
        &mut self,
        out: &mut Vec<FuncDecl>,
    ) -> Result<(), ParseError> {
        let mut pi: usize = 0;
        while pi < self.pending_impls.len() {
            let pend: PendingTraitImpl = self.pending_impls[pi].clone();
            pi += 1;
            let prefix: String = format!("{}::", pend.tr_name);
            let mut ti: usize = 0;
            while ti < self.trait_methods.len() {
                let tm0: FuncDecl = self.trait_methods[ti].clone();
                ti += 1;
                let tnm: String = tm0.name.clone();
                if !tnm.starts_with(&prefix) {
                    continue;
                }
                let short: String = tnm[prefix.len()..].to_string();
                let mut have: bool = false;
                let mut mi: usize = 0;
                while mi < pend.mnames.len() {
                    let mn: String = pend.mnames[mi].clone();
                    if mn == short {
                        have = true;
                    }
                    mi += 1;
                }
                if have {
                    continue;
                }
                let mut tf: FuncDecl = tm0.clone();
                tf.vis_pub = true;
                tf.vis_scope = String::from("pub");
                tf.name = format!("{}::{}", pend.tname, short.clone());
                let mut np2: Vec<Param> = Vec::new();
                let mut pi2: usize = 0;
                while pi2 < tf.params.len() {
                    let mut pp: Param = tf.params[pi2].clone();
                    if pp.name == "self" {
                        pp.ty_name = pend.tname.clone();
                    }
                    np2.push(pp);
                    pi2 += 1;
                }
                tf.params = np2;
                tf.impl_tparams = pend.impl_tparams.clone();
                tf.impl_args = pend.impl_args.clone();
                let mut bni2: usize = 0;
                while bni2 < pend.impl_bnames.len() {
                    let bnv2: String = pend.impl_bnames[bni2].clone();
                    tf.bound_names.push(bnv2);
                    bni2 += 1;
                }
                let mut bti2: usize = 0;
                while bti2 < pend.impl_btraits.len() {
                    let btv2: String = pend.impl_btraits[bti2].clone();
                    tf.bound_traits.push(btv2);
                    bti2 += 1;
                }
                let mangled2: String = tf.name.clone();
                if !self.methods.iter().any(|n| *n == mangled2) {
                    self.methods.push(mangled2.clone());
                }
                out.push(tf);
            }
        }
        Ok(())
    }

    fn materialize_trait_consts(&mut self) {
        let mut pi: usize = 0;
        while pi < self.pending_impls.len() {
            let pend: PendingTraitImpl = self.pending_impls[pi].clone();
            pi += 1;
            let mut ci: usize = 0;
            while ci < self.trait_const_tr.len() {
                let tr0: String = self.trait_const_tr[ci].clone();
                if tr0 == pend.tr_name {
                    let cname0: String = self.trait_const_name[ci].clone();
                    let impl_name: String = format!("{}::{}", pend.tname, cname0);
                    let mut have: bool = false;
                    let mut ki: usize = 0;
                    while ki < self.const_names.len() {
                        if self.const_names[ki] == impl_name {
                            have = true;
                        }
                        ki += 1;
                    }
                    if !have {
                        let tr_full: String = format!("{}::{}", pend.tr_name, cname0);
                        let mut ci2: usize = 0;
                        while ci2 < self.impl_consts.len() {
                            let cd0: ConstDecl = self.impl_consts[ci2].clone();
                            if cd0.name == tr_full {
                                let mut cd1: ConstDecl = cd0.clone();
                                cd1.name = impl_name.clone();
                                self.impl_consts.push(cd1);
                                self.const_names.push(impl_name.clone());
                            }
                            ci2 += 1;
                        }
                    }
                }
                ci += 1;
            }
        }
    }

    fn parse_enum(
        &mut self,
        out: &mut Vec<EnumDecl>,
        dbg: bool,
        vis: String,
    ) -> Result<(), ParseError> {
        self.eat_kw(Kw::Enum);
        let name = self.ident()?;
        if dbg {
            self.debug_names.push(name.clone());
        }
        if !self.enum_names.iter().any(|n| n == &name) {
            self.enum_names.push(name.clone());
        }
        let mut etparams: Vec<String> = Vec::new();
        let mut econst_names: Vec<String> = Vec::new();
        self.cur_tparams = Vec::new();
        if self.is_punct(Punct::Lt) {
            self.bump();
            let mut depth: usize = 0;
            let mut want_name: bool = true;
            let mut want_const: bool = false;
            loop {
                if !self.more() {
                    return Err(self.err_here("'>' nach enum-typparametern fehlt"));
                }
                if self.is_punct(Punct::Gt) {
                    self.bump();
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                    continue;
                }
                if self.is_punct(Punct::Lt) {
                    depth += 1;
                    self.bump();
                    continue;
                }
                if depth == 0 && self.is_punct(Punct::Comma) {
                    want_name = true;
                    self.bump();
                    continue;
                }
                if matches!(self.tok_at(self.pos), Some(Tok::Kw(Kw::Const))) {
                    want_const = true;
                    self.bump();
                    continue;
                }
                if let Some(Tok::Ident(tn)) = self.tok_at(self.pos) {
                    let plain: bool = !tn.starts_with("'");
                    if depth == 0 && want_name && plain {
                        if want_const {
                            econst_names.push(tn.clone());
                            want_const = false;
                        }
                        etparams.push(tn);
                        want_name = false;
                    }
                    self.bump();
                    continue;
                }
                self.bump();
            }
        }
        self.cur_tparams = etparams.clone();
        self.expect_punct(Punct::LBrace, "'{' nach enum-name")?;
        let mut variants: Vec<(String, Vec<Ty>)> = Vec::new();
        let mut zero_variant: String = String::new();
        let mut zero_ptys: Vec<Ty> = Vec::new();
        let mut variant_custom: Vec<Vec<Option<String>>> = Vec::new();
        let mut variant_custom_flat: Vec<Option<String>> = Vec::new();
        let mut variant_name_flat: Vec<String> = Vec::new();
        let mut variant_ptys_flat: Vec<Ty> = Vec::new();
        let mut variant_ptys_off: Vec<u32> = Vec::new();
        let mut variant_named: Vec<Vec<String>> = Vec::new();
        let mut variant_widths: Vec<Vec<u32>> = Vec::new();
        let mut variant_vec_scalar: Vec<Vec<Ty>> = Vec::new();
        let mut variant_vec_named: Vec<Vec<String>> = Vec::new();
        let mut vw_flat: Vec<u32> = Vec::new();
        let mut vs_flat: Vec<Ty> = Vec::new();
        let mut vn_flat: Vec<String> = Vec::new();
        let mut vnamed_flat: Vec<String> = Vec::new();
        let mut vnamed_off: Vec<u32> = Vec::new();
        let mut vflat_off: Vec<u32> = Vec::new();
        let mut default_variant: u32 = 0x7FFF_FFFF;
        loop {
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            if !self.more() {
                return Err(self.err_here("erwartet '}'"));
            }
            let mut is_default_variant: bool = false;
            let mut keep_variant: bool = true;
            while matches!(self.tok_at(self.pos), Some(Tok::Attr(_))) {
                let tpos0: TokPos = self.toks[self.pos].clone();
                match tpos0.tok {
                    Tok::Attr(atext) => {
                        if atext == "default" {
                            is_default_variant = true;
                        }
                        if atext.starts_with("cfg(")
                            && !cfg_item_keep_f(atext.clone(), &self.features)
                        {
                            keep_variant = false;
                        }
                        if atext.starts_with("cfg_attr(") {
                            let mut cattr: String = String::new();
                            let ck: bool = cfg_attr_keep(&atext, &self.features, &mut cattr);
                            if ck
                                && cattr.starts_with("cfg(")
                                && !cfg_item_keep_f(cattr.clone(), &self.features)
                            {
                                keep_variant = false;
                            }
                        }
                    }
                    _ => {}
                }
                self.bump();
            }
            if !keep_variant {
                self.skip_item_tokens("variante nach #[cfg] erwartet")?;
                if self.eat_punct(Punct::Comma) {
                    continue;
                }
                if self.is_punct(Punct::RBrace) {
                    self.bump();
                    break;
                }
                return Err(self.err_here("',' oder '}' nach variant"));
            }
            let vname = self.ident()?;
            let mut payload: Vec<Ty> = Vec::new();
            let mut pcust: Vec<Option<String>> = Vec::new();
            let mut fw: Vec<u32> = Vec::new();
            let mut fvs: Vec<Ty> = Vec::new();
            let mut fvn: Vec<String> = Vec::new();
            let mut named: Vec<String> = Vec::new();
            if self.eat_punct(Punct::LParen) {
                loop {
                    if self.is_punct(Punct::RParen) {
                        self.bump();
                        break;
                    }
                    let mut keep_field: bool = true;
                    while matches!(self.tok_at(self.pos), Some(Tok::Attr(_))) {
                        let tpos1: TokPos = self.toks[self.pos].clone();
                        match tpos1.tok {
                            Tok::Attr(atext) => {
                                if !attr_effective_keeps(&atext, &self.features) {
                                    keep_field = false;
                                }
                            }
                            _ => {}
                        }
                        self.bump();
                    }
                    let (entries, vesc, venm) = self.parse_variant_field_entries()?;
                    let n_e = entries.len();
                    if keep_field {
                        for (t, c) in entries.into_iter() {
                            payload.push(t);
                            pcust.push(c);
                        }
                        fw.push(n_e as u32);
                        fvs.push(vesc);
                        fvn.push(venm);
                    }
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    self.expect_punct(Punct::RParen, "')'")?;
                    break;
                }
            } else if self.is_punct(Punct::LBrace) {
                self.bump();
                let mut names: Vec<String> = Vec::new();
                loop {
                    if self.is_punct(Punct::RBrace) {
                        self.bump();
                        break;
                    }
                    if !self.more() {
                        return Err(self.err_here("erwartet '}'"));
                    }
                    let mut keep_field_b: bool = true;
                    while matches!(self.tok_at(self.pos), Some(Tok::Attr(_))) {
                        let tpos2: TokPos = self.toks[self.pos].clone();
                        match tpos2.tok {
                            Tok::Attr(atext) => {
                                if !attr_effective_keeps(&atext, &self.features) {
                                    keep_field_b = false;
                                }
                            }
                            _ => {}
                        }
                        self.bump();
                    }
                    let fname = self.ident()?;
                    self.expect_punct(Punct::Colon, "':' hinter feldname")?;
                    let (entries_b, vesc_b, venm_b) = self.parse_variant_field_entries()?;
                    let n_e_b = entries_b.len();
                    if keep_field_b {
                        for (t2, c2) in entries_b.into_iter() {
                            payload.push(t2);
                            pcust.push(c2);
                        }
                        fw.push(n_e_b as u32);
                        fvs.push(vesc_b);
                        fvn.push(venm_b);
                        if names.iter().any(|n| *n == fname) {
                            return Err(self.err_here(&format!("feld '{fname}' doppelt")));
                        }
                        names.push(fname);
                    }
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    if self.is_punct(Punct::RBrace) {
                        self.bump();
                        break;
                    }
                    return Err(self.err_here("',' oder '}' nach feld"));
                }
                named = names;
            }
            if !named.is_empty() {
                let esf_key: String = format!("{}\u{1}{}", name, vname);
                self.esf_keys.push(esf_key);
                let esf_start: u32 = self.esf_fields_flat.len() as u32;
                self.esf_fields_off.push(esf_start);
                let mut esf_i: usize = 0;
                while esf_i < named.len() {
                    let esf_f: String = named[esf_i].clone();
                    self.esf_fields_flat.push(esf_f);
                    esf_i += 1;
                }
            }
            if variants.iter().any(|(n, _)| *n == vname) {
                return Err(self.err_here(&format!("variant '{vname}' doppelt")));
            }
            if is_default_variant {
                default_variant = variants.len() as u32;
            }
            let mut zok: bool = named.is_empty();
            if zok {
                let mut zc: usize = 0;
                while zc < pcust.len() {
                    let c0: Option<String> = pcust[zc].clone();
                    if c0.is_some() {
                        zok = false;
                    }
                    zc += 1;
                }
            }
            if zok {
                let mut zp: usize = 0;
                while zp < payload.len() {
                    let pt0: Ty = payload[zp];
                    let mut tok: bool = pt0 == Ty::Str || pt0 == Ty::Bool || pt0 == Ty::I32;
                    if pt0 == Ty::I64 || pt0 == Ty::F32 || pt0 == Ty::F64 {
                        tok = true;
                    }
                    if !tok {
                        zok = false;
                    }
                    zp += 1;
                }
            }
            if zok && zero_variant.is_empty() {
                zero_variant = vname.clone();
                zero_ptys = payload.clone();
            }
            variant_name_flat.push(vname.clone());
            variant_ptys_off.push(variant_ptys_flat.len() as u32);
            let mut pti: usize = 0;
            while pti < payload.len() {
                let pt: Ty = payload[pti];
                variant_ptys_flat.push(pt);
                pti += 1;
            }
            variants.push((vname, payload));
            for c in pcust.iter() {
                if let Some(sv) = c {
                    variant_custom_flat.push(Some(sv.clone()));
                } else {
                    variant_custom_flat.push(None);
                }
            }
            variant_custom.push(pcust);
            vnamed_off.push(vnamed_flat.len() as u32);
            let mut nmi: usize = 0;
            while nmi < named.len() {
                let nv1: String = named[nmi].clone();
                vnamed_flat.push(nv1);
                nmi += 1;
            }
            variant_named.push(named);
            vflat_off.push(vw_flat.len() as u32);
            let mut fwi: usize = 0;
            while fwi < fw.len() {
                vw_flat.push(fw[fwi]);
                let vv1: Ty = fvs[fwi];
                vs_flat.push(vv1);
                let vn1: String = fvn[fwi].clone();
                vn_flat.push(vn1);
                fwi += 1;
            }
            variant_widths.push(fw);
            variant_vec_scalar.push(fvs);
            variant_vec_named.push(fvn);
            if self.eat_punct(Punct::Comma) {
                continue;
            }
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            return Err(self.err_here("',' oder '}' nach variant"));
        }
        if variants.is_empty() {
            return Err(self.err_here("leere enum nicht unterstützt"));
        }
        vflat_off.push(vw_flat.len() as u32);
        variant_ptys_off.push(variant_ptys_flat.len() as u32);
        vnamed_off.push(vnamed_flat.len() as u32);
        let vname: String = name.clone();
        self.type_vis.push(TypeVis {
            name: vname,
            module: self.cur_module.clone(),
            vis,
            field_vis: Vec::new(),
        });
        out.push(EnumDecl {
            derive_mask: 0,
            name,
            tparams: etparams,
            const_names: econst_names,
            default_variant,
            variants,
            zero_variant,
            zero_ptys,
            variant_name_flat,
            variant_ptys_flat,
            variant_ptys_off,
            variant_custom,
            variant_custom_flat,
            variant_named,
            variant_widths,
            variant_vec_scalar,
            variant_vec_named,
            variant_widths_flat: vw_flat,
            variant_vec_scalar_flat: vs_flat,
            variant_vec_named_flat: vn_flat,
            variant_named_flat: vnamed_flat,
            variant_named_off: vnamed_off,
            variant_flat_off: vflat_off,
        });
        self.cur_tparams = Vec::new();
        Ok(())
    }

    fn parse_result_payload(&mut self) -> Result<PayloadTy, ParseError> {
        let e = self.parse_payload_element()?;
        if e.oe != Ty::Unit || !e.on.is_empty() {
            return Err(self.err_here("Option als Result-payload nicht unterstützt"));
        }
        Ok(payload_ty_of(e))
    }

    fn parse_tuple_let_ann(&mut self) -> Result<String, ParseError> {
        let mut ty_ann: String = String::new();
        if self.eat_punct(Punct::Colon) {
            if self.is_punct(Punct::LParen) {
                ty_ann = self.parse_tuple_type_struct()?;
            } else {
                return Err(self.err_here(
                    "tuple-muster-annotation braucht tuple-typ '(T1, T2)'",
                ));
            }
        }
        Ok(ty_ann)
    }

    fn parse_tuple_type_struct(&mut self) -> Result<String, ParseError> {
        self.expect_punct(Punct::LParen, "'(' im tuple-typ")?;
        if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "dyn") {
            let d0: TokPos = self.toks[self.pos].clone();
            if matches!(self.tok_at(self.pos + 2), Some(Tok::Punct(Punct::Plus))) {
                return Err(ParseError {
                    msg: String::from(
                        "nur auto-traits duerfen zusaetzliche traits im trait-objekt sein (E0225)",
                    ),
                    line: d0.line,
                    col: d0.col,
                });
            }
            return Err(self.err_here(
                "dyn-typ in klammern wird nicht unterstützt (Box<dyn T> oder &dyn T nutzen)",
            ));
        }
        let mut elems: Vec<Ty> = Vec::new();
        let mut strs: Vec<bool> = Vec::new();
        let mut isvec: Vec<bool> = Vec::new();
        let mut vecelem: Vec<Ty> = Vec::new();
        let mut vecname: Vec<String> = Vec::new();
        if !self.is_punct(Punct::RParen) {
            loop {
                let is_v0: bool = matches!(
                    self.tok_at(self.pos),
                    Some(Tok::Ident(n)) if vec_like_name(&n)
                ) && self.peek_punct(1) == Some(Punct::Lt);
                let mut is_sl0: bool = false;
                if !is_v0 {
                    let save_p: usize = self.pos;
                    if self.is_punct(Punct::Amp) {
                        self.bump();
                        self.eat_kw(Kw::Mut);
                        if self.is_punct(Punct::LBracket) {
                            is_sl0 = true;
                        } else {
                            self.pos = save_p;
                        }
                    }
                }
                if is_v0 {
                    self.bump();
                    self.expect_punct(Punct::Lt, "'<' im Vec-typ")?;
                    let (ve, vn) = self.parse_vec_elem2()?;
                    self.expect_punct(Punct::Gt, "'>' im Vec-typ")?;
                    elems.push(Ty::I32);
                    strs.push(false);
                    isvec.push(true);
                    vecelem.push(ve);
                    vecname.push(vn);
                } else if is_sl0 {
                    self.bump();
                    let (se, sn) = self.parse_vec_elem2()?;
                    self.expect_punct(Punct::RBracket, "']' im slice-typ")?;
                    elems.push(Ty::I32);
                    strs.push(false);
                    isvec.push(true);
                    vecelem.push(se);
                    vecname.push(sn);
                } else {
                    let is_str0: bool = matches!(
                        self.tok_at(self.pos),
                        Some(Tok::Ident(n)) if n == "String" || n == "str"
                    );
                    let pt: Ty = self.parse_ty()?;
                    let mut is_s: bool = is_str0;
                    if pt == Ty::Str {
                        is_s = true;
                    }
                    elems.push(pt);
                    strs.push(is_s);
                    isvec.push(false);
                    vecelem.push(Ty::Unit);
                    vecname.push(String::new());
                }
                if self.eat_punct(Punct::Comma) {
                    if self.is_punct(Punct::RParen) {
                        break;
                    }
                    continue;
                }
                break;
            }
        }
        self.expect_punct(Punct::RParen, "')' im tuple-typ")?;
        Ok(synth_tret_struct(self, &elems, &strs, &isvec, &vecelem, &vecname))
    }

    fn parse_payload_element(&mut self) -> Result<PEntry, ParseError> {
        let is_hm_peek = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "HashMap" || n == "HashSet" || n == "BTreeMap" || n == "BTreeSet")
            && self.peek_punct(1) == Some(Punct::Lt);
        if is_hm_peek {
            let mut hn = self.try_parse_hm()?;
            if hn.is_empty() {
                hn = self.try_parse_hs()?;
            }
            if !hn.is_empty() {
                self.push_hm_entry(hn.clone());
                return Ok(PEntry {
                    ty: Ty::I32,
                    custom: None,
                    ve: Ty::I32,
                    vn: hn,
                    oe: Ty::Unit,
                    on: String::new(),
                });
            }
        }
        if self.eat_punct(Punct::LParen) {
            if self.eat_punct(Punct::RParen) {
                return Ok(PEntry {
                    ty: Ty::Unit,
                    custom: None,
                    ve: Ty::Unit,
                    vn: String::new(),
                    oe: Ty::Unit,
                    on: String::new(),
                });
            }
            let name = format!("@tuple{}", self.synth_name);
            self.synth_name = format!("{}x", self.synth_name);
            let mut fields: Vec<(String, Ty)> = Vec::new();
            let mut field_custom: Vec<Option<String>> = Vec::new();
            let mut field_vec: Vec<Ty> = Vec::new();
            let mut field_vec_name: Vec<String> = Vec::new();
            let mut field_opt_elem: Vec<Ty> = Vec::new();
            let mut field_opt_name: Vec<String> = Vec::new();
            loop {
                let item = self.parse_payload_element()?;
                fields.push((String::from("f"), item.ty));
                field_custom.push(item.custom);
                field_vec.push(item.ve);
                field_vec_name.push(item.vn);
                field_opt_elem.push(item.oe);
                field_opt_name.push(item.on);
                if self.eat_punct(Punct::Comma) {
                    if self.is_punct(Punct::RParen) {
                        self.bump();
                        break;
                    }
                    continue;
                }
                self.expect_punct(Punct::RParen, "')'")?;
                break;
            }
            self.synth_structs.push(StructDecl {
                derive_mask: 0,
                name: name.clone(),
                tparams: Vec::new(),
                const_names: Vec::new(),
                field_arr: Vec::new(),
                field_names: Vec::new(),
                field_tys: Vec::new(),
                fields,
                field_custom_flat: custom_flat(&field_custom),
                field_custom,
                field_vec,
                field_vec_name,
                field_opt_elem,
                field_opt_name,
            });
            return Ok(PEntry {
                ty: Ty::I32,
                custom: Some(name),
                ve: Ty::Unit,
                vn: String::new(),
                oe: Ty::Unit,
                on: String::new(),
            });
        }
        if let Some(Tok::Ident(pname)) = self.tok_at(self.pos) {
            if vec_like_name(&pname) && self.peek_punct(1) == Some(Punct::Lt) {
                self.bump();
                self.expect_punct(Punct::Lt, "'<'")?;
                let (elem, vname) = self.parse_vec_elem2()?;
                self.expect_punct(Punct::Gt, "'>'")?;
                return Ok(PEntry {
                    ty: Ty::I32,
                    custom: None,
                    ve: elem,
                    vn: vname,
                    oe: Ty::Unit,
                    on: String::new(),
                });
            }
            if pname == "Option" && self.peek_punct(1) == Some(Punct::Lt) {
                self.bump();
                self.expect_punct(Punct::Lt, "'<'")?;
                let (oelem, oname) = self.parse_opt_payload()?;
                self.expect_punct(Punct::Gt, "'>'")?;
                return Ok(PEntry {
                    ty: Ty::I32,
                    custom: None,
                    ve: Ty::Unit,
                    vn: String::new(),
                    oe: oelem,
                    on: oname,
                });
            }
            if pname == "String" || pname == "str" {
                self.bump();
                return Ok(PEntry {
                    ty: Ty::I32,
                    custom: Some(String::from("String")),
                    ve: Ty::Unit,
                    vn: String::new(),
                    oe: Ty::Unit,
                    on: String::new(),
                });
            }
            if parse_type_name(&pname).is_some() {
                let t = self.parse_ty()?;
                if !Ty::is_num(t) && t != Ty::Bool && t != Ty::Str {
                    return Err(self.err_here("result-payload-typ nicht unterstützt"));
                }
                return Ok(PEntry {
                    ty: t,
                    custom: None,
                    ve: Ty::Unit,
                    vn: String::new(),
                    oe: Ty::Unit,
                    on: String::new(),
                });
            }
            if self.struct_names.contains(&pname) || self.enum_names.contains(&pname) {
                self.bump();
                return Ok(PEntry {
                    ty: Ty::I32,
                    custom: Some(pname),
                    ve: Ty::Unit,
                    vn: String::new(),
                    oe: Ty::Unit,
                    on: String::new(),
                });
            }
            if self.peek_punct(1) == Some(Punct::PathSep) {
                self.bump();
                let last = self.consume_path_segs(pname)?;
                if self.struct_names.contains(&last) || self.enum_names.contains(&last) {
                    return Ok(PEntry {
                        ty: Ty::I32,
                        custom: Some(last),
                        ve: Ty::Unit,
                        vn: String::new(),
                        oe: Ty::Unit,
                        on: String::new(),
                    });
                }
                if let Some(t2) = parse_type_name(&last) {
                    return Ok(PEntry {
                        ty: t2,
                        custom: None,
                        ve: Ty::Unit,
                        vn: String::new(),
                        oe: Ty::Unit,
                        on: String::new(),
                    });
                }
                return Err(self.err_here(&format!(
                    "unbekannter result-payload-typ '{last}'"
                )));
            }
        }
        Err(self.err_here("result-payload-typ erwartet (skalar/String/Vec<Typ>/Name/())"))
    }

    fn parse_named_ret(
        &mut self,
    ) -> Result<
        (
            Ty,
            String,
            Ty,
            String,
            Ty,
            String,
            Vec<Ty>,
            bool,
            PayloadTy,
            PayloadTy,
        ),
        ParseError,
    > {
        if self.is_punct(Punct::Not) {
            return Err(self.err_here(
                "never-typ '!' wird in der teilmenge nicht unterstützt (nur i32, i64, f32, f64, bool)",
            ));
        }
        if self.is_punct(Punct::Star) {
            self.bump();
            self.eat_kw(Kw::Const);
            self.eat_kw(Kw::Mut);
            if self.is_punct(Punct::LBracket) {
                self.bump();
                let _e0 = self.ident()?;
                if self.eat_punct(Punct::Semicolon) {
                    let mut lv9: i64 = -1;
                    let mut ls9: String = String::new();
                    self.parse_array_len_spec(&mut lv9, &mut ls9)?;
                }
                self.expect_punct(Punct::RBracket, "']' im rohzeiger-ret-typ")?;
            } else {
                let _r0 = self.ident()?;
                while self.is_punct(Punct::PathSep) {
                    self.bump();
                    let _r1 = self.ident()?;
                }
                if self.is_punct(Punct::Lt) {
                    self.skip_generic_args()?;
                }
            }
            return Ok((
                Ty::I32,
                String::new(),
                Ty::Unit,
                String::new(),
                Ty::Unit,
                String::new(),
                Vec::new(),
                false,
                PayloadTy::Unit,
                PayloadTy::Unit,
            ));
        }
        if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Box")
            && self.peek_punct(1) == Some(Punct::Lt)
            && matches!(self.tok_at(self.pos + 2), Some(Tok::Ident(d)) if d == "dyn")
        {
            self.bump();
            self.bump();
            self.bump();
            let mut trn: String = self.ident()?;
            while self.is_punct(Punct::PathSep) {
                self.bump();
                trn = self.ident()?;
            }
            self.parse_dyn_bindings(&trn)?;
            self.close_generic()?;
            return Ok((
                Ty::I32,
                format!("\u{1}dyn {}", trn),
                Ty::Unit,
                String::new(),
                Ty::Unit,
                String::new(),
                Vec::new(),
                false,
                PayloadTy::Unit,
                PayloadTy::Unit,
            ));
        }
        if self.is_kw(Kw::Impl) {
            self.bump();
            let mut trn_i: String = self.ident()?;
            while self.is_punct(Punct::PathSep) {
                self.bump();
                trn_i = self.ident()?;
            }
            let mut has_item: bool = false;
            let mut item_i32: bool = false;
            if self.is_punct(Punct::Lt) {
                self.bump();
                loop {
                    if self.is_punct(Punct::Gt) {
                        self.bump();
                        break;
                    }
                    if self.is_punct(Punct::Shr) {
                        self.toks[self.pos].tok = Tok::Punct(Punct::Gt);
                        self.bump();
                        break;
                    }
                    let mut bn0: String = String::new();
                    if let Some(Tok::Ident(b0)) = self.tok_at(self.pos) {
                        bn0 = b0;
                        self.bump();
                    }
                    let mut bty0: Ty = Ty::Unit;
                    if self.eat_punct(Punct::Assign) {
                        bty0 = self.parse_ty()?;
                    }
                    if bn0 == "Item" {
                        has_item = true;
                        if bty0 == Ty::I32 {
                            item_i32 = true;
                        }
                    }
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    if self.is_punct(Punct::Gt) {
                        self.bump();
                        break;
                    }
                    if self.is_punct(Punct::Shr) {
                        self.toks[self.pos].tok = Tok::Punct(Punct::Gt);
                        self.bump();
                        break;
                    }
                    break;
                }
            }
            while self.eat_punct(Punct::Plus) {
                self.ident()?;
                while self.is_punct(Punct::PathSep) {
                    self.bump();
                    self.ident()?;
                }
                if self.is_punct(Punct::Lt) {
                    self.bump();
                    self.skip_generic_args()?;
                }
            }
            if trn_i == "Iterator" && has_item && item_i32 {
                return Ok((
                    Ty::Unit,
                    String::new(),
                    Ty::Unit,
                    String::new(),
                    Ty::I32,
                    String::from("\u{1}iterret"),
                    Vec::new(),
                    false,
                    PayloadTy::Unit,
                    PayloadTy::Unit,
                ));
            }
            return Ok((
                Ty::Unit,
                String::from("\u{1}impl"),
                Ty::Unit,
                String::new(),
                Ty::Unit,
                String::new(),
                Vec::new(),
                false,
                PayloadTy::Unit,
                PayloadTy::Unit,
            ));
        }
        let mut fnsig: String = String::new();
        if self.try_parse_fnptr_ty(&mut fnsig)? {
            return Ok((
                Ty::I32,
                format!("\u{1}fnptrret:{}", fnsig),
                Ty::Unit,
                String::new(),
                Ty::Unit,
                String::new(),
                Vec::new(),
                false,
                PayloadTy::Unit,
                PayloadTy::Unit,
            ));
        }
        match self.tok_at(self.pos) {
            Some(Tok::Punct(Punct::LBracket)) => {
                self.bump();
                let (ael, avn) = self.parse_vec_elem2()?;
                let mut lv0: i64 = -1;
                let mut ls0: String = String::new();
                if self.eat_punct(Punct::Semicolon) {
                    self.parse_array_len_spec(&mut lv0, &mut ls0)?;
                }
                self.expect_punct(Punct::RBracket, "']' im array-typ")?;
                let mut rspec0: String = ls0.clone();
                if rspec0.is_empty() && lv0 >= 0 {
                    rspec0 = format!("{}", lv0);
                }
                return Ok((
                    Ty::Unit,
                    String::new(),
                    Ty::Unit,
                    rspec0,
                    ael,
                    avn,
                    Vec::new(),
                    false,
                    PayloadTy::Unit,
                    PayloadTy::Unit,
                ));
            }
            Some(Tok::Ident(name0)) => {
                if self.peek_punct(1) == Some(Punct::PathSep) {
                    self.bump();
                    let last = self.consume_path_segs(name0)?;
                    self.skip_ty_generics()?;
                    if last == "Result" {
                        return Ok((
                            Ty::I32,
                            String::new(),
                            Ty::Unit,
                            String::new(),
                            Ty::Unit,
                            String::new(),
                            Vec::new(),
                            false,
                            PayloadTy::Unit,
                            PayloadTy::Unit,
                        ));
                    }
                    if let Some(s) = parse_type_name(&last) {
                        return Ok((
                            s,
                            String::new(),
                            Ty::Unit,
                            String::new(),
                            Ty::Unit,
                            String::new(),
                            Vec::new(),
                            false,
                            PayloadTy::Unit,
                            PayloadTy::Unit,
                        ));
                    }
                    if self.struct_names.contains(&last) || self.enum_names.contains(&last) {
                        return Ok((
                            Ty::Unit,
                            last,
                            Ty::Unit,
                            String::new(),
                            Ty::Unit,
                            String::new(),
                            Vec::new(),
                            false,
                            PayloadTy::Unit,
                            PayloadTy::Unit,
                        ));
                    }
                    return Err(self.err_here(&format!("unbekannter typ '{last}'")));
                }
                let name = name0;
                if vec_like_name(&name) {
                    self.bump();
                    self.expect_punct(Punct::Lt, "'<'")?;
                    let (elem, vname) = self.parse_vec_elem2()?;
                    self.expect_punct(Punct::Gt, "'>'")?;
                    return Ok((Ty::Unit, String::new(), Ty::Unit, String::new(), elem, vname, Vec::new(), false, PayloadTy::Unit, PayloadTy::Unit))
                } else if name == "HashMap" && self.peek_punct(1) == Some(Punct::Lt) {
                    self.bump();
                    let hn = self.parse_hm_tail(false)?;
                    return Ok((Ty::Unit, String::new(), Ty::Unit, String::new(), Ty::I32, hn, Vec::new(), false, PayloadTy::Unit, PayloadTy::Unit))
                } else if name == "HashSet" && self.peek_punct(1) == Some(Punct::Lt) {
                    self.bump();
                    let hn = self.parse_hs_tail(false)?;
                    return Ok((Ty::Unit, String::new(), Ty::Unit, String::new(), Ty::I32, hn, Vec::new(), false, PayloadTy::Unit, PayloadTy::Unit))
                } else if name == "BTreeMap" && self.peek_punct(1) == Some(Punct::Lt) {
                    self.bump();
                    let hn = self.parse_hm_tail(true)?;
                    return Ok((Ty::Unit, String::new(), Ty::Unit, String::new(), Ty::I32, hn, Vec::new(), false, PayloadTy::Unit, PayloadTy::Unit))
                } else if name == "BTreeSet" && self.peek_punct(1) == Some(Punct::Lt) {
                    self.bump();
                    let hn = self.parse_hs_tail(true)?;
                    return Ok((Ty::Unit, String::new(), Ty::Unit, String::new(), Ty::I32, hn, Vec::new(), false, PayloadTy::Unit, PayloadTy::Unit))
                } else if name == "Cow" && self.peek_punct(1) == Some(Punct::Lt) {
                    self.bump();
                    self.expect_punct(Punct::Lt, "'<'")?;
                    if self.is_punct(Punct::Comma) {
                        self.bump();
                    }
                    if self.is_punct(Punct::LBracket) {
                        self.bump();
                        let (se, svn) = self.parse_vec_elem2()?;
                        self.expect_punct(Punct::RBracket, "']' im Cow-slice")?;
                        self.expect_punct(Punct::Gt, "'>'")?;
                        return Ok((Ty::Unit, String::new(), Ty::Unit, String::new(), se, svn, Vec::new(), false, PayloadTy::Unit, PayloadTy::Unit))
                    }
                    let ciname: String = self.ident()?;
                    if ciname != "str" && ciname != "String" {
                        return Err(self.err_here(
                            "Cow nur für str/String/[T] unterstützt",
                        ));
                    }
                    self.expect_punct(Punct::Gt, "'>'")?;
                    return Ok((Ty::Str, String::new(), Ty::Unit, String::new(), Ty::Unit, String::new(), Vec::new(), false, PayloadTy::Unit, PayloadTy::Unit))
                } else if (name == "Cell" || name == "RefCell" || name == "Rc" || name == "Arc") && self.peek_punct(1) == Some(Punct::Lt) {
                    self.bump();
                    self.expect_punct(Punct::Lt, "'<'")?;
                    let iname: String = self.ident()?;
                    let mut it2: Option<Ty> = parse_type_name(&iname);
                    if iname == "String" || iname == "str" {
                        it2 = Some(Ty::Str);
                    }
                    let mut itv2: Ty = Ty::Unit;
                    let mut have_it2: bool = false;
                    if let Some(x) = it2 {
                        itv2 = x;
                        have_it2 = true;
                    }
                    if !have_it2 {
                        return Err(self.err_here(
                            "Rc/Arc/Cell/RefCell nur für skalar/String (kein sharing)",
                        ));
                    }
                    self.expect_punct(Punct::Gt, "'>'")?;
                    return Ok((itv2, String::new(), Ty::Unit, String::new(), Ty::Unit, String::new(), Vec::new(), false, PayloadTy::Unit, PayloadTy::Unit))
                } else if name == "Option" {
                    self.bump();
                    self.expect_punct(Punct::Lt, "'<'")?;
                    let (oel, oname) = self.parse_opt_payload()?;
                    self.expect_punct(Punct::Gt, "'>'")?;
                    if oname.is_empty()
                        && !Ty::is_num(oel)
                        && oel != Ty::Bool
                        && oel != Ty::Str
                    {
                        return Err(self.err_here(&format!(
                            "option-payload-typ '{}' nicht unterstützt (nur skalar/String/enum)",
                            Ty::name(oel)
                        )));
                    }
                    return Ok((oel, String::new(), oel, oname, Ty::Unit, String::new(), Vec::new(), false, PayloadTy::Unit, PayloadTy::Unit))
                } else if name == "Result" {
                    self.bump();
                    self.expect_punct(Punct::Lt, "'<'")?;
                    let ok = self.parse_result_payload()?;
                    self.expect_punct(Punct::Comma, "',' in Result<T, E>")?;
                    let err = self.parse_result_payload()?;
                    self.eat_punct(Punct::Comma);
                    self.expect_punct(Punct::Gt, "'>'")?;
                    return Ok((
                        Ty::Unit,
                        String::new(),
                        Ty::Unit,
                        String::new(),
                        Ty::Unit,
                        String::new(),
                        Vec::new(),
                        true,
                        ok,
                        err,
                    ))
                } else if parse_type_name(&name).is_some() {
                    return Ok((
                        self.parse_ty()?,
                        String::new(),
                        Ty::Unit,
                        String::new(),
                        Ty::Unit,
                        String::new(),
                        Vec::new(),
                        false,
                        PayloadTy::Unit,
                        PayloadTy::Unit,
                    ))
                } else if self.is_punct(Punct::LBrace) {
                    return Ok((
                    Ty::Unit,
                    String::new(),
                    Ty::Unit,
                    String::new(),
                    Ty::Unit,
                    String::new(),
                    Vec::new(),
                    false,
                    PayloadTy::Unit,
                    PayloadTy::Unit,
                ))
                } else {
                    self.bump();
                    self.skip_ty_generics()?;
                    return Ok((Ty::Unit, name, Ty::Unit, String::new(), Ty::Unit, String::new(), Vec::new(), false, PayloadTy::Unit, PayloadTy::Unit))
                };
            }
            Some(Tok::Punct(Punct::Amp)) => {
                self.bump();
                self.eat_kw(Kw::Mut);
                if self.eat_punct(Punct::LBracket) {
                    let (sel, svn) = self.parse_vec_elem2()?;
                    let mut lv1: i64 = -1;
                    let mut ls1: String = String::new();
                    if self.eat_punct(Punct::Semicolon) {
                        self.parse_array_len_spec(&mut lv1, &mut ls1)?;
                    }
                    self.expect_punct(Punct::RBracket, "']' im slice-typ")?;
                    let mut spec1: String = ls1.clone();
                    if spec1.is_empty() && lv1 >= 0 {
                        spec1 = format!("{}", lv1);
                    }
                    return Ok((
                        Ty::Unit,
                        String::new(),
                        Ty::Unit,
                        spec1,
                        sel,
                        svn,
                        Vec::new(),
                        false,
                        PayloadTy::Unit,
                        PayloadTy::Unit,
                    ));
                }
                let at = self.parse_ty()?;
                return Ok((
                    at,
                    String::new(),
                    Ty::Unit,
                    String::new(),
                    Ty::Unit,
                    String::new(),
                    Vec::new(),
                    false,
                    PayloadTy::Unit,
                    PayloadTy::Unit,
                ))
            }
            Some(Tok::Punct(Punct::LParen)) => {
                self.bump();
                if self.eat_punct(Punct::RParen) {
                    return Ok((
                    Ty::Unit,
                    String::new(),
                    Ty::Unit,
                    String::new(),
                    Ty::Unit,
                    String::new(),
                    Vec::new(),
                    false,
                    PayloadTy::Unit,
                    PayloadTy::Unit,
                ));
                }
                let mut tys: Vec<Ty> = Vec::new();
                let mut strs: Vec<bool> = Vec::new();
                let mut has_str: bool = false;
                loop {
                    let is_str0: bool = matches!(
                        self.tok_at(self.pos),
                        Some(Tok::Ident(n)) if n == "String" || n == "str"
                    );
                    let pt = self.parse_ty()?;
                    let mut is_s: bool = is_str0;
                    if pt == Ty::Str {
                        is_s = true;
                        has_str = true;
                    }
                    tys.push(pt);
                    strs.push(is_s);
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    break;
                }
                self.expect_punct(Punct::RParen, "')'")?;
                if has_str {
                    let ev: Vec<bool> = Vec::new();
                    let ee: Vec<Ty> = Vec::new();
                    let en: Vec<String> = Vec::new();
                    let key: String = synth_tret_struct(self, &tys, &strs, &ev, &ee, &en);
                    return Ok((
                        Ty::Unit,
                        key,
                        Ty::Unit,
                        String::new(),
                        Ty::Unit,
                        String::new(),
                        Vec::new(),
                        false,
                        PayloadTy::Unit,
                        PayloadTy::Unit,
                    ));
                }
                return Ok((Ty::Unit, String::new(), Ty::Unit, String::new(), Ty::Unit, String::new(), tys, false, PayloadTy::Unit, PayloadTy::Unit))
            }
            _ => {}
        }
        return Ok((
            Ty::Unit,
            String::new(),
            Ty::Unit,
            String::new(),
            Ty::Unit,
            String::new(),
            Vec::new(),
            false,
            PayloadTy::Unit,
            PayloadTy::Unit,
        ));
    }

    fn try_parse_fnptr_ty(&mut self, sig_out: &mut String) -> Result<bool, ParseError> {
        *sig_out = String::new();
        let save: usize = self.pos;
        if matches!(self.tok_at(self.pos), Some(Tok::Kw(Kw::Unsafe))) {
            self.bump();
        }
        let mut is_ext: bool = false;
        if matches!(self.tok_at(self.pos), Some(Tok::Kw(Kw::Extern))) {
            self.bump();
            is_ext = true;
        } else if let Some(Tok::Ident(n1)) = self.tok_at(self.pos) {
            if n1 == "extern" {
                self.bump();
                is_ext = true;
            }
        }
        if !is_ext {
            self.pos = save;
            return Ok(false);
        }
        let mut abi_ok: bool = false;
        if let Some(Tok::Str(s0)) = self.tok_at(self.pos) {
            if s0 == "C" {
                self.bump();
                abi_ok = true;
            }
        }
        if !abi_ok || !self.is_kw(Kw::Fn) {
            self.pos = save;
            return Ok(false);
        }
        self.bump();
        self.expect_punct(Punct::LParen, "'(' im fnptr-typ")?;
        let mut pts: Vec<String> = Vec::new();
        if !self.is_punct(Punct::RParen) {
            loop {
                let p0: String = self.ident()?;
                let mut pn: String = p0;
                while self.is_punct(Punct::PathSep) {
                    self.bump();
                    pn = self.ident()?;
                }
                pts.push(pn);
                if self.eat_punct(Punct::Comma) {
                    continue;
                }
                break;
            }
        }
        self.expect_punct(Punct::RParen, "')' im fnptr-typ")?;
        let mut rt: String = String::from("()");
        if self.eat_punct(Punct::Arrow) {
            let r0: String = self.ident()?;
            let mut r2: String = r0;
            while self.is_punct(Punct::PathSep) {
                self.bump();
                r2 = self.ident()?;
            }
            rt = r2;
            if self.is_punct(Punct::Lt) {
                self.skip_generic_args()?;
            }
        }
        let mut sig: String = String::new();
        let mut i: usize = 0;
        while i < pts.len() {
            if i > 0 {
                sig.push(',');
            }
            sig.push_str(&pts[i]);
            i += 1;
        }
        sig.push_str("->");
        sig.push_str(&rt);
        *sig_out = sig;
        Ok(true)
    }

    fn parse_param_ty(
        &mut self,
    ) -> Result<(Ty, Ty, String, String, Ty, String, bool), ParseError> {
        let mut mut_ref = false;
        if self.is_punct(Punct::Amp) {
            self.bump();
            if self.eat_kw(Kw::Mut) {
                mut_ref = true;
            }
        }
        let mut fsigp: String = String::new();
        if self.try_parse_fnptr_ty(&mut fsigp)? {
            return Ok((
                Ty::I32,
                Ty::Unit,
                format!("\u{1}fnptp:{}", fsigp),
                String::new(),
                Ty::Unit,
                String::new(),
                mut_ref,
            ));
        }
        if self.is_punct(Punct::Star) {
            self.bump();
            self.eat_kw(Kw::Const);
            self.eat_kw(Kw::Mut);
            let mut arrp: bool = false;
            if self.is_punct(Punct::LBracket) {
                self.bump();
                arrp = true;
            }
            let q0: String = self.ident()?;
            let mut pointee: String = q0;
            if arrp {
                if self.eat_punct(Punct::Semicolon) {
                    let mut plv: i64 = -1;
                    let mut pls: String = String::new();
                    self.parse_array_len_spec(&mut plv, &mut pls)?;
                }
                self.expect_punct(Punct::RBracket, "']' im rohzeiger-param")?;
            } else {
                while self.is_punct(Punct::PathSep) {
                    self.bump();
                    pointee = self.ident()?;
                }
                if self.is_punct(Punct::Lt) {
                    self.skip_generic_args()?;
                }
            }
            return Ok((
                Ty::I32,
                Ty::Unit,
                format!("\u{1}ptrp:{}", pointee),
                String::new(),
                Ty::Unit,
                String::new(),
                mut_ref,
            ));
        }
        let is_opt = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Option")
            && self.peek_punct(1) == Some(Punct::Lt);
        if is_opt {
            self.bump();
            self.expect_punct(Punct::Lt, "'<'")?;
            let (oel, oname) = self.parse_opt_payload()?;
            self.expect_punct(Punct::Gt, "'>'")?;
            if oname.is_empty() && !Ty::is_num(oel) && oel != Ty::Bool && oel != Ty::Str {
                return Err(self.err_here(
                    "option-param-typ nicht unterstützt (nur skalar/String/enum)",
                ));
            }
            return Ok((Ty::I32, Ty::Unit, String::new(), String::new(), oel, oname, mut_ref));
        }
        let is_cow_param = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Cow")
            && self.peek_punct(1) == Some(Punct::Lt);
        if is_cow_param {
            self.bump();
            self.expect_punct(Punct::Lt, "'<'")?;
            if self.is_punct(Punct::Comma) {
                self.bump();
            }
            if self.is_punct(Punct::LBracket) {
                self.bump();
                let (cse, csvn) = self.parse_vec_elem2()?;
                self.expect_punct(Punct::RBracket, "']' im Cow-param")?;
                self.expect_punct(Punct::Gt, "'>' im Cow-param")?;
                return Ok((Ty::I32, cse, csvn, String::new(), Ty::Unit, String::new(), mut_ref));
            }
            let cin: String = self.ident()?;
            if cin != "str" && cin != "String" {
                return Err(self.err_here("Cow-parameter nur für str/String/[T] unterstützt"));
            }
            self.expect_punct(Punct::Gt, "'>' im Cow-param")?;
            return Ok((Ty::Str, Ty::Unit, String::new(), String::new(), Ty::Unit, String::new(), mut_ref));
        }
        if self.is_punct(Punct::LBracket) {
            self.bump();
            let sel = self.parse_vec_elem()?;
            let mut lv3: i64 = -1;
            let mut ls3: String = String::new();
            if self.eat_punct(Punct::Semicolon) {
                self.parse_array_len_spec(&mut lv3, &mut ls3)?;
            }
            self.expect_punct(Punct::RBracket, "']' im slice-typ")?;
            let mut spec3: String = ls3.clone();
            if spec3.is_empty() && lv3 >= 0 {
                spec3 = format!("{}", lv3);
            }
            return Ok((Ty::I32, sel, String::new(), String::new(), Ty::Unit, spec3, mut_ref));
        }
        if self.is_kw(Kw::Impl) {
            self.bump();
            let _tr = self.ident()?;
            self.expect_punct(Punct::Lt, "'<' in impl-trait-param")?;
            let inner = self.ident()?;
            self.expect_punct(Punct::Gt, "'>' in impl-trait-param")?;
            if inner == "String" || inner == "str" {
                return Ok((Ty::Str, Ty::Unit, String::new(), String::new(), Ty::Unit, String::new(), mut_ref));
            }
            return Err(self.err_here(&format!(
                "impl-trait-parameter nur für 'Into<String>' unterstützt, nicht '{inner}'"
            )));
        }
        if let Some(Tok::Ident(name0)) = self.tok_at(self.pos) {
            if matches!(self.tok_at(self.pos + 1), Some(Tok::Punct(Punct::PathSep)))
            {
                self.bump();
                let last = self.consume_path_segs(name0)?;
                self.skip_ty_generics()?;
                if last == "Formatter" {
                    return Ok((Ty::Str, Ty::Unit, String::new(), String::new(), Ty::Unit, String::new(), mut_ref));
                }
                if last == "Result" {
                    return Ok((Ty::I32, Ty::Unit, String::new(), String::new(), Ty::Unit, String::new(), mut_ref));
                }
                if let Some(s) = parse_type_name(&last) {
                    return Ok((s, Ty::Unit, String::new(), String::new(), Ty::Unit, String::new(), mut_ref));
                }
                if self.struct_names.contains(&last) || self.enum_names.contains(&last) {
                    return Ok((Ty::I32, Ty::Unit, String::new(), last, Ty::Unit, String::new(), mut_ref));
                }
                return Err(self.err_here(&format!("unbekannter typ '{last}'")));
            }
        }
        let is_hm_peek = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "HashMap" || n == "HashSet" || n == "BTreeMap" || n == "BTreeSet")
            && self.peek_punct(1) == Some(Punct::Lt);
        if is_hm_peek {
            let mut hn = self.try_parse_hm()?;
            if hn.is_empty() {
                hn = self.try_parse_hs()?;
            }
            if !hn.is_empty() {
                self.push_hm_entry(hn.clone());
                return Ok((Ty::I32, Ty::I32, hn, String::new(), Ty::Unit, String::new(), mut_ref));
            }
        }
        let is_vec = matches!(self.tok_at(self.pos), Some(Tok::Ident(name)) if vec_like_name(&name))
            && self.peek_punct(1) == Some(Punct::Lt);
        if is_vec {
            self.bump();
            self.expect_punct(Punct::Lt, "'<'")?;
            let (vel, vname) = self.parse_vec_elem2()?;
            self.expect_punct(Punct::Gt, "'>'")?;
            return Ok((Ty::I32, vel, vname, String::new(), Ty::Unit, String::new(), mut_ref));
        }
        if let Some(Tok::Ident(name)) = self.tok_at(self.pos) {
            let scalar = parse_type_name(&name).is_some();
            if !scalar
                && (self.struct_names.contains(&name) || self.enum_names.contains(&name))
            {
                self.bump();
                self.skip_ty_generics()?;
                return Ok((Ty::I32, Ty::Unit, String::new(), name, Ty::Unit, String::new(), mut_ref));
            }
            if !scalar {
                self.bump();
                self.skip_ty_generics()?;
                return Ok((Ty::I32, Ty::Unit, String::new(), name, Ty::Unit, String::new(), mut_ref));
            }
        }
        Ok((self.parse_ty()?, Ty::Unit, String::new(), String::new(), Ty::Unit, String::new(), mut_ref))
    }

    fn parse_extern_imports(
        &mut self,
        module: &str,
        out: &mut Vec<ImportDecl>,
    ) -> Result<(), ParseError> {
        self.bump();
        self.bump();
        self.expect_punct(Punct::LBrace, "'{' nach extern \"C\"")?;
        while !self.is_punct(Punct::RBrace) {
            if !self.more() {
                return Err(self.err_here("'}' nach extern-imports fehlt"));
            }
            if matches!(self.tok_at(self.pos), Some(Tok::Attr(_))) {
                self.bump();
                continue;
            }
            self.eat_kw(Kw::Fn);
            let nm: String = self.ident()?;
            self.expect_punct(Punct::LParen, "'(' nach import-name")?;
            let mut params: Vec<Ty> = Vec::new();
            if !self.is_punct(Punct::RParen) {
                loop {
                    let _pn: String = self.ident()?;
                    self.expect_punct(Punct::Colon, "':' im import-parameter")?;
                    let pt: Ty = self.parse_ty()?;
                    params.push(pt);
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    break;
                }
            }
            self.expect_punct(Punct::RParen, "')' nach import-parametern")?;
            let mut ret: Ty = Ty::Unit;
            if self.eat_punct(Punct::Arrow) {
                ret = self.parse_ty()?;
            }
            self.expect_punct(Punct::Semicolon, "';' nach import-deklaration")?;
            out.push(ImportDecl {
                name: nm,
                module: module.to_string(),
                params,
                ret,
            });
        }
        self.expect_punct(Punct::RBrace, "'}' nach extern-imports")?;
        Ok(())
    }

    fn parse_dyn_bindings(&mut self, trn: &str) -> Result<(), ParseError> {
        let mut bound: Vec<String> = Vec::new();
        if self.is_punct(Punct::Lt) {
            self.bump();
            let mut depth: i32 = 0;
            loop {
                if !self.more() {
                    return Err(self.err_here("'>' nach dyn-bindings fehlt"));
                }
                if self.is_punct(Punct::Lt) {
                    depth += 1;
                    self.bump();
                    continue;
                }
                if self.is_punct(Punct::Shr) {
                    if depth >= 1 {
                        self.bump();
                        depth -= 2;
                        continue;
                    }
                    self.toks[self.pos].tok = Tok::Punct(Punct::Gt);
                    self.bump();
                    break;
                }
                if self.is_punct(Punct::Gt) {
                    self.bump();
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                    continue;
                }
                if depth == 0 {
                    if let Some(Tok::Ident(n0)) = self.tok_at(self.pos) {
                        if self.peek_punct(1) == Some(Punct::Assign)
                            || self.peek_punct(1) == Some(Punct::Gt)
                            || self.peek_punct(1) == Some(Punct::Comma)
                            || self.peek_punct(1) == Some(Punct::Shr)
                        {
                            bound.push(n0);
                        }
                    }
                    if self.is_punct(Punct::Comma) {
                        self.bump();
                        continue;
                    }
                }
                self.bump();
            }
        }
        let mut i: usize = 0;
        while i < self.trait_assoc_tr.len() {
            let tr0: String = self.trait_assoc_tr[i].clone();
            if tr0 == trn {
                let nm: String = self.trait_assoc_name[i].clone();
                let mut have: bool = false;
                let mut b: usize = 0;
                while b < bound.len() {
                    if bound[b] == nm {
                        have = true;
                    }
                    b += 1;
                }
                if !have {
                    return Err(self.err_here(&format!(
                        "assoziierten typ '{nm}' im dyn-typ '{trn}' binden (E0191)"
                    )));
                }
            }
            i += 1;
        }
        Ok(())
    }

    fn parse_fn(&mut self) -> Result<FuncDecl, ParseError> {
        let mut export = false;
        let mut vis_pub = false;
        let mut vis_scope: String = String::new();
        let mut is_async: bool = false;
        let mut is_const: bool = false;
        while self.more() {
            let t: TokPos = self.toks[self.pos].clone();
            match &t.tok {
                Tok::Attr(text) => {
                    self.bump();
                    if text == "no_mangle" {
                        export = true;
                    } else if text.starts_with("allow(")
                        || text.starts_with("cfg(")
                        || text.starts_with("cfg_attr(")
                        || attr_ignorable(&text)
                    {
                    } else {
                        return Err(ParseError {
                            msg: "attribut unterstützt nur 'no_mangle' in der teilmenge"
                                .to_string(),
                            line: t.line,
                            col: t.col,
                        });
                    };
                }
                Tok::Kw(Kw::Unsafe) | Tok::Kw(Kw::Extern) => {
                    self.bump();
                    if matches!(self.tok_at(self.pos), Some(Tok::Str(_))) {
                        self.bump();
                    };
                }
                Tok::Kw(Kw::Const) => {
                    self.bump();
                    is_const = true;
                }
                Tok::Kw(Kw::Pub) => {
                    vis_scope = self.pub_scope_text();
                    self.bump();
                    if self.is_punct(Punct::LParen) {
                        self.skip_balanced_parens()?;
                    }
                    vis_pub = true;
                }
                Tok::Ident(nm0) => {
                    if nm0 == "async" {
                        self.bump();
                        is_async = true;
                    } else {
                        break;
                    }
                }
                _ => break,
            }
        }
        if !self.eat_kw(Kw::Fn) {
            return Err(self.err_here("erwartet fn, let attr deklaration oder 'fn'"));
        }
        let name = self.ident()?;
        let mut tparams: Vec<String> = Vec::new();
        let mut bound_names: Vec<String> = Vec::new();
        let mut bound_traits: Vec<String> = Vec::new();
        let mut const_names: Vec<String> = Vec::new();
        if self.is_punct(Punct::Lt) {
            self.parse_tparam_list(
                &mut tparams,
                &mut bound_names,
                &mut bound_traits,
                &mut const_names,
            )?;
        }
        self.cur_tparams = tparams.clone();
        for cn1 in const_names.iter() {
            self.cur_tparams.push(cn1.clone());
        }
        self.expect_punct(Punct::LParen, "'('")?;
        let mut params: Vec<Param> = Vec::new();
        let mut has_self = false;
        let mut self_mut = false;
        if !self.is_punct(Punct::RParen) {
            loop {
                let mut keep_param: bool = true;
                while matches!(self.tok_at(self.pos), Some(Tok::Attr(_))) {
                    let tpos0: TokPos = self.toks[self.pos].clone();
                    match tpos0.tok {
                        Tok::Attr(atext) => {
                            if !attr_effective_keeps(&atext, &self.features) {
                                keep_param = false;
                            }
                        }
                        _ => {}
                    }
                    self.bump();
                }
                let is_amp = self.eat_punct(Punct::Amp);
                let mutable = self.eat_kw(Kw::Mut);
                if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "self") {
                    if !keep_param {
                        return Err(self.err_here(
                            "bedingtes 'self' in der parameterliste wird nicht unterstützt",
                        ));
                    }
                    self.bump();
                    has_self = true;
                    self_mut = mutable;
                    if self.eat_punct(Punct::Comma) {
                        if self.is_punct(Punct::RParen) {
                            break;
                        }
                        continue;
                    }
                    break;
                }
                let pname = self.ident()?;
                self.expect_punct(Punct::Colon, "':' hinter parameter name")?;
                let mut by_ref0: bool = is_amp && !mutable;
                if self.is_punct(Punct::Amp)
                    && !matches!(self.tok_at(self.pos + 1), Some(Tok::Kw(Kw::Mut)))
                {
                    by_ref0 = true;
                }
                let (ty, vec_elem, vec_name, ty_name, opt_elem, opt_name, ty_mut_ref) =
                    self.parse_param_ty()?;
                let pp: Param = Param {
                    name: pname,
                    ty,
                    vec_elem,
                    vec_name,
                    ty_name,
                    opt_elem,
                    opt_name,
                    mutable,
                    mut_ref: ty_mut_ref || (is_amp && mutable),
                    by_ref: by_ref0,
                };
                if keep_param {
                    params.push(pp);
                }
                if self.eat_punct(Punct::Comma) {
                    if self.is_punct(Punct::RParen) {
                        break;
                    }
                    continue;
                }
                break;
            }
        }
        self.expect_punct(Punct::RParen, "')'")?;
        let mut dyn_ps: Vec<String> = Vec::new();
        let mut dyn_pv: Vec<Param> = Vec::new();
        let mut dpi: usize = 0;
        while dpi < params.len() {
            let mut pdp: Param = params[dpi].clone();
            let pn0: String = pdp.ty_name.clone();
            if pn0.starts_with("__dynm") {
                pdp.mut_ref = true;
                dyn_ps.push(pn0);
            } else if pn0.starts_with("__dyn") {
                dyn_ps.push(pn0);
            }
            dyn_pv.push(pdp);
            dpi += 1;
        }
        params = dyn_pv;
        if !dyn_ps.is_empty() && has_self {
            return Err(self.err_here(
                "dyn-trait-parameter in methoden nicht unterstützt (nur freie funktionen)",
            ));
        }
        let mut di0: usize = 0;
        while di0 < dyn_ps.len() {
            let dn0: String = dyn_ps[di0].clone();
            let mut have_d: bool = false;
            let mut ti_d: usize = 0;
            while ti_d < tparams.len() {
                let td0: String = tparams[ti_d].clone();
                if td0 == dn0 {
                    have_d = true;
                }
                ti_d += 1;
            }
            if !have_d {
                tparams.push(dn0);
            }
            di0 += 1;
        }
        if !dyn_ps.is_empty() {
            self.cur_tparams = tparams.clone();
        }
        let mut ret: Ty = Ty::Unit;
        let mut ret_name: String = String::new();
        let mut ret_opt: Ty = Ty::Unit;
        let mut ret_opt_name: String = String::new();
        let mut ret_vec: Ty = Ty::Unit;
        let mut ret_vec_name: String = String::new();
        let mut ret_tuple: Vec<Ty> = Vec::new();
        let mut ret_res: bool = false;
        let mut ret_ok: PayloadTy = PayloadTy::Unit;
        let mut ret_err: PayloadTy = PayloadTy::Unit;
        let mut ret_gen: Vec<String> = Vec::new();
        if self.eat_punct(Punct::Arrow) {
            let mut is_genret: bool = false;
            if let Some(Tok::Ident(gn0)) = self.tok_at(self.pos) {
                if (self.struct_names.contains(&gn0) || self.enum_names.contains(&gn0))
                    && self.peek_punct(1) == Some(Punct::Lt)
                {
                    is_genret = true;
                }
            }
            if is_genret {
                if let Some(Tok::Ident(gn1)) = self.tok_at(self.pos) {
                    self.bump();
                    ret_name = gn1;
                }
                self.expect_punct(Punct::Lt, "'<' nach rückgabe-struct")?;
                loop {
                    if let Some(Tok::Ident(ga)) = self.tok_at(self.pos) {
                        ret_gen.push(ga);
                        self.bump();
                        if self.eat_punct(Punct::Comma) {
                            continue;
                        }
                    }
                    break;
                }
                self.expect_punct(Punct::Gt, "'>' nach rückgabe-typargumenten")?;
            } else {
            let mut is_tret: bool = false;
            if let Some(Tok::Ident(rn0)) = self.tok_at(self.pos) {
                let mut ti0: usize = 0;
                while ti0 < tparams.len() {
                    let tn0: String = tparams[ti0].clone();
                    if tn0 == rn0 {
                        is_tret = true;
                    }
                    ti0 += 1;
                }
            }
            if is_tret {
                if let Some(Tok::Ident(rn1)) = self.tok_at(self.pos) {
                    self.bump();
                    ret_name = rn1;
                }
            } else {
                let (r0, r1, r2, r3, r4, r5, r6, r7, r8, r9) = self.parse_named_ret()?;
                ret = r0;
                ret_name = r1;
                ret_opt = r2;
                ret_opt_name = r3;
                ret_vec = r4;
                ret_vec_name = r5;
                ret_tuple = r6;
                ret_res = r7;
                ret_ok = r8;
                ret_err = r9;
            }
            }
        }
        self.capture_where_bounds(&mut bound_names, &mut bound_traits)?;
        self.async_vars.clear();
        if is_async {
            self.async_depth += 1;
        }
        let mut iter_ret_f: bool = false;
        if ret_vec_name == "\u{1}iterret" {
            ret_vec_name = String::new();
            iter_ret_f = true;
        }
        self.iter_ret = iter_ret_f;
        let mut ret_scalar0: bool = false;
        if ret == Ty::I32 || ret == Ty::I64 || ret == Ty::F32 || ret == Ty::F64 || ret == Ty::Bool {
            if ret_name.is_empty()
                && ret_vec_name.is_empty()
                && ret_opt_name.is_empty()
                && ret_tuple.is_empty()
                && !ret_res
            {
                ret_scalar0 = true;
            }
        }
        self.ret_scalar_ctx = ret_scalar0;
        let body = self.parse_fn_body()?;
        self.ret_scalar_ctx = false;
        self.iter_ret = false;
        if is_async {
            self.async_depth -= 1;
        }
        self.cur_tparams = Vec::new();
        Ok(FuncDecl {
            name,
            module: self.cur_module.clone(),
            vis_pub,
            vis_scope,
            tparams,
            bound_names,
            bound_traits,
            const_names,
            const_vals: Vec::new(),
            impl_tparams: Vec::new(),
            impl_args: Vec::new(),
            ret_gen,
            export,
            params,
            ret,
            ret_name,
            ret_opt,
            ret_opt_name,
            ret_opt_tuple: Vec::new(),
            ret_vec,
            ret_vec_name,
            ret_tuple,
            ret_res,
            ret_ok,
            ret_err,
            has_self,
            self_mut,
            is_async,
            is_const,
            body,
        })
    }

    fn close_generic(&mut self) -> Result<(), ParseError> {
        let gt: bool = self.is_punct(Punct::Gt);
        let shr: bool = self.is_punct(Punct::Shr);
        if gt {
            self.bump();
            Ok(())
        } else if shr {
            self.toks[self.pos].tok = Tok::Punct(Punct::Gt);
            Ok(())
        } else {
            Err(self.err_here("erwartet '>'"))
        }
    }

    fn parse_variant_field_entries(
        &mut self,
    ) -> Result<(Vec<(Ty, Option<String>)>, Ty, String), ParseError> {
        let is_option = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Option")
            && self.peek_punct(1) == Some(Punct::Lt);
        if is_option {
            self.bump();
            self.bump();
            let mut out: Vec<(Ty, Option<String>)> = vec![(Ty::I32, None)];
            let is_vec = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if vec_like_name(&n))
                && self.peek_punct(1) == Some(Punct::Lt);
            let is_box = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Box")
                && self.peek_punct(1) == Some(Punct::Lt);
            if is_vec {
                self.bump();
                self.bump();
                let (elem, vname) = self.parse_vec_elem2()?;
                self.close_generic()?;
                self.close_generic()?;
                for _ in 0..3 {
                    out.push((Ty::I32, None));
                }
                let enc: String = if !vname.is_empty() {
                    vname
                } else if elem == Ty::Str {
                    String::from("String")
                } else {
                    Ty::name(elem).to_string()
                };
                return Ok((out, Ty::Unit, format!("@onv({enc})")));
            } else if is_box {
                self.bump();
                self.bump();
                self.skip_generic_args()?;
                self.close_generic()?;
                out.push((Ty::I32, None));
            } else if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
                if n == "String" || n == "str" {
                    self.bump();
                    self.close_generic()?;
                    out.push((Ty::I32, Some("String".to_string())));
                } else if parse_type_name(&n).is_none()
                    && (self.enum_names.contains(&n) || self.struct_names.contains(&n))
                {
                    self.bump();
                    self.close_generic()?;
                    out.push((Ty::I32, Some(n)));
                } else {
                    let t = self.parse_ty()?;
                    self.close_generic()?;
                    out.push((t, None));
                    let vmn: String = format!("@onv2({})", Ty::name(t));
                    return Ok((out, Ty::Unit, vmn));
                }
            } else {
                let t = self.parse_ty()?;
                self.close_generic()?;
                out.push((t, None));
                let vmn2: String = format!("@onv2({})", Ty::name(t));
                return Ok((out, Ty::Unit, vmn2));
            }
            return Ok((out, Ty::Unit, String::new()));
        }
        if self.is_punct(Punct::LBracket) {
            self.bump();
            let (elem, vname) = self.parse_vec_elem2()?;
            if self.eat_punct(Punct::Semicolon) {
                let mut len_ok: bool = false;
                if let Some(Tok::Int(_, _)) = self.tok_at(self.pos) {
                    len_ok = true;
                }
                if let Some(Tok::Ident(_)) = self.tok_at(self.pos) {
                    len_ok = true;
                }
                if !len_ok {
                    return Err(self.err_here("array-länge erwartet"));
                }
                self.bump();
            }
            self.expect_punct(Punct::RBracket, "']' im array-typ")?;
            if !vname.is_empty() {
                return Ok((
                    vec![(Ty::I32, None), (Ty::I32, None), (Ty::I32, None)],
                    Ty::Unit,
                    vname,
                ));
            }
            return Ok((
                vec![(Ty::I32, None), (Ty::I32, None), (Ty::I32, None)],
                elem,
                String::new(),
            ));
        }
        let is_vec = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if vec_like_name(&n))
            && self.peek_punct(1) == Some(Punct::Lt);
        if is_vec {
            self.bump();
            self.bump();
            let (elem, vname) = self.parse_vec_elem2()?;
            self.close_generic()?;
            if !vname.is_empty() {
                return Ok((
                    vec![(Ty::I32, None), (Ty::I32, None), (Ty::I32, None)],
                    Ty::Unit,
                    vname,
                ));
            }
            return Ok((
                vec![(Ty::I32, None), (Ty::I32, None), (Ty::I32, None)],
                elem,
                String::new(),
            ));
        }
        let is_box = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Box")
            && self.peek_punct(1) == Some(Punct::Lt);
        if is_box {
            self.bump();
            self.bump();
            let mut nbox: usize = 1;
            loop {
                let mut nested: bool = false;
                if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
                    if n == "Box" && self.peek_punct(1) == Some(Punct::Lt) {
                        self.bump();
                        self.bump();
                        nbox += 1;
                        nested = true;
                    }
                }
                if !nested {
                    break;
                }
            }
            let mut inner: String = String::new();
            if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
                inner = n.clone();
                let is_vb: bool =
                    vec_like_name(&n) && self.peek_punct(1) == Some(Punct::Lt);
                self.bump();
                if is_vb {
                    self.bump();
                    let (ielem, ivname) = self.parse_vec_elem2()?;
                    if ivname.starts_with('@') {
                        return Err(self.err_here(
                            "Box<Vec<...>>: verschachtelte vec-elemente nicht unterstützt",
                        ));
                    }
                    let mut k: usize = 0;
                    while k <= nbox {
                        self.close_generic()?;
                        k += 1;
                    }
                    let enc: String = if !ivname.is_empty() {
                        ivname
                    } else if ielem == Ty::Str {
                        String::from("String")
                    } else {
                        Ty::name(ielem).to_string()
                    };
                    let bm: String = format!("Box:@vbox({enc})");
                    return Ok((vec![(Ty::I32, Some(bm))], Ty::Unit, String::new()));
                }
            }
            let mut k2: usize = 0;
            while k2 < nbox {
                self.skip_generic_args()?;
                k2 += 1;
            }
            let bm: String = format!("Box:{}", inner);
            return Ok((vec![(Ty::I32, Some(bm))], Ty::Unit, String::new()));
        }
        let mut custom: Option<String> = None;
        if let Some(t) = self.peek() {
            if let Tok::Ident(tn) = &t.tok {
                if tn == "String" {
                    custom = Some("String".to_string());
                } else if self.struct_names.contains(tn)
                    || self.enum_names.contains(tn)
                {
                    custom = Some(tn.clone());
                } else if parse_type_name(tn).is_none() && self.cur_tparams.contains(tn) {
                    custom = Some(tn.clone());
                }
            }
        }
        if let Some(cn) = custom {
            self.bump();
            return Ok((vec![(Ty::I32, Some(cn))], Ty::Unit, String::new()));
        }
        Ok((
            vec![(self.parse_ty()?, None)],
            Ty::Unit,
            String::new(),
        ))
    }

    fn parse_vec_elem(&mut self) -> Result<Ty, ParseError> {
        if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
            if n == "u8" {
                self.bump();
                return Ok(Ty::U8);
            }
        }
        let elem = self.parse_ty()?;
        if !Ty::is_num(elem) && elem != Ty::Bool && elem != Ty::Str {
            return Err(self.err_here(&format!(
                "vec-elem-typ '{}' nicht unterstützt (nur skalare)",
                Ty::name(elem)
            )));
        }
        Ok(elem)
    }

    fn parse_opt_tuple_elem(&mut self) -> Result<String, ParseError> {
        if self.eat_punct(Punct::Amp) {
            self.eat_kw(Kw::Mut);
        }
        if let Some(Tok::Ident(name)) = self.tok_at(self.pos) {
            if parse_type_name(&name).is_some() {
                self.bump();
                return Ok(name);
            }
            if self.enum_names.contains(&name) || self.struct_names.contains(&name) {
                self.bump();
                return Ok(format!("enum:{name}"));
            }
            if self.peek_punct(1) == Some(Punct::PathSep) {
                self.bump();
                let last = self.consume_path_segs(name)?;
                if self.enum_names.contains(&last) || self.struct_names.contains(&last) {
                    return Ok(format!("enum:{last}"));
                }
                if parse_type_name(&last).is_some() {
                    return Ok(last);
                }
                return Err(self.err_here(&format!(
                    "option-tuple-element-typ '{last}' unbekannt"
                )));
            }
        }
        Err(self.err_here("option-tuple-element-typ erwartet"))
    }

    fn parse_opt_payload(&mut self) -> Result<(Ty, String), ParseError> {
        if self.is_punct(Punct::Amp) {
            self.bump();
            self.eat_kw(Kw::Mut);
        }
        if self.is_punct(Punct::LParen) {
            self.bump();
            let mut parts: Vec<String> = Vec::new();
            if !self.is_punct(Punct::RParen) {
                loop {
                    parts.push(self.parse_opt_tuple_elem()?);
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    break;
                }
            }
            self.expect_punct(Punct::RParen, "')' im option-tuple")?;
            return Ok((Ty::I32, format!("@tup({})", parts.join(","))));
        }
        if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
            if vec_like_name(&n) && self.peek_punct(1) == Some(Punct::Lt) {
                self.bump();
                self.bump();
                let (elem, vname) = self.parse_vec_elem2()?;
                self.close_generic()?;
                let enc: String = if !vname.is_empty() {
                    format!("enum:{vname}")
                } else if elem == Ty::Str {
                    "String".to_string()
                } else {
                    Ty::name(elem).to_string()
                };
                return Ok((Ty::I32, format!("@optvec({enc})")));
            }
            if n == "Box" && self.peek_punct(1) == Some(Punct::Lt) {
                self.bump();
                self.bump();
                self.skip_type_name()?;
                self.close_generic()?;
                return Ok((Ty::I32, "Box".to_string()));
            }
            if self.peek_punct(1) == Some(Punct::Lt) {
                self.bump();
                self.bump();
                self.skip_generic_args()?;
                return Ok((Ty::I32, format!("<{n}>")));
            }
            if self.peek_punct(1) == Some(Punct::PathSep) {
                self.bump();
                let last = self.consume_path_segs(n.clone())?;
                if parse_type_name(&last).is_none()
                    && (self.enum_names.contains(&last) || self.struct_names.contains(&last))
                {
                    return Ok((Ty::I32, last));
                }
            } else {
                if parse_type_name(&n).is_none()
                    && (self.enum_names.contains(&n) || self.struct_names.contains(&n))
                {
                    self.bump();
                    return Ok((Ty::I32, n));
                }
                if parse_type_name(&n).is_none() && self.cur_tparams.contains(&n) {
                    self.bump();
                    return Ok((Ty::I32, n));
                }
            }
        }
        Ok((self.parse_ty()?, String::new()))
    }

    fn parse_closure(&mut self) -> Result<Expr, ParseError> {
        let mut params: Vec<String> = Vec::new();
        let mut tuple = false;
        if self.is_punct(Punct::LParen) {
            tuple = true;
            self.bump();
            if !self.is_punct(Punct::RParen) {
                loop {
                    while matches!(self.tok_at(self.pos), Some(Tok::Attr(_))) {
                        self.bump();
                    }
                    if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "_") {
                        self.bump();
                        params.push("_".to_string());
                    } else {
                        params.push(self.ident()?);
                    }
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    break;
                }
            }
            self.expect_punct(Punct::RParen, "')' im closure-tupel-muster")?;
            if self.eat_punct(Punct::Colon) {
                self.skip_type_name()?;
            }
        } else if !self.is_punct(Punct::Pipe) {
            loop {
                while matches!(self.tok_at(self.pos), Some(Tok::Attr(_))) {
                    self.bump();
                }
                if self.eat_punct(Punct::Amp) {
                    self.eat_kw(Kw::Mut);
                }
                let name = self.ident()?;
                if self.eat_punct(Punct::Colon) {
                    self.skip_type_name()?;
                }
                params.push(name);
                if self.eat_punct(Punct::Comma) {
                    continue;
                }
                break;
            }
        }
        self.expect_punct(Punct::Pipe, "'|' nach closure-parametern")?;
        let body = self.parse_closure_body()?;
        Ok(Expr::Closure {
            params,
            tuple,
            body: self.px(body),
        })
    }

    fn parse_closure_body(&mut self) -> Result<Expr, ParseError> {
        if self.is_punct(Punct::Arrow) {
            while self.more() && !self.is_punct(Punct::LBrace) {
                self.bump();
            }
        }
        if self.eat_punct(Punct::LBrace) {
            if self.eat_punct(Punct::RBrace) {
                return Ok(Expr::TupleLit { items: Vec::new() });
            }
            let mut stmts: Vec<Stmt> = Vec::new();
            while !self.is_punct(Punct::RBrace) {
                if !self.more() {
                    return Err(self.err_here("'}' nach closure-body"));
                }
                if self.is_punct(Punct::Semicolon) {
                    self.bump();
                    continue;
                }
                let st = self.parse_stmt(true)?;
                stmts.push(st);
            }
            self.expect_punct(Punct::RBrace, "'}' nach closure-body")?;
            if stmts.len() == 1 {
                let s0: Stmt = stmts[0].clone();
                if let Stmt::Tail { expr } = s0 {
                    return Ok(*expr);
                }
            }
            return Ok(Expr::Block { body: stmts });
        }
        self.parse_expr()
    }

    fn skip_ty_generics(&mut self) -> Result<(), ParseError> {
        if self.is_punct(Punct::Lt) {
            self.bump();
            self.skip_generic_args()?;
        }
        Ok(())
    }

    fn skip_type_name(&mut self) -> Result<(), ParseError> {
        if self.eat_punct(Punct::Amp) {
            self.eat_kw(Kw::Mut);
        }
        if self.is_punct(Punct::LParen) {
            self.skip_balanced_parens()?;
            return Ok(());
        }
        self.ident()?;
        while self.eat_punct(Punct::PathSep) {
            self.ident()?;
        }
        if self.is_punct(Punct::Lt) {
            self.bump();
            self.skip_generic_args()?;
        }
        Ok(())
    }

    fn skip_generic_args(&mut self) -> Result<(), ParseError> {
        let mut depth = 1i32;
        while depth > 0 {
            if !self.more() {
                return Err(self.err_here("erwartet '>' (skip_generic_args)"));
            }
            let tp: TokPos = self.toks[self.pos].clone();
            match tp.tok {
                Tok::Punct(Punct::Lt) => {
                    self.bump();
                    depth += 1;
                }
                Tok::Punct(Punct::Gt) => {
                    self.bump();
                    depth -= 1;
                }
                Tok::Punct(Punct::Shr) => {
                    if depth >= 2 {
                        self.bump();
                        depth -= 2;
                    } else {
                        self.toks[self.pos].tok = Tok::Punct(Punct::Gt);
                        depth -= 1;
                    }
                }
                _ => {
                    self.bump();
                }
            }
        }
        Ok(())
    }

    fn push_vvec_synth(&mut self, name: &str) {
        let mut i: usize = 0;
        while i < self.synth_structs.len() {
            let sd0: StructDecl = self.synth_structs[i].clone();
            if sd0.name == name {
                return;
            }
            i += 1;
        }
        self.synth_structs.push(StructDecl {
            derive_mask: 0,
            name: name.to_string(),
            tparams: Vec::new(),
            const_names: Vec::new(),
            field_arr: Vec::new(),
            fields: vec![
                (String::from("p"), Ty::I32),
                (String::from("l"), Ty::I32),
                (String::from("c"), Ty::I32),
            ],
            field_names: vec![
                String::from("p"),
                String::from("l"),
                String::from("c"),
            ],
            field_tys: vec![Ty::I32, Ty::I32, Ty::I32],
            field_custom: vec![None, None, None],
            field_custom_flat: vec![
                String::new(),
                String::new(),
                String::new(),
            ],
            field_vec: vec![Ty::Unit, Ty::Unit, Ty::Unit],
            field_vec_name: vec![
                String::new(),
                String::new(),
                String::new(),
            ],
            field_opt_elem: vec![Ty::Unit, Ty::Unit, Ty::Unit],
            field_opt_name: vec![
                String::new(),
                String::new(),
                String::new(),
            ],
        });
    }

    fn parse_vec_elem2(&mut self) -> Result<(Ty, String), ParseError> {
        if self.is_punct(Punct::LParen) {
            let start = self.pos;
            self.bump();
            let mut parts: Vec<String> = Vec::new();
            let mut ok = true;
            if !self.is_punct(Punct::RParen) {
                loop {
                    if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
                        if n == "Option" && self.peek_punct(1) == Some(Punct::Lt) {
                            self.bump();
                            self.bump();
                            let (oe, on) = self.parse_opt_payload()?;
                            self.close_generic()?;
                            let marker: String = if !on.is_empty() {
                                format!("__opt_{on}")
                            } else {
                                format!("__opt_{}", Ty::name(oe))
                            };
                            parts.push(marker);
                        } else if vec_like_name(&n) && self.peek_punct(1) == Some(Punct::Lt) {
                            self.bump();
                            self.bump();
                            let (ielem, ivname) = self.parse_vec_elem2()?;
                            self.close_generic()?;
                            let nm: String = if ivname.is_empty() {
                                Ty::name(ielem).to_string()
                            } else {
                                ivname
                            };
                            parts.push(format!("@vec({nm})"));
                        } else if self.peek_punct(1) == Some(Punct::Lt)
                            || self.peek_punct(1) == Some(Punct::PathSep)
                        {
                            ok = false;
                            break;
                        } else {
                            self.bump();
                            parts.push(if parse_type_name(&n).is_some() {
                                n
                            } else {
                                format!("enum:{n}")
                            });
                        }
                    } else {
                        ok = false;
                        break;
                    }
                    if self.eat_punct(Punct::Comma) {
                        if self.is_punct(Punct::RParen) {
                            break;
                        }
                        continue;
                    }
                    break;
                }
            }
            if ok && self.is_punct(Punct::RParen) {
                self.bump();
                return Ok((Ty::I32, format!("@vtup({})", parts.join(","))));
            }
            self.pos = start;
            self.skip_balanced_parens()?;
            return Ok((Ty::I32, "(tuple)".to_string()));
        }
        if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
            if n == "Option" && self.peek_punct(1) == Some(Punct::Lt) {
                let start = self.pos;
                self.bump();
                self.bump();
                let (oelem, oname) = self.parse_opt_payload()?;
                if oname.starts_with('@') {
                    self.close_generic()?;
                    return Ok((Ty::I32, oname));
                }
                if oname.is_empty()
                    && (Ty::is_num(oelem) || oelem == Ty::Bool || oelem == Ty::Str)
                {
                    self.close_generic()?;
                    return Ok((Ty::I32, format!("__opt_{}", Ty::name(oelem))));
                }
                if !oname.is_empty() && !oname.starts_with('@') {
                    if self.struct_names.contains(&oname) || self.enum_names.contains(&oname) {
                        let on0: String = oname.clone();
                        self.opt_vec_names.push(on0);
                    }
                    self.close_generic()?;
                    return Ok((Ty::I32, format!("__opt_{oname}")));
                }
                self.pos = start;
            }
            if n == "Vec" && self.peek_punct(1) == Some(Punct::Lt) {
                let start = self.pos;
                self.bump();
                self.bump();
                let (ielem, ivname) = self.parse_vec_elem2()?;
                if !ivname.starts_with("@vvec(") {
                    self.close_generic()?;
                    let nm: String = if ivname.is_empty() {
                        Ty::name(ielem).to_string()
                    } else {
                        ivname
                    };
                    let marker: String = format!("@vvec({nm})");
                    self.push_vvec_synth(&marker);
                    return Ok((Ty::I32, marker));
                }
                self.pos = start;
            }
            if n == "Box" && self.peek_punct(1) == Some(Punct::Lt) {
                let start = self.pos;
                self.bump();
                self.bump();
                let mut okb: bool = false;
                let mut be: Ty = Ty::I32;
                let mut bn: String = String::new();
                if let Some(Tok::Ident(in0)) = self.tok_at(self.pos) {
                    if in0 == "String" {
                        self.bump();
                        be = Ty::Str;
                        okb = true;
                    } else if let Some(s0) = parse_type_name(&in0) {
                        self.bump();
                        be = s0;
                        okb = true;
                    } else if in0 == "dyn" {
                        self.bump();
                        let mut trn0: String = self.ident()?;
                        while self.is_punct(Punct::PathSep) {
                            self.bump();
                            trn0 = self.ident()?;
                        }
                        self.parse_dyn_bindings(&trn0)?;
                        bn = format!("\u{1}dyn {}", trn0);
                        okb = true;
                    } else if in0 != "Option" && in0 != "Vec" && in0 != "Box" {
                        self.bump();
                        self.skip_ty_generics()?;
                        bn = in0;
                        okb = true;
                    }
                }
                if okb {
                    self.close_generic()?;
                    return Ok((be, bn));
                }
                self.pos = start;
                self.bump();
                self.bump();
                self.skip_generic_args()?;
                return Ok((Ty::I32, format!("<{n}>")));
            }
            if (n == "Option" || n == "Vec") && self.peek_punct(1) == Some(Punct::Lt)
            {
                self.bump();
                self.bump();
                self.skip_generic_args()?;
                return Ok((Ty::I32, format!("<{n}>")));
            }
        }
        if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
            if self.peek_punct(1) == Some(Punct::PathSep) {
                self.bump();
                let last = self.consume_path_segs(n)?;
                if let Some(s) = parse_type_name(&last) {
                    return Ok((s, String::new()));
                }
                self.skip_ty_generics()?;
                return Ok((Ty::I32, last));
            }
            if parse_type_name(&n).is_none()
                && (self.struct_names.contains(&n) || self.enum_names.contains(&n))
            {
                self.bump();
                return Ok((Ty::I32, n));
            }
            if parse_type_name(&n).is_none() {
                self.bump();
                self.skip_ty_generics()?;
                return Ok((Ty::I32, n));
            }
        }
        Ok((self.parse_vec_elem()?, String::new()))
    }

    fn peek_ident(&self) -> String {
        if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
            return n;
        }
        String::new()
    }

    fn peek_is_hm_start(&self) -> bool {
        let mut ok = false;
        if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
            if n == "HashMap" || n == "HashSet" || n == "BTreeMap" || n == "BTreeSet" {
                ok = self.peek_punct(1) == Some(Punct::Lt);
            } else if n == "std" || n == "collections" {
                ok = self.peek_punct(1) == Some(Punct::PathSep);
            }
        }
        ok
    }

    #[allow(unused_assignments)]
    fn parse_hm_tail(&mut self, ordered: bool) -> Result<String, ParseError> {
        let mut mapname: String = String::from("HashMap");
        if ordered {
            mapname = String::from("BTreeMap");
        }
        self.expect_punct(Punct::Lt, "'<'")?;
        let k: String = self.peek_ident();
        if k.is_empty() {
            return Err(self.err_here("map-key erwartet"));
        }
        let mut ktag: String = String::new();
        if k == "String" || k == "str" {
            ktag = String::new();
        } else if k == "i32" || k == "u32" || k == "usize" || k == "isize" {
            ktag = String::from("k32_");
        } else if k == "i64" || k == "u64" {
            ktag = String::from("k64_");
        } else if k == "bool" {
            ktag = String::from("kb_");
        } else {
            return Err(self.err_here("map-key nur 'String', i32/i64 oder bool"));
        }
        self.bump();
        let cmsg: String = format!("',' in {mapname}<K, V>");
        self.expect_punct(Punct::Comma, &cmsg)?;
        let v: String = self.peek_ident();
        if v.is_empty() {
            return Err(self.err_here("map-wert-typ erwartet"));
        }
        let vname = hm_value_name(&v);
        self.bump();
        let gmsg: String = format!("'>' in {mapname}<K, V>");
        self.expect_punct(Punct::Gt, &gmsg)?;
        let mut hn: String = format!("__hm_{ktag}{vname}");
        if ordered {
            hn = format!("__bt_{ktag}{vname}");
        }
        self.push_hm_entry(hn.clone());
        Ok(hn)
    }

    fn try_parse_hm(&mut self) -> Result<String, ParseError> {
        let start = self.pos;
        let first: String = self.peek_ident();
        if first.is_empty() {
            return Ok(String::new());
        }
        let name = if self.peek_punct(1) == Some(Punct::PathSep) {
            self.bump();
            self.consume_path_segs(first.clone())?
        } else {
            first.clone()
        };
        if name != "HashMap" && name != "BTreeMap" {
            self.pos = start;
            return Ok(String::new());
        }
        let qualified = self.peek_punct(0) == Some(Punct::Lt);
        if !qualified && self.peek_punct(1) != Some(Punct::Lt) {
            self.pos = start;
            return Ok(String::new());
        }
        if !qualified {
            self.bump();
        }
        self.parse_hm_tail(name == "BTreeMap")
    }

    fn push_hm_entry(&mut self, ename: String) {
        if self
            .synth_structs
            .iter()
            .any(|s| s.name == ename)
        {
            return;
        }
        self.synth_structs.push(StructDecl {
            derive_mask: 0,
            name: ename,
            tparams: Vec::new(),
            const_names: Vec::new(),
            field_arr: vec![String::new()],
            field_names: Vec::new(),
            field_tys: Vec::new(),
            fields: vec![("__k".to_string(), Ty::Str)],
            field_custom: vec![None],
            field_custom_flat: vec![String::new()],
            field_vec: vec![Ty::Unit],
            field_vec_name: vec![String::new()],
            field_opt_elem: vec![Ty::Unit],
            field_opt_name: vec![String::new()],
        });
    }

    #[allow(unused_assignments)]
    fn parse_hs_tail(&mut self, ordered: bool) -> Result<String, ParseError> {
        let mut setname: String = String::from("HashSet");
        if ordered {
            setname = String::from("BTreeSet");
        }
        self.expect_punct(Punct::Lt, "'<'")?;
        let k: String = self.peek_ident();
        if k.is_empty() {
            return Err(self.err_here("set-element erwartet"));
        }
        let mut ktag: String = String::new();
        let mut kty: Ty = Ty::Unit;
        if k == "String" || k == "str" {
            kty = Ty::Str;
        } else if k == "i32" || k == "u32" || k == "usize" || k == "isize" {
            ktag = String::from("i32");
            kty = Ty::I32;
        } else if k == "i64" || k == "u64" {
            ktag = String::from("i64");
            kty = Ty::I64;
        } else if k == "bool" {
            ktag = String::from("bool");
            kty = Ty::Bool;
        } else {
            return Err(self.err_here("set-element nur 'String', i32/i64 oder bool"));
        }
        self.bump();
        let gmsg: String = format!("'>' in {setname}<K>");
        self.expect_punct(Punct::Gt, &gmsg)?;
        let mut hn: String = String::from("__hs");
        if ordered {
            hn = String::from("__bs");
        }
        if !ktag.is_empty() {
            hn.push('_');
            hn.push_str(&ktag);
        }
        self.push_hs_entry(hn.clone(), kty);
        Ok(hn)
    }

    fn try_parse_hs(&mut self) -> Result<String, ParseError> {
        let start = self.pos;
        let first: String = self.peek_ident();
        if first.is_empty() {
            return Ok(String::new());
        }
        let name = if self.peek_punct(1) == Some(Punct::PathSep) {
            self.bump();
            self.consume_path_segs(first.clone())?
        } else {
            first.clone()
        };
        if name != "HashSet" && name != "BTreeSet" {
            self.pos = start;
            return Ok(String::new());
        }
        let qualified = self.peek_punct(0) == Some(Punct::Lt);
        if !qualified && self.peek_punct(1) != Some(Punct::Lt) {
            self.pos = start;
            return Ok(String::new());
        }
        if !qualified {
            self.bump();
        }
        self.parse_hs_tail(name == "BTreeSet")
    }

    fn push_hs_entry(&mut self, ename: String, kty: Ty) {
        if self
            .synth_structs
            .iter()
            .any(|s| s.name == ename)
        {
            return;
        }
        self.synth_structs.push(StructDecl {
            derive_mask: 0,
            name: ename,
            tparams: Vec::new(),
            const_names: Vec::new(),
            field_arr: vec![String::new()],
            field_names: Vec::new(),
            field_tys: Vec::new(),
            fields: vec![("__k".to_string(), kty)],
            field_custom: vec![None],
            field_custom_flat: vec![String::new()],
            field_vec: vec![Ty::Unit],
            field_vec_name: vec![String::new()],
            field_opt_elem: vec![Ty::Unit],
            field_opt_name: vec![String::new()],
        });
    }

    fn expand_hm_entries(&mut self, structs: &Vec<StructDecl>, enums: &Vec<EnumDecl>) {
        for i in 0..self.synth_structs.len() {
            let entry: StructDecl = self.synth_structs[i].clone();
            let name: String = entry.name.clone();
            let is_hm = name.starts_with("__hm_") || name.starts_with("__bt_");
            let nf: usize = entry.fields.len();
            if !is_hm || nf != 1 {
                continue;
            }
            let mut rest: String = name[5..].to_string();
            let mut kty: Ty = Ty::Str;
            if rest.starts_with("k32_") {
                kty = Ty::I32;
                rest = rest[4..].to_string();
            } else if rest.starts_with("k64_") {
                kty = Ty::I64;
                rest = rest[4..].to_string();
            } else if rest.starts_with("kb_") {
                kty = Ty::Bool;
                rest = rest[3..].to_string();
            }
            let vpart: String = rest;
            let mut fields: Vec<(String, Ty)> = Vec::new();
            let mut field_custom: Vec<Option<String>> = Vec::new();
            let mut field_vec: Vec<Ty> = Vec::new();
            let mut field_vec_name: Vec<String> = Vec::new();
            let mut field_opt_elem: Vec<Ty> = Vec::new();
            let mut field_opt_name: Vec<String> = Vec::new();
            fields.push(("__k".to_string(), kty));
            field_custom.push(None);
            field_vec.push(Ty::Unit);
            field_vec_name.push(String::new());
            field_opt_elem.push(Ty::Unit);
            field_opt_name.push(String::new());
            let mut resolved = false;
            let scalar = parse_type_name(&vpart);
            if let Some(t) = scalar {
                fields.push(("v".to_string(), t));
                field_custom.push(None);
                field_vec.push(Ty::Unit);
                field_vec_name.push(String::new());
                field_opt_elem.push(Ty::Unit);
                field_opt_name.push(String::new());
                resolved = true;
            } else {
                if vpart == "String" {
                    fields.push(("v".to_string(), Ty::Str));
                    field_custom.push(None);
                    field_vec.push(Ty::Unit);
                    field_vec_name.push(String::new());
                    field_opt_elem.push(Ty::Unit);
                    field_opt_name.push(String::new());
                    resolved = true;
                } else {
                    if let Some(si) = structs.iter().position(|s| s.name == vpart) {
                        let sd: StructDecl = structs[si].clone();
                        let fldc: Vec<(String, Ty)> = sd.fields.clone();
                        for f in fldc.iter() {
                            fields.push(f.clone());
                        }
                        let fcc: Vec<Option<String>> = sd.field_custom.clone();
                        for c in fcc.iter() {
                            field_custom.push(c.clone());
                        }
                        let fvc: Vec<Ty> = sd.field_vec.clone();
                        for fv in fvc.iter() {
                            field_vec.push(*fv);
                        }
                        let fvnc: Vec<String> = sd.field_vec_name.clone();
                        for fvn in fvnc.iter() {
                            field_vec_name.push(fvn.clone());
                        }
                        let foec: Vec<Ty> = sd.field_opt_elem.clone();
                        for foe in foec.iter() {
                            field_opt_elem.push(*foe);
                        }
                        let fonc: Vec<String> = sd.field_opt_name.clone();
                        for fon in fonc.iter() {
                            field_opt_name.push(fon.clone());
                        }
                        resolved = true;
                    } else {
                        if enums.iter().any(|e| e.name == vpart) {
                            fields.push(("v".to_string(), Ty::I32));
                            field_custom.push(Some(vpart.clone()));
                            field_vec.push(Ty::Unit);
                            field_vec_name.push(String::new());
                            field_opt_elem.push(Ty::Unit);
                            field_opt_name.push(String::new());
                            resolved = true;
                        }
                    }
                }
            }
            if !resolved {
                continue;
            }
            let mut farr1: Vec<String> = Vec::new();
            let mut fa1: usize = 0;
            while fa1 < fields.len() {
                farr1.push(String::new());
                fa1 += 1;
            }
            self.synth_structs[i] = StructDecl {
                derive_mask: 0,
                name: name.clone(),
                tparams: Vec::new(),
                const_names: Vec::new(),
                field_arr: farr1,
                field_names: Vec::new(),
                field_tys: Vec::new(),
                fields,
                field_custom_flat: custom_flat(&field_custom),
                field_custom,
                field_vec,
                field_vec_name,
                field_opt_elem,
                field_opt_name,
            };
        }
    }

    fn px(&mut self, e: Expr) -> u32 {
        self.exprs.push(e);
        (self.exprs.len() - 1) as u32
    }

    fn ast_of(&self, id: u32) -> Expr {
        let e: Expr = self.exprs[id as usize].clone();
        e
    }

    fn parse_ty(&mut self) -> Result<Ty, ParseError> {
        if self.is_punct(Punct::Amp) {
            self.bump();
            self.eat_kw(Kw::Mut);
        }
        let saved = self.pos;
        let t = self.bump();
        match &t.tok {
            Tok::Ident(name) => {
                let name = if self.is_punct(Punct::PathSep) {
                    self.consume_path_segs(name.clone())?
                } else {
                    name.clone()
                };
                if let Some(ty) = parse_type_name(&name) {
                    return Ok(ty);
                }
                return Err(ParseError {
                    msg: format!(
                        "unbekannter typ '{name}' (teilmenge: i32, i64, f32, f64, bool)"
                    ),
                    line: t.line,
                    col: t.col,
                });
            }
            Tok::Punct(Punct::LParen) => {
                self.expect_punct(Punct::RParen, "')'")?;
                Ok(Ty::Unit)
            }
            Tok::Punct(Punct::Not) => Err(ParseError {
                msg: String::from("never-typ '!' wird in der teilmenge nicht unterstützt (nur i32, i64, f32, f64, bool)"),
                line: t.line,
                col: t.col,
            }),
            _other => {
                self.pos = saved;
                Err(self.err_here("erwartet typ"))
            }
        }
    }

    fn is_known_const(&self, name: &str) -> bool {
        self.const_names.iter().any(|c| *c == *name)
    }

    fn arr_const_val(&self, name: &String) -> i64 {
        let want: String = format!("__const_val#{}", name);
        let mut i: usize = 0;
        while i < self.synth_structs.len() {
            let sd: StructDecl = self.synth_structs[i].clone();
            i += 1;
            if sd.name == want {
                if !sd.field_arr.is_empty() {
                    let vs: String = sd.field_arr[0].clone();
                    let b = vs.as_bytes();
                    let mut v: i64 = 0;
                    let mut k: usize = 0;
                    while k < b.len() {
                        if b[k] >= b'0' && b[k] <= b'9' {
                            v = v * 10 + (b[k] - b'0') as i64;
                        }
                        k += 1;
                    }
                    return v;
                }
            }
        }
        -1
    }

    fn arr_eval_full(&self, toks: &Vec<Tok>) -> i64 {
        let mut pos: usize = 0;
        self.arr_eval_expr(toks, &mut pos)
    }

    fn arr_eval_expr(&self, toks: &Vec<Tok>, pos: &mut usize) -> i64 {
        let mut acc: i64 = self.arr_eval_prod(toks, pos);
        loop {
            if *pos >= toks.len() {
                break;
            }
            let tp: Tok = toks[*pos].clone();
            if let Tok::Punct(Punct::Plus) = tp {
                *pos += 1;
                let r: i64 = self.arr_eval_prod(toks, pos);
                if acc < 0 || r < 0 {
                    acc = -1;
                } else {
                    acc = acc + r;
                }
            } else if let Tok::Punct(Punct::Minus) = tp {
                *pos += 1;
                let r: i64 = self.arr_eval_prod(toks, pos);
                if acc < 0 || r < 0 {
                    acc = -1;
                } else {
                    acc = acc - r;
                }
            } else {
                break;
            }
        }
        acc
    }

    fn arr_eval_prod(&self, toks: &Vec<Tok>, pos: &mut usize) -> i64 {
        let mut acc: i64 = self.arr_eval_atom(toks, pos);
        loop {
            if *pos >= toks.len() {
                break;
            }
            let tp: Tok = toks[*pos].clone();
            if let Tok::Punct(Punct::Star) = tp {
                *pos += 1;
                let r: i64 = self.arr_eval_atom(toks, pos);
                if acc < 0 || r < 0 {
                    acc = -1;
                } else {
                    acc = acc * r;
                }
            } else if let Tok::Punct(Punct::Slash) = tp {
                *pos += 1;
                let r: i64 = self.arr_eval_atom(toks, pos);
                if acc < 0 || r <= 0 {
                    acc = -2;
                } else {
                    acc = acc / r;
                }
            } else {
                break;
            }
        }
        acc
    }

    fn arr_eval_atom(&self, toks: &Vec<Tok>, pos: &mut usize) -> i64 {
        if *pos >= toks.len() {
            return -1;
        }
        let tp: Tok = toks[*pos].clone();
        match tp {
            Tok::Int(v, _) => {
                *pos += 1;
                v
            }
            Tok::Ident(nm) => {
                *pos += 1;
                self.arr_const_val(&nm)
            }
            Tok::Punct(Punct::LParen) => {
                *pos += 1;
                let v: i64 = self.arr_eval_expr(toks, pos);
                if *pos < toks.len() {
                    let tc: Tok = toks[*pos].clone();
                    if let Tok::Punct(Punct::RParen) = tc {
                        *pos += 1;
                    }
                }
                v
            }
            _ => -1i64,
        }
    }

    fn sym_num(&self, v: i64) -> ArrSym {
        ArrSym {
            a: 0,
            b: v,
            has: false,
            name: String::new(),
            name2: String::new(),
            bad: false,
        }
    }

    fn sym_bad(&self) -> ArrSym {
        ArrSym {
            a: 0,
            b: 0,
            has: false,
            name: String::new(),
            name2: String::new(),
            bad: true,
        }
    }

    fn sym_add(&self, x: ArrSym, y: ArrSym) -> ArrSym {
        if x.bad || y.bad {
            return self.sym_bad();
        }
        if !x.has && !y.has {
            return self.sym_num(x.b + y.b);
        }
        if x.has && !y.has {
            return ArrSym {
                a: x.a,
                b: x.b + y.b,
                has: true,
                name: x.name,
                name2: x.name2,
                bad: false,
            };
        }
        if !x.has && y.has {
            return ArrSym {
                a: y.a,
                b: x.b + y.b,
                has: true,
                name: y.name,
                name2: y.name2,
                bad: false,
            };
        }
        if x.name == y.name && x.name2 == y.name2 {
            return ArrSym {
                a: x.a + y.a,
                b: x.b + y.b,
                has: true,
                name: x.name,
                name2: x.name2,
                bad: false,
            };
        }
        self.sym_bad()
    }

    fn sym_mul(&self, x: ArrSym, y: ArrSym) -> ArrSym {
        if x.bad || y.bad {
            return self.sym_bad();
        }
        if !x.has && !y.has {
            return self.sym_num(x.b * y.b);
        }
        if x.has && !y.has {
            return ArrSym {
                a: x.a * y.b,
                b: x.b * y.b,
                has: true,
                name: x.name,
                name2: x.name2,
                bad: false,
            };
        }
        if !x.has && y.has {
            return ArrSym {
                a: y.a * x.b,
                b: y.b * x.b,
                has: true,
                name: y.name,
                name2: y.name2,
                bad: false,
            };
        }
        if x.b != 0 || y.b != 0 {
            return self.sym_bad();
        }
        if !x.name2.is_empty() || !y.name2.is_empty() {
            return self.sym_bad();
        }
        if x.name == y.name {
            return self.sym_bad();
        }
        ArrSym {
            a: x.a * y.a,
            b: 0,
            has: true,
            name: x.name,
            name2: y.name,
            bad: false,
        }
    }

    fn arr_eval_sym_full(&self, toks: &Vec<Tok>) -> ArrSym {
        let mut pos: usize = 0;
        self.arr_eval_sym_expr(toks, &mut pos)
    }

    fn arr_eval_sym_expr(&self, toks: &Vec<Tok>, pos: &mut usize) -> ArrSym {
        let mut acc: ArrSym = self.arr_eval_sym_prod(toks, pos);
        loop {
            if *pos >= toks.len() {
                break;
            }
            let tp: Tok = toks[*pos].clone();
            if let Tok::Punct(Punct::Plus) = tp {
                *pos += 1;
                let r: ArrSym = self.arr_eval_sym_prod(toks, pos);
                acc = self.sym_add(acc, r);
            } else if let Tok::Punct(Punct::Minus) = tp {
                *pos += 1;
                let r: ArrSym = self.arr_eval_sym_prod(toks, pos);
                let neg: ArrSym = self.sym_neg(r);
                acc = self.sym_add(acc, neg);
            } else {
                break;
            }
        }
        acc
    }

    fn sym_neg(&self, x: ArrSym) -> ArrSym {
        if x.bad {
            return x;
        }
        ArrSym {
            a: 0 - x.a,
            b: 0 - x.b,
            has: x.has,
            name: x.name,
            name2: x.name2,
            bad: false,
        }
    }

    fn sym_div(&self, x: ArrSym, y: ArrSym) -> ArrSym {
        if x.bad || y.bad || y.has || y.b == 0 {
            return self.sym_bad();
        }
        if !x.has {
            return self.sym_num(x.b / y.b);
        }
        if x.a % y.b != 0 || x.b % y.b != 0 {
            return self.sym_bad();
        }
        ArrSym {
            a: x.a / y.b,
            b: x.b / y.b,
            has: true,
            name: x.name,
            name2: x.name2,
            bad: false,
        }
    }

    fn arr_eval_sym_prod(&self, toks: &Vec<Tok>, pos: &mut usize) -> ArrSym {
        let mut acc: ArrSym = self.arr_eval_sym_atom(toks, pos);
        loop {
            if *pos >= toks.len() {
                break;
            }
            let tp: Tok = toks[*pos].clone();
            if let Tok::Punct(Punct::Star) = tp {
                *pos += 1;
                let r: ArrSym = self.arr_eval_sym_atom(toks, pos);
                acc = self.sym_mul(acc, r);
            } else if let Tok::Punct(Punct::Slash) = tp {
                *pos += 1;
                let r: ArrSym = self.arr_eval_sym_atom(toks, pos);
                acc = self.sym_div(acc, r);
            } else {
                break;
            }
        }
        acc
    }

    fn arr_eval_sym_atom(&self, toks: &Vec<Tok>, pos: &mut usize) -> ArrSym {
        if *pos >= toks.len() {
            return self.sym_bad();
        }
        let tp: Tok = toks[*pos].clone();
        match tp {
            Tok::Int(v, _) => {
                *pos += 1;
                return self.sym_num(v);
            }
            Tok::Ident(nm) => {
                *pos += 1;
                let kv: i64 = self.arr_const_val(&nm);
                if kv >= 0 {
                    return self.sym_num(kv);
                }
                if self.cur_tparams.contains(&nm) {
                    return ArrSym {
                        a: 1,
                        b: 0,
                        has: true,
                        name: nm,
                        name2: String::new(),
                        bad: false,
                    };
                }
                return self.sym_bad();
            }
            Tok::Punct(Punct::LParen) => {
                *pos += 1;
                let v: ArrSym = self.arr_eval_sym_expr(toks, pos);
                if *pos < toks.len() {
                    let tc: Tok = toks[*pos].clone();
                    if let Tok::Punct(Punct::RParen) = tc {
                        *pos += 1;
                    }
                }
                return v;
            }
            _ => {}
        }
        self.sym_bad()
    }

    fn parse_array_len_spec(
        &mut self,
        out_val: &mut i64,
        out_sym: &mut String,
    ) -> Result<(), ParseError> {
        let mut depth: i32 = 0;
        let mut used: bool = false;
        let mut out: Vec<Tok> = Vec::new();
        loop {
            if !self.more() {
                return Err(self.err_here("']' nach array-länge fehlt"));
            }
            if self.is_punct(Punct::RBracket) && depth == 0 {
                break;
            }
            let tp: TokPos = self.toks[self.pos].clone();
            if let Tok::Punct(Punct::Semicolon) = tp.tok {
                return Err(self.err_here("array-länge: ';' unerwartet"));
            }
            if let Tok::Punct(Punct::LParen) = tp.tok {
                depth += 1;
            }
            if let Tok::Punct(Punct::RParen) = tp.tok {
                if depth > 0 {
                    depth -= 1;
                }
            }
            if let Tok::Ident(tn) = &tp.tok {
                let mut ok: bool = self.is_known_const(tn.as_str());
                if self.cur_tparams.contains(tn) {
                    ok = true;
                }
                if !ok {
                    return Err(self.err_here(&format!(
                        "array-länge: unbekannter const-wert '{tn}'"
                    )));
                }
            }
            out.push(tp.tok);
            used = true;
            self.bump();
        }
        if !used {
            return Err(self.err_here("array-länge erwartet"));
        }
        let numv: i64 = self.arr_eval_full(&out);
        if numv == -2 {
            return Err(self.err_here("array-länge: division durch null"));
        }
        let sym: ArrSym = self.arr_eval_sym_full(&out);
        if sym.bad {
            *out_val = -1;
            *out_sym = String::new();
            return Ok(());
        }
        if sym.has {
            *out_val = -1;
            if sym.name2.is_empty() {
                *out_sym = format!("__alen#{}#{}#{}", sym.name, sym.a, sym.b);
            } else {
                *out_sym = format!("__alen2#{}#{}#{}#{}", sym.name, sym.name2, sym.a, sym.b);
            }
            return Ok(());
        }
        if sym.b < 0 {
            return Err(self.err_here("array-länge muss nicht negativ sein"));
        }
        *out_val = sym.b;
        *out_sym = String::new();
        Ok(())
    }

    fn parse_const_decl(
        &mut self,
        out: &mut Vec<ConstDecl>,
        muts: &mut Vec<StaticMutDecl>,
    ) -> Result<(), ParseError> {
        self.eat_kw(Kw::Pub);
        self.eat_kw(Kw::Const);
        self.eat_kw(Kw::Static);
        if self.is_kw(Kw::Mut) {
            self.bump();
            let mname: String = self.ident()?;
            self.expect_punct(Punct::Colon, "':' hinter static-name")?;
            let mty: Ty = self.parse_ty()?;
            if !Ty::is_num(mty) && mty != Ty::Bool {
                return Err(self.err_here(
                    "static mut nur für i32/i64/f32/f64/bool unterstützt",
                ));
            }
            self.expect_punct(Punct::Assign, "'=' hinter static-typ")?;
            let mexpr: Expr = self.parse_const_expr()?;
            self.expect_punct(Punct::Semicolon, "';' nach static-wert")?;
            muts.push(StaticMutDecl {
                name: mname,
                ty: mty,
                expr: mexpr,
            });
            return Ok(());
        }
        let name = self.ident()?;
        if !self.is_known_const(&name) {
            return Err(self.err_here(&format!("unbekanntes const '{name}'")));
        }
        self.expect_punct(Punct::Colon, "':' hinter const-name")?;
        if self.is_punct(Punct::LBracket) {
            self.bump();
            let ety: Ty = self.parse_ty()?;
            self.expect_punct(Punct::Semicolon, "';' in array-const-typ")?;
            let ltok: TokPos = self.bump();
            let mut alen: i64 = -1;
            if let Tok::Int(v, _) = ltok.tok {
                alen = v;
            }
            if alen < 0 {
                return Err(self.err_here("array-const-laenge muss eine nichtnegative zahl sein"));
            }
            self.expect_punct(Punct::RBracket, "']' nach array-const-typ")?;
            self.expect_punct(Punct::Assign, "'=' hinter array-const-typ")?;
            self.expect_punct(Punct::LBracket, "'[' fuer array-const-wert")?;
            let mut items: Vec<Expr> = Vec::new();
            if !self.is_punct(Punct::RBracket) {
                loop {
                    let it0: Expr = self.parse_const_expr()?;
                    items.push(it0);
                    if self.eat_punct(Punct::Comma) {
                        if self.is_punct(Punct::RBracket) {
                            break;
                        }
                        continue;
                    }
                    break;
                }
            }
            self.expect_punct(Punct::RBracket, "']' nach array-const-wert")?;
            self.expect_punct(Punct::Semicolon, "';' nach array-const-wert")?;
            if items.len() as i64 != alen {
                return Err(self.err_here(
                    "array-const: anzahl der elemente passt nicht zur laenge",
                ));
            }
            out.push(ConstDecl {
                name,
                ty: ety,
                expr: Expr::VecLit { items },
            });
            return Ok(());
        }
        if self.is_punct(Punct::Amp) {
            self.bump();
            let tn: String = self.ident()?;
            if tn != "str" && tn != "String" {
                return Err(self.err_here(
                    "string-const nur als '&str' unterstützt",
                ));
            }
            self.expect_punct(Punct::Assign, "'=' hinter string-const-typ")?;
            let tv: TokPos = self.bump();
            let mut sval: String = String::new();
            let mut have_str: bool = false;
            if let Tok::Str(sv) = tv.tok {
                sval = sv;
                have_str = true;
            }
            if !have_str {
                return Err(self.err_here(
                    "string-const nur mit string-literal initialisierbar",
                ));
            }
            self.expect_punct(Punct::Semicolon, "';' nach string-const")?;
            out.push(ConstDecl {
                name,
                ty: Ty::Str,
                expr: Expr::StrLit { value: sval },
            });
            return Ok(());
        }
        if let Some(Tok::Ident(sn0)) = self.tok_at(self.pos) {
            if self.struct_names.contains(&sn0) {
                self.bump();
                self.expect_punct(Punct::Assign, "'=' hinter struct-const-typ")?;
                let sexpr: Expr = self.parse_const_expr()?;
                self.expect_punct(Punct::Semicolon, "';' nach struct-const")?;
                out.push(ConstDecl {
                    name,
                    ty: Ty::Unit,
                    expr: sexpr,
                });
                return Ok(());
            }
        }
        let ty = self.parse_ty()?;
        self.expect_punct(Punct::Assign, "'=' hinter const-typ")?;
        let expr = self.parse_const_expr()?;
        self.expect_punct(Punct::Semicolon, "';' nach const-wert")?;
        out.push(ConstDecl { name, ty, expr });
        Ok(())
    }

    fn parse_const_op(&self) -> Option<(u8, BinOp)> {
        if let Some(t) = self.peek() {
            return op_level(&t.tok);
        }
        None
    }

    fn parse_const_expr(&mut self) -> Result<Expr, ParseError> {
        self.parse_const_climb(1)
    }

    fn parse_const_climb(&mut self, min: u8) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_const_unary()?;
        loop {
            let Some((lvl, op)) = self.parse_const_op() else {
                break;
            };
            if lvl < min {
                break;
            }
            self.bump();
            let rhs = self.parse_const_climb(lvl + 1)?;
            lhs = Expr::Binary {
                op,
                lhs: self.px(lhs),
                rhs: self.px(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_const_unary(&mut self) -> Result<Expr, ParseError> {
        if self.eat_punct(Punct::Minus) {
            let inner = self.parse_const_unary()?;
            return Ok(Expr::Unary {
                op: UnOp::Neg,
                expr: self.px(inner),
            });
        }
        if self.eat_punct(Punct::Not) {
            let inner = self.parse_const_unary()?;
            return Ok(Expr::Unary {
                op: UnOp::Not,
                expr: self.px(inner),
            });
        }
        self.parse_const_primary()
    }

    fn parse_const_primary(&mut self) -> Result<Expr, ParseError> {
        let t = self.bump();
        match &t.tok {
            Tok::Int(value, suffix) => Ok(Expr::IntLit {
                value: *value,
                suffix: suffix_ty(*suffix),
            }),
            Tok::Float(value, suffix) => Ok(Expr::FloatLit {
                value: *value,
                suffix: suffix_ty(*suffix),
            }),
            Tok::Str(value) => Ok(Expr::StrLit {
                value: value.clone(),
            }),
            Tok::Kw(Kw::True) => Ok(Expr::BoolLit(true)),
            Tok::Kw(Kw::False) => Ok(Expr::BoolLit(false)),
            Tok::Punct(Punct::LParen) => {
                let expr = self.parse_const_expr()?;
                self.expect_punct(Punct::RParen, "')'")?;
                Ok(expr)
            }
            Tok::Ident(name) => {
                if name == "vec" && self.is_punct(Punct::Not) {
                    self.bump();
                    if !self.is_punct(Punct::LBracket) {
                        return Err(self.err_here("vec!-const erwartet '['"));
                    }
                    self.bump();
                    let mut citems: Vec<Expr> = Vec::new();
                    if !self.is_punct(Punct::RBracket) {
                        loop {
                            let it0: Expr = self.parse_const_expr()?;
                            citems.push(it0);
                            if self.eat_punct(Punct::Comma) {
                                if self.is_punct(Punct::RBracket) {
                                    break;
                                }
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect_punct(Punct::RBracket, "']' nach vec!-const")?;
                    return Ok(Expr::VecLit { items: citems });
                }
                let mut segs0: Vec<String> = Vec::new();
                segs0.push(name.clone());
                while self.is_punct(Punct::PathSep) {
                    self.bump();
                    let s_next = self.ident()?;
                    segs0.push(s_next);
                }
                if segs0.len() == 2 {
                    let mut pc_num: i64 = 0;
                    let mut pc_fnum: f64 = 0.0;
                    let mut pc_ty: Ty = Ty::Unit;
                    let mut pc_isf: bool = false;
                    let mut pc_has: bool = false;
                    prim_const_lit(
                        &segs0[0], &segs0[1], &mut pc_num, &mut pc_fnum,
                        &mut pc_ty, &mut pc_isf, &mut pc_has,
                    );
                    if pc_has {
                        if pc_isf {
                            return Ok(Expr::FloatLit {
                                value: pc_fnum,
                                suffix: pc_ty,
                            });
                        }
                        return Ok(Expr::IntLit {
                            value: pc_num,
                            suffix: pc_ty,
                        });
                    }
                }
                if segs0.len() >= 2 {
                    let ek: String = segs0[segs0.len() - 2].clone();
                    let ev: String = segs0[segs0.len() - 1].clone();
                    if ek == "ErrorKind" {
                        let mut kv: i64 = 4;
                        if ev == "NotFound" {
                            kv = 0;
                        }
                        if ev == "PermissionDenied" {
                            kv = 1;
                        }
                        if ev == "AlreadyExists" {
                            kv = 2;
                        }
                        if ev == "InvalidInput" {
                            kv = 3;
                        }
                        if ev == "Unsupported" {
                            kv = 5;
                        }
                        return Ok(Expr::IntLit {
                            value: kv,
                            suffix: Ty::Unit,
                        });
                    }
                }
                if segs0.len() == 2 && self.enum_names.contains(&segs0[0]) {
                    let mut eargs: Vec<Expr> = Vec::new();
                    if self.is_punct(Punct::LParen) {
                        self.bump();
                        if !self.is_punct(Punct::RParen) {
                            loop {
                                eargs.push(self.parse_const_expr()?);
                                if self.eat_punct(Punct::Comma) {
                                    continue;
                                }
                                break;
                            }
                        }
                        self.expect_punct(Punct::RParen, "')' im enum-literal")?;
                    }
                    return Ok(Expr::EnumLit {
                        name: segs0[0].clone(),
                        variant: segs0[1].clone(),
                        args: eargs,
                    });
                }
                if segs0.len() == 1
                    && self.struct_names.contains(&segs0[0])
                    && self.is_punct(Punct::LBrace)
                {
                    self.bump();
                    let mut sfields: Vec<(String, u32)> = Vec::new();
                    loop {
                        if self.is_punct(Punct::RBrace) {
                            self.bump();
                            break;
                        }
                        let fname: String = self.ident()?;
                        self.expect_punct(Punct::Colon, "':' im struct-const-literal")?;
                        let fv: Expr = self.parse_const_expr()?;
                        let fid: u32 = self.px(fv);
                        sfields.push((fname, fid));
                        if self.eat_punct(Punct::Comma) {
                            continue;
                        }
                        self.expect_punct(Punct::RBrace, "',' oder '}' im struct-const-literal")?;
                        break;
                    }
                    return Ok(Expr::StructLit {
                        name: segs0[0].clone(),
                        fields: sfields,
                        base: crate::ast::NO_EXPR,
                    });
                }
                if segs0.len() == 2
                    && (segs0[0] == "Vec"
                        || segs0[0] == "VecDeque"
                        || segs0[0] == "LinkedList"
                        || segs0[0] == "BinaryHeap")
                    && segs0[1] == "new"
                    && self.is_punct(Punct::LParen)
                {
                    self.bump();
                    self.expect_punct(Punct::RParen, "')' nach Vec::new()")?;
                    let cap_e: Expr = Expr::IntLit {
                        value: 0,
                        suffix: Ty::Unit,
                    };
                    let cap_id: u32 = self.px(cap_e);
                    return Ok(Expr::VecNew {
                        elem: Ty::Unit,
                        name: String::new(),
                        cap: cap_id,
                    });
                }
                if segs0.len() == 2 {
                    let qc: String = format!("{}::{}", segs0[0], segs0[1]);
                    if self.is_known_const(&qc) {
                        return Ok(Expr::Var(qc));
                    }
                }
                let last = segs0[segs0.len() - 1].clone();
                if self.is_punct(Punct::LParen) {
                    self.bump();
                    let mut cargs: Vec<Expr> = Vec::new();
                    if !self.is_punct(Punct::RParen) {
                        loop {
                            cargs.push(self.parse_const_expr()?);
                            if self.eat_punct(Punct::Comma) {
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect_punct(Punct::RParen, "')' im const-aufruf")?;
                    return Ok(Expr::Call {
                        name: last,
                        args: cargs,
                    });
                }
                if !self.is_known_const(&last) {
                    return Err(self.err_here(&format!(
                        "unbekanntes const '{last}' (const-ref: '{name}::{last}')"
                    )));
                }
                Ok(Expr::Var(last))
            }
            _other => Err(self.err_at(
                self.pos.saturating_sub(1),
                "const-ausdrücke erlauben nur zahlen/operatoren/konstanten",
            )),
        }
    }

    fn parse_block(&mut self) -> Result<Vec<Stmt>, ParseError> {
        self.parse_block_tail(false)
    }

    fn parse_fn_body(&mut self) -> Result<Vec<Stmt>, ParseError> {
        self.parse_block_tail(true)
    }

    fn brace_block_is_tail(&self) -> bool {
        if !self.is_punct(Punct::LBrace) {
            return false;
        }
        let mut d: i32 = 0;
        let mut i: usize = self.pos;
        while i < self.toks.len() {
            let tp: TokPos = self.toks[i].clone();
            if tok_is_punct(&tp.tok, Punct::LBrace) {
                d += 1;
            }
            if tok_is_punct(&tp.tok, Punct::RBrace) {
                d -= 1;
                if d == 0 {
                    if i + 1 < self.toks.len() {
                        let nx: TokPos = self.toks[i + 1].clone();
                        if tok_is_punct(&nx.tok, Punct::RBrace) {
                            return true;
                        }
                        return tok_continues_block_expr(&nx.tok);
                    }
                    return false;
                }
            }
            i += 1;
        }
        false
    }

    fn parse_block_tail(&mut self, allow_tail: bool) -> Result<Vec<Stmt>, ParseError> {
        self.nest += 1;
        if self.nest > 64 {
            return Err(self.err_here(
                "verschachtelung zu tief (mehr als 64 ebenen)",
            ));
        }
        self.expect_punct(Punct::LBrace, "'{'")?;
        let mut block: Vec<Stmt> = Vec::new();
        loop {
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            if !self.more() {
                return Err(self.err_here("erwartet '}'"));
            }
            if self.is_punct(Punct::Semicolon) {
                self.bump();
                continue;
            }
            if self.is_punct(Punct::LBrace) {
                let mut is_tail_blk: bool = false;
                if allow_tail {
                    is_tail_blk = self.brace_block_is_tail();
                }
                if !is_tail_blk {
                    let inner = self.parse_block_tail(false)?;
                    block.push(Stmt::Expr {
                        expr: Box::new(Expr::Block { body: inner }),
                    });
                    continue;
                }
            }
            block.push(self.parse_stmt(allow_tail)?);
        }
        self.nest -= 1;
        Ok(block)
    }

    fn value_block_free(&self, i: &mut usize) -> bool {
        if *i >= self.toks.len() {
            return false;
        }
        let tp0: TokPos = self.toks[*i].clone();
        match tp0.tok {
            Tok::Punct(Punct::LBrace) => {}
            _ => return false,
        }
        let mut d = 0i32;
        loop {
            if *i >= self.toks.len() {
                return false;
            }
            let tp: TokPos = self.toks[*i].clone();
            match tp.tok {
                Tok::Punct(Punct::LBrace) => d += 1,
                Tok::Punct(Punct::RBrace) => {
                    d -= 1;
                    if d == 0 {
                        *i += 1;
                        return true;
                    }
                }
                Tok::Punct(Punct::Semicolon) => return false,
                _ => {}
            }
            *i += 1;
        }
    }

    fn value_arms_if_let_ahead(&self, start: usize) -> bool {
        if start >= self.toks.len() {
            return false;
        }
        let t0: TokPos = self.toks[start].clone();
        match t0.tok {
            Tok::Kw(Kw::If) => {}
            _ => return false,
        }
        let mut i = start + 1;
        let mut depth = 0i32;
        let mut saw_lbrace = false;
        while i < self.toks.len() {
            let tp: TokPos = self.toks[i].clone();
            match tp.tok {
                Tok::Punct(Punct::LParen) => depth += 1,
                Tok::Punct(Punct::RParen) => depth -= 1,
                Tok::Punct(Punct::LBrace) => {
                    if depth <= 0 {
                        saw_lbrace = true;
                        break;
                    }
                }
                _ => {}
            }
            i += 1;
        }
        if !saw_lbrace {
            return false;
        }
        if !self.value_block_free(&mut i) {
            return false;
        }
        if i >= self.toks.len() {
            return false;
        }
        let te: TokPos = self.toks[i].clone();
        match te.tok {
            Tok::Kw(Kw::Else) => {}
            _ => return false,
        }
        i += 1;
        if i >= self.toks.len() {
            return false;
        }
        let ti: TokPos = self.toks[i].clone();
        match ti.tok {
            Tok::Kw(Kw::If) => return self.value_arms_if_let_ahead(i),
            Tok::Punct(Punct::LBrace) => {}
            _ => return false,
        }
        self.value_block_free(&mut i)
    }

    fn chain_store_name(&mut self, e: &Expr) -> Option<String> {
        let ec: Expr = e.clone();
        if let Expr::MethodCall { var, method, args } = &ec {
            if method == "\u{1}drefadd" && args.len() == 1 && !var.is_empty() {
                let a0: Expr = args[0].clone();
                let oid: u32 = self.px(a0);
                return Some(format!("\u{1}dsadd:{}:{}", var, oid));
            }
        }
        None
    }

    fn parse_rhs_deref(&mut self) -> Result<Expr, ParseError> {
        let saved: bool = self.deref_ok;
        if self.is_punct(Punct::Star) {
            self.deref_ok = true;
        }
        let e: Expr = self.parse_expr()?;
        self.deref_ok = saved;
        Ok(e)
    }

    fn tuple_assign_ahead(&self) -> bool {
        if !self.is_punct(Punct::LParen) {
            return false;
        }
        let mut i: usize = self.pos;
        let mut depth: i32 = 0;
        let mut saw_comma: bool = false;
        let mut closed: bool = false;
        while i < self.toks.len() {
            let mut handled: bool = false;
            if matches!(self.tok_at(i), Some(Tok::Punct(Punct::LParen))) {
                depth += 1;
                i += 1;
                handled = true;
            }
            if !handled {
                if matches!(self.tok_at(i), Some(Tok::Punct(Punct::RParen))) {
                    depth -= 1;
                    i += 1;
                    handled = true;
                    if depth == 0 {
                        closed = true;
                        break;
                    }
                }
            }
            if !handled {
                if depth == 1 && matches!(self.tok_at(i), Some(Tok::Punct(Punct::Comma))) {
                    saw_comma = true;
                }
            }
            i += 1;
        }
        if !closed || !saw_comma {
            return false;
        }
        matches!(self.tok_at(i), Some(Tok::Punct(Punct::Assign)))
    }

    fn parse_tuple_assign_stmt(&mut self) -> Result<Stmt, ParseError> {
        self.expect_punct(Punct::LParen, "'(' im tuple-ziel")?;
        let mut names: Vec<String> = Vec::new();
        loop {
            if self.is_punct(Punct::RParen) {
                break;
            }
            let nm: String = self.ident()?;
            let mut segs: Vec<String> = Vec::new();
            let mut more_seg: bool = true;
            while more_seg {
                if self.is_punct(Punct::Dot) {
                    self.bump();
                    let field: String = self.ident()?;
                    let mut sg: String = String::from("f:");
                    sg.push_str(&field);
                    segs.push(sg);
                } else if self.is_punct(Punct::LBracket) {
                    self.bump();
                    let idx0: Expr = self.parse_expr()?;
                    let idx: u32 = self.px(idx0);
                    self.expect_punct(Punct::RBracket, "']' im tuple-ziel")?;
                    let mut sg: String = String::from("i:");
                    sg.push_str(&format!("{}", idx));
                    segs.push(sg);
                } else {
                    more_seg = false;
                }
            }
            if segs.is_empty() {
                names.push(nm);
            } else {
                let mut enc: String = String::from("\u{1}tp:");
                enc.push_str(&nm);
                let mut si: usize = 0;
                while si < segs.len() {
                    enc.push('\u{2}');
                    let sg: String = segs[si].clone();
                    enc.push_str(&sg);
                    si += 1;
                }
                names.push(enc);
            }
            if self.eat_punct(Punct::Comma) {
                if self.is_punct(Punct::RParen) {
                    break;
                }
                continue;
            }
            break;
        }
        self.expect_punct(Punct::RParen, "')' im tuple-ziel")?;
        self.expect_punct(Punct::Assign, "'=' nach tuple-ziel")?;
        let value: Expr = self.parse_rhs_deref()?;
        self.expect_punct(Punct::Semicolon, "';' nach tuple-zuweisung")?;
        Ok(Stmt::AssignTuple {
            names,
            value: Box::new(value),
        })
    }

    fn parse_stmt(&mut self, allow_tail: bool) -> Result<Stmt, ParseError> {
        let mut keep_stmt: bool = true;
        while matches!(self.tok_at(self.pos), Some(Tok::Attr(_))) {
            let tpos0: TokPos = self.toks[self.pos].clone();
            if let Tok::Attr(at0) = tpos0.tok {
                if at0.starts_with("cfg(") && !cfg_item_keep_f(at0.clone(), &self.features) {
                    keep_stmt = false;
                }
                if at0.starts_with("cfg_attr(") {
                    let mut cattr: String = String::new();
                    let ck: bool = cfg_attr_keep(&at0, &self.features, &mut cattr);
                    if ck
                        && cattr.starts_with("cfg(")
                        && !cfg_item_keep_f(cattr.clone(), &self.features)
                    {
                        keep_stmt = false;
                    }
                }
            }
            self.bump();
        }
        if !keep_stmt {
            if self.is_punct(Punct::LBrace) {
                self.bump();
                self.skip_balanced_braces()?;
            } else {
                let _drop_st: Stmt = self.parse_stmt(allow_tail)?;
            }
            return Ok(Stmt::Expr {
                expr: Box::new(Expr::IntLit {
                    value: 0,
                    suffix: Ty::Unit,
                }),
            });
        }
        let mut is_tail_blk_here: bool = false;
        if self.is_punct(Punct::LBrace) {
            if allow_tail {
                is_tail_blk_here = self.brace_block_is_tail();
            }
        }
        if self.is_punct(Punct::LBrace) && !is_tail_blk_here {
            let inner = self.parse_block_tail(false)?;
            let ifx: Expr = Expr::If {
                cond: self.px(Expr::BoolLit(true)),
                then_block: inner,
                else_block: Vec::new(),
                else_has: false,
            };
            return Ok(Stmt::Expr { expr: Box::new(ifx) });
        }
        if self.is_kw(Kw::Use) {
            self.skip_use()?;
            return Ok(Stmt::Expr {
                expr: Box::new(Expr::IntLit {
                    value: 0,
                    suffix: Ty::Unit,
                }),
            });
        }
        if self.is_kw(Kw::If) && self.peek_kw(1) == Some(Kw::Let) {
            let is_some_pat = matches!(
                self.tok_at(self.pos + 2),
                Some(Tok::Ident(n)) if n == "Some"
            );
            let mut scr_call = false;
            if is_some_pat {
                let mut di = self.pos + 2;
                let mut depth = 0i32;
                while di < self.toks.len() {
                    let tp: TokPos = self.toks[di].clone();
                    match tp.tok {
                        Tok::Punct(Punct::LParen) => depth += 1,
                        Tok::Punct(Punct::RParen) => depth -= 1,
                        Tok::Punct(Punct::Assign) => {
                            if depth <= 0 {
                                if matches!(self.tok_at(di + 1), Some(Tok::Ident(_)))
                                    && matches!(self.tok_at(di + 2), Some(Tok::Punct(Punct::LParen)))
                                {
                                    scr_call = true;
                                }
                                break;
                            }
                        }
                        _ => {}
                    }
                    di += 1;
                }
            }
            if allow_tail
                && is_some_pat
                && scr_call
                && self.value_arms_if_let_ahead(self.pos)
            {
                self.bump();
                let e = self.parse_if_let_expr()?;
                return Ok(Stmt::Tail { expr: Box::new(e) });
            }
            return self.parse_if_let();
        }
        if self.is_kw(Kw::While) && self.peek_kw(1) == Some(Kw::Let) {
            return self.parse_while_let();
        }
        if self.eat_kw(Kw::Let) {
            let mutable = self.eat_kw(Kw::Mut);
            if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Some") {
                self.bump();
                self.expect_punct(Punct::LParen, "'(' nach Some")?;
                let mut names: Vec<String> = Vec::new();
                let tuple = self.is_punct(Punct::LParen);
                if tuple {
                    self.bump();
                    if !self.is_punct(Punct::RParen) {
                        loop {
                            names.push(self.parse_bind_ident()?);
                            if self.eat_punct(Punct::Comma) {
                                if self.is_punct(Punct::RParen) {
                                    break;
                                }
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect_punct(Punct::RParen, "')' nach tuple-muster")?;
                } else {
                    names.push(self.parse_bind_ident()?);
                }
                self.expect_punct(Punct::RParen, "')' nach Some")?;
                self.expect_punct(Punct::Assign, "'=' im let-else")?;
                let init0 = self.parse_expr()?;
                let init = self.deref_marker_unwrap(init0);
                self.expect_kw(Kw::Else, "'else' im let-else")?;
                let else_body = self.parse_block()?;
                self.expect_punct(Punct::Semicolon, "';' nach let-else")?;
                return Ok(Stmt::LetElse {
                    names,
                    tuple,
                    init: Box::new(init),
                    else_body,
                });
            }
            if self.is_punct(Punct::LParen) {
                self.bump();
                let mut names: Vec<String> = Vec::new();
                let mut any_mut = mutable;
                if !self.is_punct(Punct::RParen) {
                    loop {
                        if self.eat_kw(Kw::Mut) {
                            any_mut = true;
                        }
                        if self.is_punct(Punct::LParen)
                            && self.peek_punct(1) == Some(Punct::RParen)
                        {
                            self.bump();
                            self.bump();
                            names.push(String::from("_"));
                        } else {
                            names.push(self.ident()?);
                        }
                        if self.eat_punct(Punct::Comma) {
                            if self.is_punct(Punct::RParen) {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect_punct(Punct::RParen, "')'")?;
                let ann_s: String = self.parse_tuple_let_ann()?;
                let mut ty_ann: Option<String> = None;
                if !ann_s.is_empty() {
                    ty_ann = Some(ann_s);
                }
                self.expect_punct(Punct::Assign, "'=' nach tuple-muster")?;
                let init0 = self.parse_expr()?;
                let init = self.deref_marker_unwrap(init0);
                self.expect_punct(Punct::Semicolon, "';' nach let")?;
                return Ok(Stmt::LetTuple {
                    names,
                    mutable: any_mut,
                    init: Box::new(init),
                    ty_ann,
                });
            }
            let name = self.ident()?;
            if name == "_" && self.is_punct(Punct::Assign) {
                self.bump();
                let w0: Expr = self.parse_expr()?;
                self.expect_punct(Punct::Semicolon, "';' nach let")?;
                let mut is_wd: bool = false;
                if let Expr::MethodCall { method, .. } = &w0 {
                    if parser_is_discard_method(method) {
                        is_wd = true;
                    }
                }
                if let Expr::FieldMethodCall { method, .. } = &w0 {
                    if parser_is_discard_method(method) {
                        is_wd = true;
                    }
                }
                if is_wd {
                    return Ok(Stmt::Expr { expr: Box::new(w0) });
                }
                return Ok(Stmt::Let {
                    name,
                    mutable,
                    ty: None,
                    ty_name: None,
                    vec_elem: None,
                    vec_name: String::new(),
                    opt_elem: None,
                    opt_name: String::new(),
                    init: Box::new(w0),
                    init_has: true,
                });
            }
            let mut ty: Option<Ty> = None;
            let mut ty_name: Option<String> = None;
            let mut vec_elem: Option<Ty> = None;
            let mut vec_name: String = String::new();
            let mut opt_elem: Option<Ty> = None;
            let mut opt_name: String = String::new();
            let mut arr_len_ann: i64 = -1;
            let mut arr_len_sym: String = String::new();
            if self.eat_punct(Punct::Colon) {
                let mut fnp_done: bool = false;
                let mut fsig0: String = String::new();
                if self.try_parse_fnptr_ty(&mut fsig0)? {
                    ty = Some(Ty::I32);
                    ty_name = Some(format!("\u{1}fnptr:{}:{}", fsig0, name));
                    fnp_done = true;
                }
                if !fnp_done {
                if self.is_punct(Punct::Amp) {
                    self.bump();
                    self.eat_kw(Kw::Mut);
                }
                if self.is_punct(Punct::Star) {
                    self.bump();
                    self.eat_kw(Kw::Const);
                    self.eat_kw(Kw::Mut);
                    let mut arr_pointee: bool = false;
                    if self.is_punct(Punct::LBracket) {
                        self.bump();
                        arr_pointee = true;
                    }
                    let en0: String = self.ident()?;
                    if arr_pointee {
                        if self.eat_punct(Punct::Semicolon) {
                            let mut dlen: i64 = -1;
                            let mut dsym: String = String::new();
                            self.parse_array_len_spec(&mut dlen, &mut dsym)?;
                        }
                        self.expect_punct(Punct::RBracket, "']' im rohzeiger-array-typ")?;
                    }
                    let mut en: String = en0;
                    while self.is_punct(Punct::PathSep) {
                        self.bump();
                        en = self.ident()?;
                    }
                    if en == "Box" && self.peek_punct(0) == Some(Punct::Lt) {
                        self.bump();
                        let _ib: String = self.ident()?;
                        self.expect_punct(Punct::Gt, "'>' nach Box")?;
                        en = String::from("i32");
                    }
                    let et0: Option<Ty> = parse_type_name(&en);
                    let mut etv: Ty = Ty::Unit;
                    if let Some(x0) = et0 {
                        etv = x0;
                    }
                    if etv == Ty::Unit {
                        ty = Some(Ty::I32);
                        ty_name = Some(format!("\u{1}ptrn:{}:{}", en, name));
                    } else {
                        if etv != Ty::I32
                            && etv != Ty::I64
                            && etv != Ty::F32
                            && etv != Ty::F64
                            && etv != Ty::Bool
                        {
                            return Err(self.err_here(
                                "rohzeiger nur auf skalar (i32/i64/f32/f64/bool)",
                            ));
                        }
                        ty = Some(Ty::I32);
                        ty_name = Some(format!("\u{1}ptr:{}:{}", Ty::name(etv), name));
                    }
                } else if self.is_punct(Punct::LParen) {
                    let tn1: String = self.parse_tuple_type_struct()?;
                    ty_name = Some(tn1);
                } else if self.is_punct(Punct::LBracket) {
                    self.bump();
                    let mut fsig_a: String = String::new();
                    if self.try_parse_fnptr_ty(&mut fsig_a)? {
                        if self.eat_punct(Punct::Semicolon) {
                            self.parse_array_len_spec(&mut arr_len_ann, &mut arr_len_sym)?;
                        }
                        self.expect_punct(Punct::RBracket, "']' im array-typ")?;
                        vec_elem = Some(Ty::I32);
                        vec_name = format!("\u{1}fnptv:{}", fsig_a);
                        if !arr_len_sym.is_empty() {
                            opt_name = arr_len_sym.clone();
                        } else if arr_len_ann >= 0 {
                            opt_name = format!("{}", arr_len_ann);
                        }
                    } else {
                    let etn: String = self.ident()?;
                    let mut elem_ty: Ty = Ty::Unit;
                    let mut elem_ok: bool = false;
                    let mut elem_named: String = String::new();
                    if etn == "u8" {
                        elem_ty = Ty::U8;
                        elem_ok = true;
                    } else if let Some(et) = parse_type_name(&etn) {
                        elem_ty = et;
                        elem_ok = true;
                    } else {
                        elem_named = etn.clone();
                    }
                    if !elem_ok && elem_named.is_empty() {
                        return Err(self.err_here(
                            "array-element-typ nicht unterstützt (nur skalar)",
                        ));
                    }
                    if elem_ok
                        && !Ty::is_num(elem_ty)
                        && elem_ty != Ty::Bool
                        && elem_ty != Ty::U8
                    {
                        return Err(self.err_here(
                            "array-element-typ nicht unterstützt (nur skalar)",
                        ));
                    }
                    if self.eat_punct(Punct::Semicolon) {
                        self.parse_array_len_spec(&mut arr_len_ann, &mut arr_len_sym)?;
                    }
                    self.expect_punct(Punct::RBracket, "']' im array-typ")?;
                    vec_elem = Some(elem_ty);
                    if !arr_len_sym.is_empty() {
                        opt_name = arr_len_sym.clone();
                    } else if arr_len_ann >= 0 {
                        opt_name = format!("{}", arr_len_ann);
                    }
                    vec_name = elem_named;
                    }
                } else if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "dyn") {
                    self.bump();
                    let trn: String = self.ident()?;
                    self.parse_dyn_bindings(&trn)?;
                    ty_name = Some(format!("\u{1}dyn {}", trn));
                } else {
                    let mut t: String = self.ident()?;
                    while self.is_punct(Punct::PathSep) {
                        self.bump();
                        t = self.ident()?;
                    }
                    if vec_like_name(&t) && self.peek_punct(0) == Some(Punct::Lt) {
                        self.expect_punct(Punct::Lt, "'<'")?;
                        let (elem, vname) = self.parse_vec_elem2()?;
                        self.expect_punct(Punct::Gt, "'>'")?;
                        vec_elem = Some(elem);
                        vec_name = vname;
                        if t == "BinaryHeap" {
                            vec_name = "__heap".to_string();
                        }
                    } else if t == "HashMap" && self.peek_punct(0) == Some(Punct::Lt) {
                        let hn = self.parse_hm_tail(false)?;
                        vec_elem = Some(Ty::I32);
                        vec_name = hn;
                    } else if t == "HashSet" && self.peek_punct(0) == Some(Punct::Lt) {
                        let hn = self.parse_hs_tail(false)?;
                        vec_elem = Some(Ty::I32);
                        vec_name = hn;
                    } else if t == "BTreeMap" && self.peek_punct(0) == Some(Punct::Lt) {
                        let hn = self.parse_hm_tail(true)?;
                        vec_elem = Some(Ty::I32);
                        vec_name = hn;
                    } else if t == "BTreeSet" && self.peek_punct(0) == Some(Punct::Lt) {
                        let hn = self.parse_hs_tail(true)?;
                        vec_elem = Some(Ty::I32);
                        vec_name = hn;
                    } else if t == "Cow" && self.peek_punct(0) == Some(Punct::Lt) {
                        self.expect_punct(Punct::Lt, "'<'")?;
                        if self.is_punct(Punct::Comma) {
                            self.bump();
                        }
                        if self.is_punct(Punct::LBracket) {
                            self.bump();
                            let (se, svn) = self.parse_vec_elem2()?;
                            self.expect_punct(Punct::RBracket, "']' im Cow-slice")?;
                            self.expect_punct(Punct::Gt, "'>'")?;
                            vec_elem = Some(se);
                            vec_name = svn;
                        } else {
                            let iname: String = self.ident()?;
                            if iname != "str" && iname != "String" {
                                return Err(self.err_here(
                                    "Cow nur für str/String/[T] unterstützt",
                                ));
                            }
                            self.expect_punct(Punct::Gt, "'>'")?;
                            ty = Some(Ty::Str);
                        }
                    } else if (t == "Cell" || t == "RefCell" || t == "Rc" || t == "Arc") && self.peek_punct(0) == Some(Punct::Lt) {
                        self.expect_punct(Punct::Lt, "'<'")?;
                        let iname: String = self.ident()?;
                        let mut it: Option<Ty> = parse_type_name(&iname);
                        if iname == "String" || iname == "str" {
                            it = Some(Ty::Str);
                        }
                        let mut itv: Ty = Ty::Unit;
                        let mut have_it: bool = false;
                        if let Some(x) = it {
                            itv = x;
                            have_it = true;
                        }
                        if !have_it {
                            return Err(self.err_here(
                                "Rc/Arc/Cell/RefCell nur für skalar/String (kein sharing)",
                            ));
                        }
                        self.expect_punct(Punct::Gt, "'>'")?;
                        ty = Some(itv);
                        if t == "Rc" || t == "Arc" {
                            ty_name = Some(String::from("\u{1}rc"));
                        }
                    } else if t == "MaybeUninit" && self.peek_punct(0) == Some(Punct::Lt) {
                        self.expect_punct(Punct::Lt, "'<'")?;
                        let iname: String = self.ident()?;
                        let it: Option<Ty> = parse_type_name(&iname);
                        let mut itv: Ty = Ty::Unit;
                        let mut have_it: bool = false;
                        if let Some(x) = it {
                            itv = x;
                            have_it = true;
                        }
                        if !have_it || itv == Ty::Str || itv == Ty::Unit {
                            return Err(self.err_here(
                                "MaybeUninit nur für skalare typen (i32/i64/f32/f64/bool)",
                            ));
                        }
                        self.expect_punct(Punct::Gt, "'>'")?;
                        ty = Some(itv);
                    } else if t == "ManuallyDrop" && self.peek_punct(0) == Some(Punct::Lt) {
                        self.expect_punct(Punct::Lt, "'<'")?;
                        let iname: String = self.ident()?;
                        self.expect_punct(Punct::Gt, "'>'")?;
                        let it3: Option<Ty> = parse_type_name(&iname);
                        let mut have_it3: bool = false;
                        if let Some(x3) = it3 {
                            ty = Some(x3);
                            have_it3 = true;
                        }
                        if !have_it3 {
                            if iname == "String" || iname == "str" {
                                ty = Some(Ty::Str);
                            } else if self.struct_names.contains(&iname)
                                || self.enum_names.contains(&iname)
                            {
                                ty_name = Some(iname);
                            } else {
                                return Err(self.err_here(
                                    "ManuallyDrop nur für skalar/String/struct/enum",
                                ));
                            }
                        }
                    } else if t == "Box" && self.peek_punct(0) == Some(Punct::Lt) {
                        self.bump();
                        if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Box")
                            && self.peek_punct(1) == Some(Punct::Lt)
                        {
                            self.bump();
                            self.bump();
                            let in2: String = self.ident()?;
                            let mut it2: Ty = Ty::Unit;
                            if let Some(x2) = parse_type_name(&in2) {
                                it2 = x2;
                            }
                            self.close_generic()?;
                            self.close_generic()?;
                            if it2 == Ty::Unit && self.struct_names.contains(&in2) {
                                ty = None;
                                ty_name = Some(format!("\u{1}boxs2:{}:{}", in2, name));
                            } else {
                                if it2 != Ty::I32
                                    && it2 != Ty::I64
                                    && it2 != Ty::F32
                                    && it2 != Ty::F64
                                    && it2 != Ty::Bool
                                {
                                    return Err(self.err_here(
                                        "Box<Box<T>> nur fuer skalar/struct (i32/i64/f32/f64/bool)",
                                    ));
                                }
                                ty = Some(Ty::I32);
                                ty_name = Some(format!("\u{1}box2:{}:{}", Ty::name(it2), name));
                            }
                        } else if self.is_punct(Punct::LBracket) {
                        self.bump();
                        let ben: String = self.ident()?;
                        let mut bet: Ty = Ty::Unit;
                        if let Some(xb) = parse_type_name(&ben) {
                            bet = xb;
                        }
                        if !Ty::is_num(bet) && bet != Ty::Bool {
                            return Err(self.err_here(
                                "Box<[T; N]> nur fuer skalar (i32/i64/f32/f64/bool)",
                            ));
                        }
                        let mut blen: i64 = -1;
                        let mut bsym: String = String::new();
                        if self.eat_punct(Punct::Semicolon) {
                            self.parse_array_len_spec(&mut blen, &mut bsym)?;
                        }
                        self.expect_punct(Punct::RBracket, "']' im Box-array-typ")?;
                        self.close_generic()?;
                        if blen < 0 {
                            return Err(self.err_here(
                                "Box<[T; N]>: literale array-laenge noetig",
                            ));
                        }
                        ty = Some(Ty::I32);
                        ty_name = Some(format!(
                            "\u{1}boxarr:{}:{}:{}",
                            Ty::name(bet),
                            blen,
                            name
                        ));
                        } else {
                        let iname: String = self.ident()?;
                        let mut itv: Ty = Ty::Unit;
                        if let Some(x0) = parse_type_name(&iname) {
                            itv = x0;
                        }
                        if iname == "dyn" {
                            let mut trn: String = self.ident()?;
                            while self.is_punct(Punct::PathSep) {
                                self.bump();
                                trn = self.ident()?;
                            }
                            self.parse_dyn_bindings(&trn)?;
                            self.expect_punct(Punct::Gt, "'>' nach Box<dyn ...>")?;
                            ty = None;
                            ty_name = Some(format!("\u{1}dyn {}", trn));
                        } else if itv == Ty::Unit && self.struct_names.contains(&iname) {
                            self.expect_punct(Punct::Gt, "'>' nach Box")?;
                            ty = None;
                            ty_name = Some(format!("\u{1}boxs:{}:{}", iname, name));
                        } else {
                            if itv != Ty::I32
                                && itv != Ty::I64
                                && itv != Ty::F32
                                && itv != Ty::F64
                                && itv != Ty::Bool
                            {
                                return Err(self.err_here(
                                    "Box-lokale nur fuer skalar/struct (i32/i64/f32/f64/bool)",
                                ));
                            }
                            self.expect_punct(Punct::Gt, "'>' nach Box")?;
                            ty = Some(Ty::I32);
                            ty_name = Some(format!("\u{1}box:{}:{}", Ty::name(itv), name));
                        }
                        }
                    } else if t == "Option" && self.peek_punct(0) == Some(Punct::Lt) {
                        self.expect_punct(Punct::Lt, "'<'")?;
                        let (elem, oname) = self.parse_opt_payload()?;
                        self.expect_punct(Punct::Gt, "'>'")?;
                        if oname.is_empty()
                            && !Ty::is_num(elem)
                            && elem != Ty::Bool
                            && elem != Ty::Str
                        {
                            return Err(self.err_here(
                                "option-elem-typ nicht unterstützt (nur skalar/String/enum)",
                            ));
                        }
                        opt_elem = Some(elem);
                        opt_name = oname;
                    } else if t == "Result" && self.peek_punct(0) == Some(Punct::Lt) {
                        self.expect_punct(Punct::Lt, "'<'")?;
                        let mut ok_nm: String = String::new();
                        if self.is_punct(Punct::LParen) && self.peek_punct(1) == Some(Punct::RParen) {
                            self.bump();
                            self.bump();
                            ok_nm = String::from("()");
                        } else {
                        let n1: String = self.ident()?;
                        if n1 == "String" {
                            ok_nm = String::from("String");
                        } else if let Some(x) = parse_type_name(&n1) {
                            if Ty::is_num(x) || x == Ty::Bool {
                                ok_nm = Ty::name(x).to_string();
                            }
                        } else if self.struct_names.contains(&n1)
                            || self.enum_names.contains(&n1)
                        {
                            ok_nm = n1.clone();
                        }
                        }
                        self.expect_punct(Punct::Comma, "',' in Result<..>")?;
                        let mut er_nm: String = String::new();
                        if self.is_punct(Punct::LParen) && self.peek_punct(1) == Some(Punct::RParen) {
                            self.bump();
                            self.bump();
                            er_nm = String::from("()");
                        } else {
                        let n2: String = self.ident()?;
                        if n2 == "String" {
                            er_nm = String::from("String");
                        } else if let Some(x) = parse_type_name(&n2) {
                            if Ty::is_num(x) || x == Ty::Bool {
                                er_nm = Ty::name(x).to_string();
                            }
                        } else if self.struct_names.contains(&n2)
                            || self.enum_names.contains(&n2)
                        {
                            er_nm = n2.clone();
                        }
                        }
                        self.expect_punct(Punct::Gt, "'>'")?;
                        if ok_nm.is_empty() || er_nm.is_empty() {
                            return Err(self.err_here(
                                "Result-lokale nur mit skalar/String/benanntem Ok und Err",
                            ));
                        }
                        ty_name = Some(format!("@res({},{})", ok_nm, er_nm));
                    } else {
                        if let Some(s) = parse_type_name(&t) {
                            ty = Some(s);
                        } else if self.is_punct(Punct::Assign) || self.is_punct(Punct::Semicolon) {
                            ty_name = Some(t);
                        } else if self.is_punct(Punct::Lt) {
                            let mut is_const_arg: bool = false;
                            let mut is_enum_const: bool = false;
                            let mut cval: i64 = 0;
                            if self.struct_names.contains(&t) || self.enum_names.contains(&t) {
                                if let Some(Tok::Int(v, _)) = self.tok_at(self.pos + 1) {
                                    is_const_arg = true;
                                    cval = v;
                                    if !self.struct_names.contains(&t) && self.enum_names.contains(&t) {
                                        is_enum_const = true;
                                    }
                                }
                            }
                            self.bump();
                            if is_const_arg {
                                self.bump();
                                self.expect_punct(Punct::Gt, "'>' nach const-argument")?;
                                let mut preq: Vec<(String, Ty)> = Vec::new();
                                let _ = &mut preq;
                                let mut req_name: String = format!("__const_req#{}#{}", t, cval);
                                if is_enum_const {
                                    req_name = format!("__const_ereq#{}#{}", t, cval);
                                }
                                self.synth_structs.push(StructDecl {
                                    derive_mask: 0,
                                    name: req_name,
                                    tparams: Vec::new(),
                                    const_names: Vec::new(),
                                    field_arr: Vec::new(),
                                    fields: Vec::new(),
                                    field_names: Vec::new(),
                                    field_tys: Vec::new(),
                                    field_custom: Vec::new(),
                                    field_custom_flat: Vec::new(),
                                    field_vec: Vec::new(),
                                    field_vec_name: Vec::new(),
                                    field_opt_elem: Vec::new(),
                                    field_opt_name: Vec::new(),
                                });
                                ty_name = Some(format!("{}${}", t, cval));
                            } else {
                                self.skip_generic_args()?;
                                ty_name = Some(t);
                            }
                        } else {
                            return Err(self.err_here(&format!(
                                "unbekannter typ '{t}' (teilmenge: i32, i64, f32, f64, bool)"
                            )));
                        }
                    }
                }
                }
            }
            let mut init: Option<Expr> = None;
            if self.eat_punct(Punct::Assign) {
                let scalar_ann: bool = ty.is_some()
                    && ty_name.is_none()
                    && vec_elem.is_none()
                    && vec_name.is_empty()
                    && opt_elem.is_none()
                    && opt_name.is_empty();
                self.deref_ok = scalar_ann;
                if self.is_punct(Punct::Star) {
                    self.deref_ok = true;
                }
                let mut iv = self.parse_expr()?;
                self.deref_ok = false;
                if ty_name.is_some() || !vec_name.is_empty() || !opt_name.is_empty() {
                    let ivu: Expr = self.deref_marker_unwrap(iv);
                    iv = ivu;
                }
                let mut mbase: String = String::new();
                let mut mfull: String = String::new();
                if let Some(tn) = &ty_name {
                    let tb = tn.as_bytes();
                    let mut dpos: i32 = -1;
                    let mut di9: usize = 0;
                    while di9 < tb.len() {
                        if tb[di9] == b'$' {
                            dpos = di9 as i32;
                        }
                        di9 += 1;
                    }
                    if dpos >= 0 {
                        mfull = tn.clone();
                        let mut mb: String = tn.clone();
                        mb.truncate(dpos as usize);
                        mbase = mb;
                    }
                }
                if !mfull.is_empty() {
                    let iv0: Expr = iv.clone();
                    if let Expr::StructLit { name, fields, base } = iv0 {
                        if name == mbase {
                            iv = Expr::StructLit {
                                name: mfull.clone(),
                                fields,
                                base,
                            };
                        }
                    }
                    let iv1: Expr = iv.clone();
                    if let Expr::EnumLit { name, variant, args } = iv1 {
                        if name == mbase {
                            iv = Expr::EnumLit {
                                name: mfull.clone(),
                                variant,
                                args,
                            };
                        }
                    }
                }
                if arr_len_ann >= 0 {
                    let mut aok: bool = false;
                    let mut an: i64 = 0;
                    let iv0: Expr = iv.clone();
                    if let Expr::VecLit { items } = iv0 {
                        an = items.len() as i64;
                        aok = true;
                    }
                    let iv1: Expr = iv.clone();
                    if let Expr::VecRepeat { count, .. } = iv1 {
                        let ce: Expr = self.exprs[count as usize].clone();
                        if let Expr::IntLit { value, .. } = ce {
                            an = value;
                            aok = true;
                        }
                    }
                    if aok && an != arr_len_ann {
                        return Err(self.err_here(&format!(
                            "array-länge {} erwartet, {} elemente angegeben",
                            arr_len_ann, an
                        )));
                    }
                }
                init = Some(iv);
            }
            let mut clo_let: bool = false;
            if let Some(ivx) = &init {
                if let Expr::AsyncBlock { .. } = ivx {
                    self.async_vars.push(name.clone());
                }
                if let Expr::Closure { params, tuple, body } = ivx {
                    if !*tuple {
                        let mut okp: bool = true;
                        let mut pi: usize = 0;
                        while pi < params.len() {
                            if params[pi] == "_" {
                                okp = false;
                            }
                            pi += 1;
                        }
                        if okp {
                            self.clo_names.push(name.clone());
                            self.clo_poff.push(self.clo_params.len() as u32);
                            let mut pj: usize = 0;
                            while pj < params.len() {
                                let p0: String = params[pj].clone();
                                self.clo_params.push(p0);
                                pj += 1;
                            }
                            self.clo_body.push(*body);
                            clo_let = true;
                        }
                    }
                }
            }
            if let Some(ivx) = &init {
                let mut sn0: String = String::new();
                match ivx {
                    Expr::StructLit { name: sn, .. } => {
                        sn0 = sn.clone();
                    }
                    _ => {}
                }
                if !sn0.is_empty() {
                    self.var_struct_keys.push(name.clone());
                    self.var_struct_vals.push(sn0);
                }
            }
            if clo_let {
                init = Some(Expr::IntLit {
                    value: 0,
                    suffix: Ty::Unit,
                });
            }
            self.expect_punct(Punct::Semicolon, "';' nach let")?;
            if let Some(iv) = init {
                return Ok(Stmt::Let {
                    name,
                    mutable,
                    ty,
                    ty_name,
                    vec_elem,
                    vec_name,
                    opt_elem,
                    opt_name,
                    init: Box::new(iv),
                    init_has: true,
                });
            }
            return Ok(Stmt::Let {
                name,
                mutable,
                ty,
                ty_name,
                vec_elem,
                vec_name,
                opt_elem,
                opt_name,
                init: Box::new(Expr::Unreachable),
                init_has: false,
            });
        }
        if self.eat_kw(Kw::Return) {
            let mut value: Option<Expr> = None;
            if !(self.is_punct(Punct::Semicolon) || self.is_punct(Punct::RBrace)) {
                if self.is_punct(Punct::Star) && self.ret_scalar_ctx {
                    self.deref_ok = true;
                }
                value = Some(self.parse_expr()?);
                self.deref_ok = false;
            }
            self.eat_punct(Punct::Semicolon);
            if let Some(v) = value {
                return Ok(Stmt::Return { value: Box::new(v), has: true });
            }
            return Ok(Stmt::Return { value: Box::new(Expr::Unreachable), has: false });
        }
        if self.eat_kw(Kw::While) {
            self.struct_free += 1;
            let saved_do2: bool = self.deref_ok;
            self.deref_ok = true;
            let cond = self.parse_expr()?;
            self.deref_ok = saved_do2;
            self.struct_free -= 1;
            let body = self.parse_block()?;
            return Ok(Stmt::While { cond: Box::new(cond), body });
        }
        if self.eat_kw(Kw::Loop) {
            let body = self.parse_block()?;
            if allow_tail && self.is_punct(Punct::RBrace) {
                let resn: String = format!("\u{1}lres{}", self.synth_name);
                self.synth_name = format!("{}x", self.synth_name);
                let mut had: bool = false;
                let nb: Vec<Stmt> = loop_break_values(body, &resn, &mut had);
                if had {
                    let mut blk: Vec<Stmt> = Vec::new();
                    blk.push(Stmt::Let {
                        name: resn.clone(),
                        mutable: true,
                        ty: Some(Ty::I32),
                        ty_name: None,
                        vec_elem: None,
                        vec_name: String::new(),
                        opt_elem: None,
                        opt_name: String::new(),
                        init: Box::new(Expr::IntLit {
                            value: 0,
                            suffix: Ty::Unit,
                        }),
                        init_has: true,
                    });
                    blk.push(Stmt::Loop { body: nb });
                    blk.push(Stmt::Tail {
                        expr: Box::new(Expr::Var(resn)),
                    });
                    return Ok(Stmt::Tail {
                        expr: Box::new(Expr::Block { body: blk }),
                    });
                }
                return Ok(Stmt::Loop { body: nb });
            }
            return Ok(Stmt::Loop { body });
        }
        if self.eat_kw(Kw::Break) {
            self.eat_punct(Punct::Semicolon);
            return Ok(Stmt::Break);
        }
        if self.eat_kw(Kw::Continue) {
            self.eat_punct(Punct::Semicolon);
            return Ok(Stmt::Continue);
        }
        if self.eat_kw(Kw::For) {
            let mut pat: Vec<String> = Vec::new();
            if self.is_punct(Punct::LParen) {
                self.bump();
                loop {
                    pat.push(self.ident()?);
                    if self.eat_punct(Punct::Comma) {
                        if self.is_punct(Punct::RParen) {
                            break;
                        }
                        continue;
                    }
                    break;
                }
                self.expect_punct(Punct::RParen, "')' im for-muster")?;
            } else {
                pat.push(self.ident()?);
            }
            self.expect_kw(Kw::In, "'in' im for-head")?;
            self.struct_free += 1;
            let head = self.parse_expr()?;
            self.struct_free -= 1;
            if pat.len() == 1 && (self.is_punct(Punct::DotDot) || self.is_punct(Punct::DotDotEq)) {
                let inclusive = self.eat_punct(Punct::DotDotEq);
                if !inclusive {
                    self.expect_punct(Punct::DotDot, "'..' im for-head")?;
                }
                self.struct_free += 1;
                let end0 = self.parse_expr()?;
                self.struct_free -= 1;
                if inclusive {
                    let end: Expr = Expr::Binary {
                        op: BinOp::Add,
                        lhs: self.px(end0),
                        rhs: self.px(Expr::IntLit {
                            value: 1,
                            suffix: Ty::Unit,
                        }),
                    };
                    let body = self.parse_block()?;
                    let var = pat[0].clone();
                    return Ok(Stmt::For {
                        var,
                        start: Box::new(head),
                        end: Box::new(end),
                        body,
                    });
                }
                let body = self.parse_block()?;
                return Ok(Stmt::For {
                    var: pat[0].clone(),
                    start: Box::new(head),
                    end: Box::new(end0),
                    body,
                });
            }
            let body = self.parse_block()?;
            return Ok(Stmt::ForIter {
                pat,
                iter: self.px(head),
                body,
            });
        }
        if self.is_kw(Kw::Match) {
            self.bump();
            if self.slice_match_ahead() {
                return self.parse_slice_match_stmt();
            }
            if self.match_call_ahead() {
                let e = self.parse_match_call_expr(true)?;
                if self.eat_punct(Punct::Semicolon) {
                    return Ok(Stmt::Expr { expr: Box::new(e) });
                }
                if allow_tail && self.is_punct(Punct::RBrace) {
                    return Ok(Stmt::Tail { expr: Box::new(e) });
                }
                return Ok(Stmt::Expr { expr: Box::new(e) });
            }
            if self.int_match_ahead() || self.int_match_call_ahead() {
                let e = self.parse_int_match_expr()?;
                if self.eat_punct(Punct::Semicolon) {
                    return Ok(Stmt::Expr { expr: Box::new(e) });
                }
                if allow_tail && self.is_punct(Punct::RBrace) {
                    return Ok(Stmt::Tail { expr: Box::new(e) });
                }
                return Ok(Stmt::Expr { expr: Box::new(e) });
            }
            if self.str_match_ahead() {
                let e = self.parse_str_match_expr()?;
                if self.eat_punct(Punct::Semicolon) {
                    return Ok(Stmt::Expr { expr: Box::new(e) });
                }
                if allow_tail && self.is_punct(Punct::RBrace) {
                    return Ok(Stmt::Tail { expr: Box::new(e) });
                }
                return Ok(Stmt::Expr { expr: Box::new(e) });
            }
            if self.tuple_match_ahead() {
                let e = self.parse_tuple_match_expr()?;
                if self.eat_punct(Punct::Semicolon) {
                    return Ok(Stmt::Expr { expr: Box::new(e) });
                }
                if allow_tail && self.is_punct(Punct::RBrace) {
                    return Ok(Stmt::Tail { expr: Box::new(e) });
                }
                return Ok(Stmt::Expr { expr: Box::new(e) });
            }
            let (scrutinee, field, arm_data) = self.parse_match_common()?;
            let any_val = arm_data.iter().any(|a| a.val.is_some());
            if any_val && allow_tail && self.is_punct(Punct::RBrace) {
                let mut flat: Vec<MArm> = Vec::new();
                let mut wild: Vec<MArm> = Vec::new();
                for group in arm_data.iter() {
                    if group.alts.is_empty() {
                        wild.push(MArm {
                            at_bind: group.at_bind.clone(),
                            variant: String::new(),
                            inner: None,
                            binds: group.binds.clone(),
                            guard: group.guard.clone(),
                            body: group.body.clone(),
                            val: group.val.clone(),
                        });
                        continue;
                    }
                    for alt in group.alts.iter() {
                        flat.push(MArm {
                            at_bind: group.at_bind.clone(),
                            variant: alt.variant.clone(),
                            inner: alt.inner.clone(),
                            binds: alt.binds.clone(),
                            guard: group.guard.clone(),
                            body: group.body.clone(),
                            val: group.val.clone(),
                        });
                    }
                }
                let me: Expr = Expr::MatchE {
                    scrutinee,
                    field,
                    arms: flat,
                    wild,
                };
                return Ok(Stmt::Tail { expr: Box::new(me) });
            }
            let mut arms: Vec<Arm> = Vec::new();
            let mut wild = false;
            for group in arm_data.into_iter() {
                let mut body: Vec<Stmt> = group.body.clone();
                if any_val {
                    if let Some(v) = &group.val {
                        body.push(Stmt::Tail { expr: Box::new(v.clone()) });
                    }
                }
                if group.alts.is_empty() {
                    wild = true;
                    arms.push(Arm {
                        at_bind: group.at_bind.clone(),
                        variant: None,
                        inner: None,
                        binds: group.binds.clone(),
                        guard: group.guard.clone(),
                        body,
                    });
                } else {
                    for alt in group.alts.iter() {
                        arms.push(Arm {
                            at_bind: group.at_bind.clone(),
                            variant: Some(alt.variant.clone()),
                            inner: alt.inner.clone(),
                            binds: alt.binds.clone(),
                            guard: group.guard.clone(),
                            body: body.clone(),
                        });
                    }
                }
            }
            let _ = wild;
            self.eat_punct(Punct::Semicolon);
            return Ok(Stmt::Match { scrutinee, field, arms });
        }
        if self.tuple_assign_ahead() {
            return self.parse_tuple_assign_stmt();
        }
        let started_if = self.is_kw(Kw::If);
        let started_blk = self.is_kw(Kw::Unsafe);
        let starts_star: bool = self.is_punct(Punct::Star);
        self.deref_ok = starts_star;
        let mut expr = self.parse_primary_or_expr(started_if)?;
        self.deref_ok = false;
        let mut is_assign_lhs: bool = self.is_punct(Punct::Assign);
        if self.compound_assign_op().is_some() {
            is_assign_lhs = true;
        }
        if is_assign_lhs {
            let mut dmv: String = String::new();
            if let Expr::MethodCall { var, method, args } = &expr {
                if method == "\u{1}deref" && args.is_empty() {
                    dmv = format!("\u{1}dm{}", var);
                }
                if method == "\u{1}derefU" && args.is_empty() {
                    dmv = format!("\u{1}dmU{}", var);
                }
            }
            if !dmv.is_empty() {
                expr = Expr::Var(dmv);
            }
        }
        if self.is_punct(Punct::Dot) {
            if let Expr::FieldIndex { var, field, idx } = &expr {
                self.bump();
                let subfield = self.ident()?;
                self.expect_punct(Punct::Assign, "'=' nach feld-index-zuweisung")?;
                let value = self.parse_rhs_deref()?;
                self.expect_punct(Punct::Semicolon, "';' nach zuweisung")?;
                return Ok(Stmt::StoreIndexField {
                    var: var.clone(),
                    field: field.clone(),
                    idx: idx.clone(),
                    subfield,
                    value: Box::new(value),
                });
            }
        }
        if let Some(op) = self.compound_assign_op() {
            self.bump();
            let rhs = self.parse_rhs_deref()?;
            self.expect_punct(Punct::Semicolon, "';' nach zuweisung")?;
            let mut lhs_e: Expr = expr.clone();
            if let Expr::FieldIndex { var, field, idx } = &expr {
                if field == "\u{1}deref" {
                    lhs_e = Expr::FieldIndex {
                        var: var.clone(),
                        field: String::from("\u{1}derefU"),
                        idx: idx.clone(),
                    };
                }
            }
            match &expr {
                Expr::Var(name) => {
                    let mut lhs_id: u32 = self.px(Expr::Var(name.clone()));
                    if name.starts_with("\u{1}dm") {
                        let mut dv: String = name[3..name.len()].to_string();
                        let mut dmeth: String = String::from("\u{1}deref");
                        if name.starts_with("\u{1}dmU") {
                            dv = name[4..name.len()].to_string();
                            dmeth = String::from("\u{1}derefU");
                        }
                        let mk: Expr = Expr::MethodCall {
                            var: dv,
                            method: dmeth,
                            args: Vec::new(),
                        };
                        lhs_id = self.px(mk);
                    }
                    let value: Expr = Expr::Binary {
                        op,
                        lhs: lhs_id,
                        rhs: self.px(rhs),
                    };
                    return Ok(Stmt::Assign {
                        name: name.clone(),
                        value: Box::new(value),
                    });
                }
                Expr::FieldGet { var, field } => {
                    let value: Expr = Expr::Binary {
                        op,
                        lhs: self.px(lhs_e.clone()),
                        rhs: self.px(rhs),
                    };
                    return Ok(Stmt::AssignField {
                        var: var.clone(),
                        field: field.clone(),
                        value: Box::new(value),
                    });
                }
                Expr::Index { var, idx } => {
                    let value: Expr = Expr::Binary {
                        op,
                        lhs: self.px(lhs_e.clone()),
                        rhs: self.px(rhs),
                    };
                    return Ok(Stmt::StoreIndex {
                        var: var.clone(),
                        idx: idx.clone(),
                        value: Box::new(value),
                    });
                }
                Expr::FieldIndex { var, field, idx } => {
                    let value: Expr = Expr::Binary {
                        op,
                        lhs: self.px(lhs_e.clone()),
                        rhs: self.px(rhs),
                    };
                    return Ok(Stmt::StoreFieldIndex {
                        var: var.clone(),
                        field: field.clone(),
                        idx: idx.clone(),
                        value: Box::new(value),
                    });
                }
                Expr::ElemField { var, idx, field } => {
                    let value: Expr = Expr::Binary {
                        op,
                        lhs: self.px(lhs_e.clone()),
                        rhs: self.px(rhs),
                    };
                    return Ok(Stmt::StoreElemField {
                        var: var.clone(),
                        idx: idx.clone(),
                        field: field.clone(),
                        value: Box::new(value),
                    });
                }
                Expr::Chain { recv, method, args } => {
                    let mut ent_ok: bool = false;
                    if (method == "or_default" && args.is_empty())
                        || (method == "or_insert" && args.len() == 1)
                    {
                        let rc: Expr = self.exprs[*recv as usize].clone();
                        if let Expr::MethodCall { method: em, args: ea, .. } = rc {
                            if em == "entry" && ea.len() == 1 {
                                ent_ok = true;
                            }
                        }
                    }
                    if ent_ok {
                        let tmp: String = format!("\u{1}ent{}", self.synth_name);
                        self.synth_name = format!("{}x", self.synth_name);
                        let value: Expr = Expr::Binary {
                            op,
                            lhs: self.px(Expr::Var(tmp.clone())),
                            rhs: self.px(rhs),
                        };
                        let letst: Stmt = Stmt::Let {
                            name: tmp.clone(),
                            mutable: true,
                            ty: None,
                            ty_name: None,
                            vec_elem: None,
                            vec_name: String::new(),
                            opt_elem: None,
                            opt_name: String::new(),
                            init: Box::new(expr.clone()),
                            init_has: true,
                        };
                        let astst: Stmt = Stmt::Assign {
                            name: tmp,
                            value: Box::new(value),
                        };
                        let ifx: Expr = Expr::If {
                            cond: self.px(Expr::BoolLit(true)),
                            then_block: vec![letst, astst],
                            else_block: Vec::new(),
                            else_has: false,
                        };
                        return Ok(Stmt::Expr { expr: Box::new(ifx) });
                    }
                    return Err(self.err_here("verbund-zuweisung nur an variablen"));
                }
                Expr::FieldElemField { var, field, idx, subfield } => {
                    let value: Expr = Expr::Binary {
                        op,
                        lhs: self.px(expr.clone()),
                        rhs: self.px(rhs),
                    };
                    return Ok(Stmt::StoreFieldElemField {
                        var: var.clone(),
                        field: field.clone(),
                        idx: idx.clone(),
                        subfield: subfield.clone(),
                        value: Box::new(value),
                    });
                }
                Expr::ElemFieldIndex {
                    var,
                    vfield,
                    idx1,
                    idx2,
                    sub,
                    sub2,
                    idx3,
                } => {
                    if sub.is_empty() && sub2.is_empty() && *idx3 == NO_EXPR {
                        let value: Expr = Expr::Binary {
                            op,
                            lhs: self.px(expr.clone()),
                            rhs: self.px(rhs),
                        };
                        if vfield.is_empty() {
                            return Ok(Stmt::StoreIndex2 {
                                var: var.clone(),
                                idx1: *idx1,
                                idx2: *idx2,
                                value: Box::new(value),
                            });
                        }
                        return Ok(Stmt::StoreFieldIndex2 {
                            var: var.clone(),
                            field: vfield.clone(),
                            idx1: *idx1,
                            idx2: *idx2,
                            value: Box::new(value),
                        });
                    }
                    return Err(self.err_here("verbund-zuweisung auf subfeld-index nicht unterstützt"));
                }
                _ => return Err(self.err_here("verbund-zuweisung nur an variablen")),
            }
        }
        if self.eat_punct(Punct::Assign) {
            if let Expr::Index { var, idx } = &expr {
                let value = self.parse_rhs_deref()?;
                self.expect_punct(Punct::Semicolon, "';' nach zuweisung")?;
                return Ok(Stmt::StoreIndex {
                    var: var.clone(),
                    idx: idx.clone(),
                    value: Box::new(value),
                });
            }
            if let Expr::FieldIndex { var, field, idx } = &expr {
                let value = self.parse_rhs_deref()?;
                self.expect_punct(Punct::Semicolon, "';' nach zuweisung")?;
                return Ok(Stmt::StoreFieldIndex {
                    var: var.clone(),
                    field: field.clone(),
                    idx: idx.clone(),
                    value: Box::new(value),
                });
            }
            if let Expr::ElemField { var, idx, field } = &expr {
                let value = self.parse_rhs_deref()?;
                self.expect_punct(Punct::Semicolon, "';' nach zuweisung")?;
                return Ok(Stmt::StoreElemField {
                    var: var.clone(),
                    idx: idx.clone(),
                    field: field.clone(),
                    value: Box::new(value),
                });
            }
            if let Expr::FieldElemField { var, field, idx, subfield } = &expr {
                let value = self.parse_rhs_deref()?;
                self.expect_punct(Punct::Semicolon, "';' nach zuweisung")?;
                return Ok(Stmt::StoreFieldElemField {
                    var: var.clone(),
                    field: field.clone(),
                    idx: idx.clone(),
                    subfield: subfield.clone(),
                    value: Box::new(value),
                });
            }
            if let Expr::ElemFieldIndex {
                var,
                vfield,
                idx1,
                idx2,
                sub,
                sub2,
                idx3,
            } = &expr
            {
                if sub.is_empty() && sub2.is_empty() && *idx3 == NO_EXPR {
                    let value = self.parse_rhs_deref()?;
                    self.expect_punct(Punct::Semicolon, "';' nach zuweisung")?;
                    if vfield.is_empty() {
                        return Ok(Stmt::StoreIndex2 {
                            var: var.clone(),
                            idx1: *idx1,
                            idx2: *idx2,
                            value: Box::new(value),
                        });
                    }
                    return Ok(Stmt::StoreFieldIndex2 {
                        var: var.clone(),
                        field: vfield.clone(),
                        idx1: *idx1,
                        idx2: *idx2,
                        value: Box::new(value),
                    });
                }
                return Err(self.err_here("index-zuweisung mit subfeld nicht unterstützt"));
            }
            if let Expr::FieldGet { var, field } = &expr {
                let value = self.parse_rhs_deref()?;
                self.expect_punct(Punct::Semicolon, "';' nach zuweisung")?;
                return Ok(Stmt::AssignField {
                    var: var.clone(),
                    field: field.clone(),
                    value: Box::new(value),
                });
            }
            let mut name: String = String::new();
            let mut is_var = false;
            if let Expr::Var(nv) = &expr {
                name = nv.clone();
                is_var = true;
            }
            if !is_var {
                let chn = self.chain_store_name(&expr);
                if let Some(cn) = chn {
                    name = cn;
                    is_var = true;
                }
            }
            if !is_var {
                return Err(self.err_here("zuweisung nur an variablen"));
            }
            let value = self.parse_rhs_deref()?;
            self.expect_punct(Punct::Semicolon, "';' nach zuweisung")?;
            return Ok(Stmt::Assign { name, value: Box::new(value) });
        }
        if allow_tail && self.is_punct(Punct::RBrace) {
            return Ok(Stmt::Tail { expr: Box::new(expr) });
        }
        if started_if || started_blk {
            if self.eat_punct(Punct::Semicolon) {
                return Ok(Stmt::Expr { expr: Box::new(expr) });
            }
            if allow_tail && self.is_punct(Punct::RBrace) {
                return Ok(Stmt::Tail { expr: Box::new(expr) });
            }
            return Ok(Stmt::Expr { expr: Box::new(expr) });
        }
        self.expect_punct(Punct::Semicolon, "';' nach ausdruck")?;
        Ok(Stmt::Expr { expr: Box::new(expr) })
    }

    fn compound_assign_op(&self) -> Option<BinOp> {
        if self.peek_punct(0) == Some(Punct::PlusEq) {
            return Some(BinOp::Add);
        }
        if self.peek_punct(0) == Some(Punct::MinusEq) {
            return Some(BinOp::Sub);
        }
        if self.peek_punct(0) == Some(Punct::StarEq) {
            return Some(BinOp::Mul);
        }
        if self.peek_punct(0) == Some(Punct::SlashEq) {
            return Some(BinOp::Div);
        }
        if self.peek_punct(0) == Some(Punct::PercentEq) {
            return Some(BinOp::Mod);
        }
        if self.peek_punct(0) == Some(Punct::AmpEq) {
            return Some(BinOp::BitAnd);
        }
        if self.peek_punct(0) == Some(Punct::PipeEq) {
            return Some(BinOp::BitOr);
        }
        if self.peek_punct(0) == Some(Punct::CaretEq) {
            return Some(BinOp::BitXor);
        }
        if self.peek_punct(0) == Some(Punct::ShlEq) {
            return Some(BinOp::Shl);
        }
        if self.peek_punct(0) == Some(Punct::ShrEq) {
            return Some(BinOp::Shr);
        }
        None
    }

    fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        self.nest += 1;
        if self.nest > 64 {
            return Err(self.err_here(
                "verschachtelung zu tief (mehr als 64 ebenen)",
            ));
        }
        let mut v = self.parse_bin(L_OR)?;
        if self.iter_ret
            && self.struct_free == 0
            && (self.is_punct(Punct::DotDot) || self.is_punct(Punct::DotDotEq))
        {
            let inclusive: bool = self.eat_punct(Punct::DotDotEq);
            if !inclusive {
                self.expect_punct(Punct::DotDot, "'..'")?;
            }
            self.struct_free += 1;
            let end0 = self.parse_bin(L_OR)?;
            self.struct_free -= 1;
            let s_id: u32 = self.px(v);
            let e_id: u32 = self.px(end0);
            v = Expr::Range {
                start: s_id,
                end: e_id,
                inclusive,
            };
        }
        self.nest -= 1;
        Ok(v)
    }

    fn parse_bin(&mut self, min_level: u8) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_unary_and_cast()?;
        loop {
            let Some(t) = self.peek() else { break };
            let Some((level, op)) = op_level(&t.tok) else {
                break;
            };
            if level < min_level {
                break;
            }
            self.bump();
            let saved_do2: bool = self.deref_ok;
            if self.is_punct(Punct::Star) {
                self.deref_ok = true;
            }
            let rhs = self.parse_bin(level + 1)?;
            self.deref_ok = saved_do2;
            lhs = Expr::Binary {
                op,
                lhs: self.px(lhs),
                rhs: self.px(rhs),
            };
        }
        Ok(lhs)
    }

    fn parse_field_value_or_shorthand(&mut self, fname: String) -> Result<Expr, ParseError> {
        if self.eat_punct(Punct::Colon) {
            let saved_do3: bool = self.deref_ok;
            if self.is_punct(Punct::Star) {
                self.deref_ok = true;
            }
            let v = self.parse_expr()?;
            self.deref_ok = saved_do3;
            return Ok(v);
        }
        Ok(Expr::Var(fname))
    }

    fn finish_elem_field_index(
        &mut self,
        var: String,
        vfield: String,
        idx1: u32,
        sub: String,
    ) -> Result<Expr, ParseError> {
        self.bump();
        let i2 = self.parse_expr()?;
        self.expect_punct(Punct::RBracket, "']' nach index")?;
        let mut sub2 = String::new();
        if self.is_punct(Punct::Dot) && self.field_ahead() {
            self.bump();
            sub2 = self.field_name()?;
        }
        let mut idx3: u32 = NO_EXPR;
        if sub2.is_empty() {
            while self.is_punct(Punct::LBracket) {
                if idx3 != NO_EXPR {
                    return Err(self.err_here("dreifacher index nicht unterstützt"));
                }
                self.bump();
                let i3 = self.parse_expr()?;
                self.expect_punct(Punct::RBracket, "']' nach index")?;
                idx3 = self.px(i3);
            }
        }
        Ok(Expr::ElemFieldIndex {
            var,
            vfield,
            idx1,
            sub,
            idx2: self.px(i2),
            sub2,
            idx3,
        })
    }

    fn map_char_pattern_args(&self, method: &str, args: &mut Vec<Expr>) {
        if method == "replace" && args.len() != 2 {
            return;
        }
        if method == "replacen" && args.len() != 3 {
            return;
        }
        let mut pos: i32 = -1;
        if method == "split"
            || method == "rsplit"
            || method == "split_terminator"
            || method == "rsplit_terminator"
            || method == "matches"
            || method == "find"
            || method == "rfind"
            || method == "contains"
            || method == "starts_with"
            || method == "ends_with"
            || method == "strip_prefix"
            || method == "strip_suffix"
            || method == "replace"
            || method == "replacen"
        {
            pos = 0;
        } else if method == "splitn" || method == "rsplitn" {
            pos = 1;
        }
        if pos < 0 || pos as usize >= args.len() {
            return;
        }
        let ai: usize = pos as usize;
        let mut rep: Option<String> = None;
        let av0: Expr = args[ai].clone();
        match av0 {
            Expr::IntLit { value, .. } => {
                let v0: i64 = value;
                if v0 >= 0 && v0 < 128 {
                    rep = Some(one_char_string(v0));
                }
            }
            _ => {}
        }
        if let Some(r) = rep {
            args[ai] = Expr::StrLit { value: r };
        }
    }

    fn parse_unary_and_cast(&mut self) -> Result<Expr, ParseError> {
        if self.is_punct(Punct::Amp) {
            self.bump();
            let mut is_mut_ref: bool = false;
            if self.eat_kw(Kw::Mut) {
                is_mut_ref = true;
            }
            let inner: Expr = self.parse_unary_and_cast()?;
            {
                let mut fv0: String = String::new();
                let mut ff0: String = String::new();
                if let Expr::FieldGet { var: fv1, field: ff1 } = &inner {
                    fv0 = fv1.clone();
                    ff0 = ff1.clone();
                }
                if !fv0.is_empty() {
                    let mut sn1: String = String::new();
                    let mut vi0: usize = 0;
                    while vi0 < self.var_struct_keys.len() {
                        if self.var_struct_keys[vi0] == fv0 {
                            sn1 = self.var_struct_vals[vi0].clone();
                        }
                        vi0 += 1;
                    }
                    if !sn1.is_empty() && self.packed_names.iter().any(|n| *n == sn1) {
                        return Err(self.err_here(
                            "referenz auf feld einer repr(packed)-struct ist nicht ausgerichtet (E0793)",
                        ));
                    }
                }
                let _ = ff0;
            }
            if self.last_cast_ptr {
                let etv: Ty = self.last_cast_elem;
                let mut cvar: String = String::new();
                let mut have_c: bool = false;
                let io: Expr = inner.clone();
                let mut cfv: String = String::new();
                let mut cff: String = String::new();
                if let Expr::Cast { expr: cid, .. } = io {
                    let ca: Expr = self.exprs[cid as usize].clone();
                    if let Expr::Var(v0) = &ca {
                        cvar = v0.clone();
                        have_c = true;
                    } else if let Expr::FieldGet { var, field } = &ca {
                        cfv = var.clone();
                        cff = field.clone();
                    }
                }
                if have_c {
                    let mut method0: String = format!("\u{1}addr:{}:{}", Ty::name(etv), cvar);
                    if is_mut_ref {
                        method0 = format!("\u{1}addrm:{}:{}", Ty::name(etv), cvar);
                    }
                    return Ok(Expr::MethodCall {
                        var: cvar,
                        method: method0,
                        args: Vec::new(),
                    });
                }
                if !cfv.is_empty() && !cff.is_empty() {
                    let method1: String = if is_mut_ref {
                        format!("\u{1}addrFm:{}:{}", cfv, cff)
                    } else {
                        format!("\u{1}addrF:{}:{}", cfv, cff)
                    };
                    return Ok(Expr::MethodCall {
                        var: cfv,
                        method: method1,
                        args: Vec::new(),
                    });
                }
            }
            return Ok(inner);
        }
        if self.is_punct(Punct::Star) {
            self.bump();
            let inner: Expr = self.parse_unary_and_cast()?;
            if self.deref_ok || self.in_unsafe {
                let inn0: Expr = inner.clone();
                if let Expr::Chain { recv, method: cm, args: ca } = &inn0 {
                    if (cm == "add"
                        || cm == "offset"
                        || cm == "wrapping_add"
                        || cm == "wrapping_offset")
                        && ca.len() == 1
                    {
                        let r0: Expr = self.exprs[*recv as usize].clone();
                        if let Expr::Var(v0) = &r0 {
                            let a0: Expr = ca[0].clone();
                            return Ok(Expr::MethodCall {
                                var: v0.clone(),
                                method: String::from("\u{1}drefadd"),
                                args: vec![a0],
                            });
                        }
                    }
                }
                if let Expr::MethodCall { var: bv0, method: cm0, args: ca0 } = &inn0 {
                    if (cm0 == "add"
                        || cm0 == "offset"
                        || cm0 == "wrapping_add"
                        || cm0 == "wrapping_offset")
                        && ca0.len() == 1
                        && !bv0.is_empty()
                    {
                        let a0: Expr = ca0[0].clone();
                        return Ok(Expr::MethodCall {
                            var: bv0.clone(),
                            method: String::from("\u{1}drefadd"),
                            args: vec![a0],
                        });
                    }
                }
                let mut d2: bool = false;
                let mut d2v: String = String::new();
                if let Expr::MethodCall { var, method, args } = &inner {
                    if args.is_empty()
                        && (method == "\u{1}deref" || method == "\u{1}derefU")
                    {
                        d2 = true;
                        d2v = var.clone();
                    }
                }
                if d2 {
                    let mut m2: String = String::from("\u{1}deref2");
                    if self.in_unsafe {
                        m2 = String::from("\u{1}deref2U");
                    }
                    return Ok(Expr::MethodCall {
                        var: d2v,
                        method: m2,
                        args: Vec::new(),
                    });
                }
                if let Expr::Var(n) = &inner {
                    let mut dmeth: String = String::from("\u{1}deref");
                    if self.in_unsafe {
                        dmeth = String::from("\u{1}derefU");
                    }
                    return Ok(Expr::MethodCall {
                        var: n.clone(),
                        method: dmeth,
                        args: Vec::new(),
                    });
                }
            }
            return Ok(inner);
        }
        if self.is_punct(Punct::Minus) {
            self.bump();
            match self.tok_at(self.pos) {
                Some(Tok::Int(value, suffix)) => {
                    self.bump();
                    let inner = self.parse_cast_suffix(Expr::IntLit {
                        value: -value,
                        suffix: suffix_ty(suffix),
                    })?;
                    return Ok(inner);
                }
                Some(Tok::Float(value, suffix)) => {
                    self.bump();
                    return self.parse_cast_suffix(Expr::FloatLit {
                        value: -value,
                        suffix: suffix_ty(suffix),
                    });
                }
                _ => {
                    let inner = self.parse_unary_and_cast()?;
                    return Ok(Expr::Unary {
                        op: UnOp::Neg,
                        expr: self.px(inner),
                    });
                }
            }
        }
        if self.is_punct(Punct::Not) {
            self.bump();
            let inner = self.parse_unary_and_cast()?;
            return Ok(Expr::Unary {
                op: UnOp::Not,
                expr: self.px(inner),
            });
        }
        let mut primary = self.parse_primary()?;
        let mut elem_index = false;
        while self.is_punct(Punct::LBracket) {
            self.bump();
            let first = self.parse_expr()?;
            if self.is_punct(Punct::DotDot) {
                self.bump();
                let mut end: u32 = NO_EXPR;
                if !self.is_punct(Punct::RBracket) {
                    let ee = self.parse_expr()?;
                    end = self.px(ee);
                }
                self.expect_punct(Punct::RBracket, "']' nach slice")?;
                let recv_id = self.px(primary);
                let start_id = self.px(first);
                primary = Expr::StrSlice {
                    recv: recv_id,
                    start: start_id,
                    end,
                };
                continue;
            }
            let idx = first;
            self.expect_punct(Punct::RBracket, "']' nach index")?;
            if let Expr::Var(n) = &primary {
                elem_index = true;
                primary = Expr::Index {
                    var: n.clone(),
                    idx: self.px(idx),
                };
            } else if let Expr::FieldGet { var, field } = &primary {
                elem_index = false;
                primary = Expr::FieldIndex {
                    var: var.clone(),
                    field: field.clone(),
                    idx: self.px(idx),
                };
            } else if let Expr::Index { var, idx: pidx } = &primary {
                primary = Expr::ElemFieldIndex {
                    var: var.clone(),
                    vfield: String::new(),
                    idx1: *pidx,
                    sub: String::new(),
                    idx2: self.px(idx),
                    sub2: String::new(),
                    idx3: NO_EXPR,
                };
            } else if let Expr::FieldIndex { var, field, idx: pidx } = &primary {
                primary = Expr::ElemFieldIndex {
                    var: var.clone(),
                    vfield: field.clone(),
                    idx1: *pidx,
                    sub: String::new(),
                    idx2: self.px(idx),
                    sub2: String::new(),
                    idx3: NO_EXPR,
                };
            } else if let Expr::MethodCall { var, method, args } = &primary {
                if args.is_empty()
                    && (method == "\u{1}deref" || method == "\u{1}derefU")
                {
                    elem_index = false;
                    primary = Expr::FieldIndex {
                        var: var.clone(),
                        field: String::from("\u{1}deref"),
                        idx: self.px(idx),
                    };
                } else {
                    return Err(
                        self.err_here("indexierung braucht vec-variable oder vec-feld direkt vor '['")
                    );
                }
            } else {
                return Err(
                    self.err_here("indexierung braucht vec-variable oder vec-feld direkt vor '['")
                );
            }
        }
        while self.is_punct(Punct::Dot) && elem_index && self.field_ahead() {
            let mut is_method: bool = false;
            if matches!(self.tok_at(self.pos + 1), Some(Tok::Ident(_)))
                && matches!(
                    self.tok_at(self.pos + 2),
                    Some(Tok::Punct(Punct::LParen))
                )
            {
                is_method = true;
            }
            if is_method {
                break;
            }
            self.bump();
            let fname = self.field_name()?;
            if let Expr::Index { var, idx } = &primary {
                primary = Expr::ElemField {
                    var: var.clone(),
                    idx: idx.clone(),
                    field: fname,
                };
            } else if let Expr::ElemField { var, idx, field } = &primary {
                let f2: String = format!("{}.{}", field, fname);
                primary = Expr::ElemField {
                    var: var.clone(),
                    idx: idx.clone(),
                    field: f2,
                };
            } else {
                return Err(self.err_here("feld-zugriff auf ausdruck nicht unterstützt"));
            }
        }
        while self.is_punct(Punct::Dot)
            && !elem_index
            && self.field_ahead()
        {
            let is_fi = match &primary {
                Expr::FieldIndex { .. } => true,
                _ => false,
            };
            let is_fef = match &primary {
                Expr::FieldElemField { .. } => true,
                _ => false,
            };
            if !is_fi && !is_fef {
                break;
            }
            let writes = matches!(
                self.tok_at(self.pos + 2),
                Some(Tok::Punct(Punct::Assign))
            );
            if is_fi && writes {
                break;
            }
            let mut is_method: bool = false;
            if matches!(self.tok_at(self.pos + 1), Some(Tok::Ident(_)))
                && matches!(
                    self.tok_at(self.pos + 2),
                    Some(Tok::Punct(Punct::LParen))
                )
            {
                is_method = true;
            }
            if is_method {
                break;
            }
            self.bump();
            let subfield = self.field_name()?;
            if is_fef {
                if let Expr::FieldElemField {
                    var,
                    field,
                    idx,
                    subfield: sf0,
                } = &primary
                {
                    let sf2: String = format!("{}.{}", sf0, subfield);
                    primary = Expr::FieldElemField {
                        var: var.clone(),
                        field: field.clone(),
                        idx: idx.clone(),
                        subfield: sf2,
                    };
                }
                continue;
            }
            match &primary {
                Expr::FieldIndex { var, field, idx } => {
                    let fv: String = var.clone();
                    let ff: String = field.clone();
                    let fi: u32 = idx.clone();
                    primary = Expr::FieldElemField {
                        var: fv,
                        field: ff,
                        idx: fi,
                        subfield,
                    };
                }
                _ => break,
            }
        }
        while self.is_punct(Punct::LBracket) {
            if let Expr::ElemField { var, idx, field } = &primary {
                let np = self.finish_elem_field_index(
                    var.clone(),
                    String::new(),
                    idx.clone(),
                    field.clone(),
                )?;
                primary = np;
            } else if let Expr::FieldElemField {
                var,
                field,
                idx,
                subfield,
            } = &primary
            {
                let np = self.finish_elem_field_index(
                    var.clone(),
                    field.clone(),
                    idx.clone(),
                    subfield.clone(),
                )?;
                primary = np;
            } else if let Expr::FieldIndex { var, field, idx } = &primary {
                let np = self.finish_elem_field_index(
                    var.clone(),
                    field.clone(),
                    idx.clone(),
                    String::new(),
                )?;
                primary = np;
            } else {
                break;
            }
        }
        loop {
            if self.is_punct(Punct::Dot) {
                let mut is_aw: bool = false;
                if let Some(tk) = self.tok_at(self.pos + 1) {
                    if let Tok::Ident(nm) = tk {
                        if nm == "await" {
                            is_aw = true;
                        }
                    }
                }
                if is_aw {
                    self.bump();
                    self.bump();
                    if self.async_depth == 0 {
                        let mut is_ab: bool = false;
                        if let Expr::AsyncBlock { .. } = &primary {
                            is_ab = true;
                        }
                        if is_ab {
                            return Err(self.err_here(
                                "'.await' auf async-block nur in async-funktionen/-bloecken",
                            ));
                        }
                    }
                    primary = Expr::Await {
                        expr: self.px(primary),
                    };
                    continue;
                }
            }
            if self.is_punct(Punct::Question) {
                self.bump();
                primary = Expr::Question {
                    expr: self.px(primary),
                };
                continue;
            }
            let mut dot_meth: bool = false;
            if self.is_punct(Punct::Dot) {
                if let Some(Tok::Ident(mn0)) = self.tok_at(self.pos + 1) {
                    if matches!(self.tok_at(self.pos + 2), Some(Tok::Punct(Punct::LParen))) {
                        dot_meth = true;
                    }
                    if mn0 == "parse"
                        && matches!(self.tok_at(self.pos + 2), Some(Tok::Punct(Punct::PathSep)))
                    {
                        dot_meth = true;
                    }
                }
            }
            if dot_meth {
                self.bump();
                let mut method = self.ident()?;
                if method == "split_ascii_whitespace" {
                    method = String::from("split_whitespace");
                }
                if method == "parse"
                    && self.is_punct(Punct::PathSep)
                    && self.peek_punct(1) == Some(Punct::Lt)
                {
                    self.bump();
                    self.bump();
                    let tn: String = self.ident()?;
                    self.expect_punct(Punct::Gt, "'>' nach parse::<..>")?;
                    method = format!("parse::{}", tn);
                }
                self.expect_punct(Punct::LParen, "'(' nach methode")?;
                let mut args: Vec<Expr> = Vec::new();
                if !self.is_punct(Punct::RParen) {
                    loop {
                        args.push(self.parse_arg_expr()?);
                        if self.eat_punct(Punct::Comma) {
                            if self.is_punct(Punct::RParen) {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect_punct(Punct::RParen, "')'")?;
                if method == "components" && args.is_empty() {
                    method = String::from("split");
                    args.push(Expr::StrLit { value: String::from("/") });
                }
                let mut collapsed: bool = false;
                if method == "nth" && args.len() == 1 {
                    let mut rbase: Option<Expr> = None;
                    if let Expr::MethodCall { var: rv, method: im, args: ia } = &primary {
                        if (im == "chars" || im == "bytes") && ia.is_empty() {
                            rbase = Some(Expr::Var(rv.clone()));
                        }
                    }
                    if let Expr::FieldMethodCall { var: fv, field: ff, method: im, args: ia } = &primary {
                        if (im == "chars" || im == "bytes") && ia.is_empty() {
                            rbase = Some(Expr::FieldGet {
                                var: fv.clone(),
                                field: ff.clone(),
                            });
                        }
                    }
                    if let Some(rbe) = rbase {
                        let karg: Expr = args[0].clone();
                        primary = Expr::Call {
                            name: String::from("__wrs_chars_nth"),
                            args: vec![rbe, karg],
                        };
                        collapsed = true;
                    }
                }
                if !collapsed && (method == "next" || method == "last") && args.is_empty() {
                    if let Expr::MethodCall { var: rv, method: im, args: ia } = &primary {
                        if (im == "iter" || im == "into_iter" || im == "iter_mut")
                            && ia.is_empty()
                        {
                            let m2: String = if method == "next" {
                                String::from("first")
                            } else {
                                String::from("last")
                            };
                            primary = Expr::MethodCall {
                                var: rv.clone(),
                                method: m2,
                                args: Vec::new(),
                            };
                            collapsed = true;
                        }
                    }
                }
                if !collapsed {
                    self.map_char_pattern_args(&method, &mut args);
                    if method == "inspect" && args.len() == 1 {
                        let a0: Expr = args[0].clone();
                        if let Expr::Closure { params, tuple, body } = &a0 {
                            let params2: Vec<String> = params.clone();
                            let tuple2: bool = *tuple;
                            let body2: u32 = *body;
                            let ob: Expr = self.ast_of(body2);
                            let nb: Expr = inspect_wrap_true(ob);
                            let nbid: u32 = self.px(nb);
                            args = vec![Expr::Closure { params: params2, tuple: tuple2, body: nbid }];
                            method = String::from("filter");
                        }
                    }
                    primary = Expr::Chain {
                        recv: self.px(primary),
                        method,
                        args,
                    };
                }
                continue;
            }
            let mut dot_fld_ok: bool = false;
            if self.is_punct(Punct::Dot) {
                if matches!(self.tok_at(self.pos + 1), Some(Tok::Ident(_))) {
                    dot_fld_ok = true;
                }
                if matches!(self.tok_at(self.pos + 1), Some(Tok::Int(_, _))) {
                    let mut is_var_p: bool = false;
                    if let Expr::Var(_) = &primary {
                        is_var_p = true;
                    }
                    if !is_var_p {
                        dot_fld_ok = true;
                    }
                }
            }
            if dot_fld_ok
                && !matches!(
                    self.tok_at(self.pos + 2),
                    Some(Tok::Punct(Punct::LParen))
                )
            {
                let mut df: bool = false;
                let mut dvar: String = String::new();
                if let Expr::MethodCall { var, method, args } = &primary {
                    if args.is_empty()
                        && (method == "\u{1}deref" || method == "\u{1}derefU")
                    {
                        dvar = var.clone();
                        df = true;
                    }
                }
                if df {
                    self.bump();
                    let dfld: String = self.ident()?;
                    primary = Expr::Var(format!("\u{1}dfield:{}:{}", dvar, dfld));
                    continue;
                }
                let mut cf: bool = false;
                let mut cvar: String = String::new();
                let mut cidx: u32 = NO_EXPR;
                let mut cfield: String = String::new();
                if let Expr::Chain { recv, method, args } = &primary {
                    if method == "clone" && args.is_empty() {
                        let rce: Expr = self.exprs[*recv as usize].clone();
                        if let Expr::Index { var, idx } = rce {
                            cvar = var;
                            cidx = idx;
                            if let Some(Tok::Ident(fn0)) = self.tok_at(self.pos + 1) {
                                cfield = fn0.clone();
                            }
                            cf = true;
                        }
                    }
                }
                if cf && !cfield.is_empty() {
                    self.bump();
                    self.bump();
                    primary = Expr::ElemField {
                        var: cvar,
                        idx: cidx,
                        field: cfield,
                    };
                    continue;
                }
                let mut assign_next: bool = false;
                if let Some(Tok::Punct(pn)) = self.tok_at(self.pos + 2) {
                    if pn == Punct::Assign
                        || pn == Punct::PlusEq
                        || pn == Punct::MinusEq
                        || pn == Punct::StarEq
                        || pn == Punct::SlashEq
                        || pn == Punct::PercentEq
                        || pn == Punct::AmpEq
                        || pn == Punct::PipeEq
                        || pn == Punct::CaretEq
                        || pn == Punct::ShlEq
                        || pn == Punct::ShrEq
                    {
                        assign_next = true;
                    }
                }
                if assign_next {
                    break;
                }
                self.bump();
                let fname: String = self.field_name()?;
                let tmp: String = format!("\u{1}fc{}", self.pos);
                let let_stmt: Stmt = Stmt::Let {
                    name: tmp.clone(),
                    mutable: false,
                    ty: None,
                    ty_name: None,
                    vec_elem: None,
                    vec_name: String::new(),
                    opt_elem: None,
                    opt_name: String::new(),
                    init: Box::new(primary),
                    init_has: true,
                };
                let tail_stmt: Stmt = Stmt::Tail {
                    expr: Box::new(Expr::FieldGet {
                        var: tmp,
                        field: fname,
                    }),
                };
                let mut body: Vec<Stmt> = Vec::new();
                body.push(let_stmt);
                body.push(tail_stmt);
                primary = Expr::Block { body };
                continue;
            }
            break;
        }
        self.parse_cast_suffix(primary)
    }

    fn parse_cast_suffix(&mut self, mut expr: Expr) -> Result<Expr, ParseError> {
        self.last_cast_ptr = false;
        self.last_cast_elem = Ty::Unit;
        while self.is_kw(Kw::As) {
            self.bump();
            if self.is_punct(Punct::Star) {
                self.bump();
                self.eat_kw(Kw::Const);
                self.eat_kw(Kw::Mut);
                let tn0: String = self.ident()?;
                let mut tn: String = tn0;
                while self.is_punct(Punct::PathSep) {
                    self.bump();
                    tn = self.ident()?;
                }
                let et0: Option<Ty> = parse_type_name(&tn);
                let mut etv: Ty = Ty::Unit;
                if let Some(x0) = et0 {
                    etv = x0;
                }
                if etv == Ty::Unit && self.struct_names.contains(&tn) {
                    self.last_cast_ptr = true;
                    self.last_cast_elem = Ty::Unit;
                } else {
                    if etv != Ty::I32
                        && etv != Ty::I64
                        && etv != Ty::F32
                        && etv != Ty::F64
                        && etv != Ty::Bool
                    {
                        return Err(self.err_here(
                            "rohzeiger-cast nur auf skalar/struct (i32/i64/f32/f64/bool)",
                        ));
                    }
                    self.last_cast_ptr = true;
                    self.last_cast_elem = etv;
                }
                expr = Expr::Cast {
                    expr: self.px(expr),
                    ty: Ty::I32,
                };
                continue;
            }
            let ty = self.parse_ty()?;
            expr = Expr::Cast {
                expr: self.px(expr),
                ty,
            };
        }
        Ok(expr)
    }

    fn parse_arg_expr(&mut self) -> Result<Expr, ParseError> {
        if self.is_punct(Punct::DotDot) || self.is_punct(Punct::DotDotEq) {
            let inclusive = self.eat_punct(Punct::DotDotEq);
            if !inclusive {
                self.expect_punct(Punct::DotDot, "'..' im bereich")?;
            }
            let mut end: u32 = NO_EXPR;
            if !self.is_punct(Punct::RParen) && !self.is_punct(Punct::Comma) {
                let ee = self.parse_expr()?;
                end = self.px(ee);
            }
            return Ok(Expr::Range {
                start: NO_EXPR,
                end,
                inclusive,
            });
        }
        let saved_do: bool = self.deref_ok;
        if self.is_punct(Punct::Star) {
            self.deref_ok = true;
        }
        let e = self.parse_expr()?;
        self.deref_ok = saved_do;
        if self.is_punct(Punct::DotDot) || self.is_punct(Punct::DotDotEq) {
            let inclusive = self.eat_punct(Punct::DotDotEq);
            if !inclusive {
                self.expect_punct(Punct::DotDot, "'..' im bereich")?;
            }
            let mut end: u32 = NO_EXPR;
            if !self.is_punct(Punct::RParen) && !self.is_punct(Punct::Comma) {
                let ee = self.parse_expr()?;
                end = self.px(ee);
            }
            let start_id = self.px(e);
            return Ok(Expr::Range {
                start: start_id,
                end,
                inclusive,
            });
        }
        Ok(e)
    }

    fn parse_primary_or_expr(&mut self, started_if: bool) -> Result<Expr, ParseError> {
        if started_if {
            return self.parse_primary();
        }
        self.parse_expr()
    }

    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        let start_pos = self.pos.saturating_sub(1);
        let t = self.bump();
        match &t.tok {
            Tok::Int(value, suffix) => Ok(Expr::IntLit {
                value: *value,
                suffix: suffix_ty(*suffix),
            }),
            Tok::Float(value, suffix) => Ok(Expr::FloatLit {
                value: *value,
                suffix: suffix_ty(*suffix),
            }),
            Tok::Punct(Punct::LBrace) => {
                self.pos = start_pos + 1;
                let body: Vec<Stmt> = self.parse_block_tail(true)?;
                Ok(Expr::Block { body })
            }
            Tok::Kw(Kw::Unsafe) => {
                if !self.is_punct(Punct::LBrace) {
                    return Err(self.err_here("'unsafe' nur mit block unterstützt"));
                }
                let saved_u: bool = self.in_unsafe;
                self.in_unsafe = true;
                let body: Vec<Stmt> = self.parse_block_tail(true)?;
                self.in_unsafe = saved_u;
                Ok(Expr::Block { body })
            }
            Tok::Punct(Punct::Pipe) => self.parse_closure(),
            Tok::Punct(Punct::OrOr) => {
                let body = self.parse_closure_body()?;
                Ok(Expr::Closure {
                    params: Vec::new(),
                    tuple: false,
                    body: self.px(body),
                })
            }
            Tok::Kw(Kw::True) => Ok(Expr::BoolLit(true)),
            Tok::Str(text) => {
                if self.is_punct(Punct::Dot)
                    && matches!(self.tok_at(self.pos + 1), Some(Tok::Ident(n)) if n == "to_string" || n == "clone" || n == "as_str")
                    && matches!(self.tok_at(self.pos + 2), Some(Tok::Punct(Punct::LParen)))
                    && matches!(self.tok_at(self.pos + 3), Some(Tok::Punct(Punct::RParen)))
                {
                    self.bump();
                    self.bump();
                    self.bump();
                    self.bump();
                }
                Ok(Expr::StrLit { value: text.clone() })
            }
            Tok::Kw(Kw::False) => Ok(Expr::BoolLit(false)),
            Tok::Kw(Kw::If) => {
                if self.is_kw(Kw::Let) {
                    self.parse_if_let_expr()
                } else {
                    self.parse_if_expr()
                }
            }
            Tok::Kw(Kw::Match) => {
                if self.slice_match_ahead() {
                    self.parse_slice_match_expr()
                } else if self.match_call_ahead() {
                    self.parse_match_call_expr(false)
                } else if self.int_match_ahead() || self.int_match_call_ahead() {
                    self.parse_int_match_expr()
                } else if self.str_match_ahead() {
                    self.parse_str_match_expr()
                } else if self.tuple_match_ahead() {
                    self.parse_tuple_match_expr()
                } else {
                    self.parse_match_expr()
                }
            }
            Tok::Punct(Punct::LBracket) => {
                let mut items: Vec<Expr> = Vec::new();
                loop {
                    if self.is_punct(Punct::RBracket) {
                        self.bump();
                        break;
                    }
                    let first_e = self.parse_expr()?;
                    if self.eat_punct(Punct::Semicolon) {
                        let count = self.parse_expr()?;
                        self.expect_punct(Punct::RBracket, "']' nach array")?;
                        return Ok(Expr::VecRepeat {
                            elem: self.px(first_e),
                            count: self.px(count),
                        });
                    }
                    items.push(first_e);
                    if self.eat_punct(Punct::Comma) {
                        if self.is_punct(Punct::RBracket) {
                            self.bump();
                            break;
                        }
                        continue;
                    }
                    self.expect_punct(Punct::RBracket, "']' nach array")?;
                    break;
                }
                Ok(Expr::VecLit { items })
            }
            Tok::Punct(Punct::LParen) => {
                if self.eat_punct(Punct::RParen) {
                    return Ok(Expr::TupleLit { items: Vec::new() });
                }
                let had_star: bool = self.is_punct(Punct::Star);
                let first = self.parse_expr()?;
                if self.eat_punct(Punct::Comma) {
                    let mut items: Vec<Expr> = vec![first];
                    if !self.is_punct(Punct::RParen) {
                        loop {
                            items.push(self.parse_expr()?);
                            if self.eat_punct(Punct::Comma) {
                                if self.is_punct(Punct::RParen) {
                                    break;
                                }
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect_punct(Punct::RParen, "')'")?;
                    return Ok(Expr::TupleLit { items });
                }
                self.expect_punct(Punct::RParen, "')'")?;
                if had_star && self.is_punct(Punct::LBracket) {
                    let mut mv: String = String::new();
                    if let Expr::Var(n0) = &first {
                        mv = n0.clone();
                    }
                    if !mv.is_empty() {
                        return Ok(Expr::MethodCall {
                            var: mv,
                            method: String::from("\u{1}deref"),
                            args: Vec::new(),
                        });
                    }
                }
                Ok(first)
            }
            Tok::Ident(name) => self.parse_primary_ident(name.clone(), start_pos),
            Tok::Kw(Kw::Move) => {
                if self.is_punct(Punct::OrOr) {
                    self.bump();
                    let body = self.parse_closure_body()?;
                    Ok(Expr::Closure {
                        params: Vec::new(),
                        tuple: false,
                        body: self.px(body),
                    })
                } else if self.is_punct(Punct::Pipe) {
                    self.parse_closure()
                } else {
                    Err(self.err_at(
                        self.pos.saturating_sub(1),
                        "'move' wird nur bei 'async move { .. }' oder move-Closures unterstützt (teilmenge)",
                    ))
                }
            }
            _other => Err(self.err_at(
                self.pos.saturating_sub(1),
                "unerwartetes token",
            )),
        }
    }

    fn try_parse_mem_intrinsic(
        &mut self,
        first: &str,
        out: &mut Expr,
    ) -> Result<bool, ParseError> {
        let mut kind: String = String::new();
        let mut pre: usize = 0;
        if pre != 0 {
            return Ok(false);
        }
        if first == "size_of" || first == "align_of" || first == "needs_drop" {
            kind = first.to_string();
            if self.peek_punct(0) != Some(Punct::PathSep) || self.peek_punct(1) != Some(Punct::Lt) {
                return Ok(false);
            }
            pre = 2;
        } else if first == "mem" {
            if let Some(Tok::Ident(n0)) = self.tok_at(self.pos + 1) {
                if n0 == "size_of" || n0 == "align_of" || n0 == "needs_drop" {
                    kind = n0;
                }
            }
            if kind.is_empty()
                || self.peek_punct(0) != Some(Punct::PathSep)
                || self.peek_punct(2) != Some(Punct::PathSep)
                || self.peek_punct(3) != Some(Punct::Lt)
            {
                return Ok(false);
            }
            pre = 4;
        } else if first == "std" || first == "core" {
            let mut is_mem: bool = false;
            if let Some(Tok::Ident(n0)) = self.tok_at(self.pos + 1) {
                if n0 == "mem" {
                    is_mem = true;
                }
            }
            if let Some(Tok::Ident(n2)) = self.tok_at(self.pos + 3) {
                if n2 == "size_of" || n2 == "align_of" || n2 == "needs_drop" {
                    kind = n2;
                }
            }
            if !is_mem
                || kind.is_empty()
                || self.peek_punct(0) != Some(Punct::PathSep)
                || self.peek_punct(2) != Some(Punct::PathSep)
                || self.peek_punct(4) != Some(Punct::PathSep)
                || self.peek_punct(5) != Some(Punct::Lt)
            {
                return Ok(false);
            }
            pre = 6;
        } else {
            return Ok(false);
        }
        let mut tn: String = String::new();
        if let Some(Tok::Ident(n)) = self.tok_at(self.pos + pre) {
            tn = n.clone();
        }
        if kind == "needs_drop" {
            if tn.is_empty() {
                return Ok(false);
            }
            let mut inner: String = String::new();
            let mut has_gen: bool = false;
            if self.peek_punct(pre + 1) == Some(Punct::Lt) {
                if let Some(Tok::Ident(n1)) = self.tok_at(self.pos + pre + 2) {
                    inner = n1.clone();
                    has_gen = true;
                } else {
                    return Ok(false);
                }
                if self.peek_punct(pre + 3) == Some(Punct::Lt) {
                    return Err(self.err_here(
                        "needs_drop: verschachtelte generics nicht unterstützt",
                    ));
                }
            }
            let mut ci0: usize = 0;
            while ci0 < pre {
                self.bump();
                ci0 += 1;
            }
            self.bump();
            if has_gen {
                self.bump();
                self.bump();
                if self.peek_punct(0) == Some(Punct::Shr) {
                    self.bump();
                } else {
                    self.expect_punct(Punct::Gt, "'>' nach needs_drop-typ")?;
                    if self.peek_punct(0) == Some(Punct::Gt) {
                        self.bump();
                    }
                }
            } else {
                self.expect_punct(Punct::Gt, "'>' nach needs_drop-typ")?;
            }
            self.expect_punct(Punct::LParen, "'(' nach needs_drop")?;
            self.expect_punct(Punct::RParen, "')' nach needs_drop")?;
            let fname: String = format!("__needs_drop${}#{}", tn, inner);
            *out = Expr::Call {
                name: fname,
                args: Vec::new(),
            };
            return Ok(true);
        }
        if kind == "size_of" || kind == "align_of" {
            if self.peek_punct(pre) == Some(Punct::LBracket) {
                let mut esz: i64 = 0;
                let mut eal: i64 = 0;
                let mut eok: bool = false;
                if let Some(Tok::Ident(en0)) = self.tok_at(self.pos + pre + 1) {
                    let (s1, a1) = c_size_align_name(&en0);
                    if s1 > 0 {
                        esz = s1 as i64;
                        eal = a1 as i64;
                        eok = true;
                    }
                    if !eok {
                        let mut ri3: usize = 0;
                        while ri3 < self.repr_names.len() {
                            if self.repr_names[ri3] == en0 {
                                esz = self.repr_sizes[ri3];
                                eal = self.repr_aligns[ri3];
                                eok = true;
                            }
                            ri3 += 1;
                        }
                    }
                }
                let mut nlen: i64 = -1;
                if self.peek_punct(pre + 2) == Some(Punct::Semicolon) {
                    if let Some(Tok::Int(nv, _)) = self.tok_at(self.pos + pre + 3) {
                        nlen = nv;
                    }
                }
                if eok && nlen >= 0 && self.peek_punct(pre + 4) == Some(Punct::RBracket) {
                    let mut ci3: usize = 0;
                    while ci3 < pre {
                        self.bump();
                        ci3 += 1;
                    }
                    self.bump();
                    self.bump();
                    self.bump();
                    self.bump();
                    self.bump();
                    self.expect_punct(Punct::Gt, "'>' nach size_of/align_of-array")?;
                    self.expect_punct(Punct::LParen, "'(' nach size_of/align_of")?;
                    self.expect_punct(Punct::RParen, "')' nach size_of/align_of")?;
                    let mut val2: i64 = esz * nlen;
                    if kind == "align_of" {
                        val2 = eal;
                    }
                    *out = Expr::IntLit {
                        value: val2,
                        suffix: Ty::Unit,
                    };
                    return Ok(true);
                }
            }
            let mut ri: usize = 0;
            while ri < self.repr_names.len() {
                if self.repr_names[ri] == tn {
                    let mut val: i64 = self.repr_sizes[ri];
                    if kind == "align_of" {
                        val = self.repr_aligns[ri];
                    }
                    let mut ci2: usize = 0;
                    while ci2 < pre {
                        self.bump();
                        ci2 += 1;
                    }
                    self.bump();
                    self.expect_punct(Punct::Gt, "'>' nach size_of/align_of-typ")?;
                    self.expect_punct(Punct::LParen, "'(' nach size_of/align_of")?;
                    self.expect_punct(Punct::RParen, "')' nach size_of/align_of")?;
                    *out = Expr::IntLit {
                        value: val,
                        suffix: Ty::Unit,
                    };
                    return Ok(true);
                }
                ri += 1;
            }
        }
        if tn != "i32" && tn != "i64" && tn != "f32" && tn != "f64" && tn != "bool" {
            return Ok(false);
        }
        if self.peek_punct(pre + 1) != Some(Punct::Gt) || self.peek_punct(pre + 2) != Some(Punct::LParen) {
            return Ok(false);
        }
        let mut ci: usize = 0;
        while ci < pre {
            self.bump();
            ci += 1;
        }
        self.bump();
        self.expect_punct(Punct::Gt, "'>' nach size_of/align_of-typ")?;
        self.expect_punct(Punct::LParen, "'(' nach size_of/align_of")?;
        self.expect_punct(Punct::RParen, "')' nach size_of/align_of")?;
        let fname: String = format!("__{}${}", kind, tn);
        *out = Expr::Call {
            name: fname,
            args: Vec::new(),
        };
        return Ok(true);
    }

    fn parse_offset_of_tail(&mut self) -> Result<i64, ParseError> {
        self.expect_punct(Punct::Not, "'!'")?;
        self.expect_punct(Punct::LParen, "'(' nach offset_of!")?;
        let sn: String = self.ident()?;
        self.expect_punct(Punct::Comma, "',' in offset_of!")?;
        let mut segs: Vec<String> = Vec::new();
        loop {
            let seg0: String = self.ident()?;
            segs.push(seg0);
            if self.eat_punct(Punct::Dot) {
                continue;
            }
            break;
        }
        self.expect_punct(Punct::RParen, "')' nach offset_of!")?;
        let mut cur: String = sn;
        let mut off: i64 = 0;
        let mut ok: bool = true;
        let mut si: usize = 0;
        while si < segs.len() {
            let seg: String = segs[si].clone();
            let key: String = format!("{}\u{1}{}", cur, seg);
            let mut idx: i32 = -1;
            let mut i: usize = 0;
            while i < self.repr_fnames.len() {
                if self.repr_fnames[i] == key {
                    idx = i as i32;
                }
                i += 1;
            }
            if idx < 0 {
                ok = false;
                break;
            }
            let iu: usize = idx as usize;
            off += self.repr_foffs[iu];
            if si + 1 < segs.len() {
                let mut nxt: String = String::new();
                if iu < self.repr_fty.len() {
                    nxt = self.repr_fty[iu].clone();
                }
                if nxt.is_empty() {
                    ok = false;
                    break;
                }
                cur = nxt;
            }
            si += 1;
        }
        if !ok {
            return Err(self.err_here(
                "offset_of!: struct nicht repr(C) oder feld unbekannt",
            ));
        }
        Ok(off)
    }

    fn repr_val_of(&self, v: &str, size: bool) -> Option<Expr> {
        let mut sn: String = String::new();
        let mut i: usize = 0;
        while i < self.var_struct_keys.len() {
            if self.var_struct_keys[i] == v {
                sn = self.var_struct_vals[i].clone();
            }
            i += 1;
        }
        if sn.is_empty() {
            return None;
        }
        let mut si: i32 = -1;
        let mut j: usize = 0;
        while j < self.repr_names.len() {
            if self.repr_names[j] == sn {
                si = j as i32;
            }
            j += 1;
        }
        if si < 0 {
            return None;
        }
        let iu: usize = si as usize;
        let mut val: i64 = self.repr_sizes[iu];
        if !size {
            val = self.repr_aligns[iu];
        }
        Some(Expr::IntLit {
            value: val,
            suffix: Ty::Unit,
        })
    }

    fn parse_rc_cell_path(
        &mut self,
        hsegs: &Vec<String>,
        hsl: usize,
        out: &mut Expr,
    ) -> Result<bool, ParseError> {
        if hsl >= 2 && hsegs[hsl - 1] == "new" {
            let cname: String = hsegs[hsl - 2].clone();
            if cname == "Rc" || cname == "Arc" {
                self.expect_punct(Punct::LParen, "'(' nach Rc/Cell::new")?;
                let arg = self.parse_expr()?;
                self.expect_punct(Punct::RParen, "')' nach Rc/Cell::new")?;
                *out = Expr::Call {
                    name: String::from("\u{1}rc_new"),
                    args: vec![arg],
                };
                return Ok(true);
            }
            if cname == "Cell" || cname == "RefCell" || cname == "ManuallyDrop" {
                self.expect_punct(Punct::LParen, "'(' nach Rc/Cell::new")?;
                let arg = self.parse_expr()?;
                self.expect_punct(Punct::RParen, "')' nach Rc/Cell::new")?;
                *out = arg;
                return Ok(true);
            }
        }
        if hsl >= 2 && (hsegs[hsl - 1] == "clone" || hsegs[hsl - 1] == "strong_count") {
            let cname2: String = hsegs[hsl - 2].clone();
            if cname2 == "Rc" || cname2 == "Arc" {
                self.expect_punct(Punct::LParen, "'(' nach Rc::clone")?;
                if self.is_punct(Punct::Amp) {
                    self.bump();
                    self.eat_kw(Kw::Mut);
                }
                let arg2 = self.parse_expr()?;
                self.expect_punct(Punct::RParen, "')' nach Rc::clone")?;
                if hsegs[hsl - 1] == "strong_count" {
                    *out = Expr::Call {
                        name: String::from("\u{1}rc_count"),
                        args: vec![arg2],
                    };
                    return Ok(true);
                }
                *out = Expr::Call {
                    name: String::from("\u{1}rc_clone"),
                    args: vec![arg2],
                };
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn parse_addr_of_macro(&mut self, is_mut: bool) -> Result<Expr, ParseError> {
        self.bump();
        self.expect_punct(Punct::LParen, "'(' nach addr_of!")?;
        let place: Expr = self.parse_expr()?;
        self.expect_punct(Punct::RParen, "')' nach addr_of!")?;
        let mut pv: String = String::new();
        if let Expr::Var(v) = &place {
            pv = v.clone();
        }
        if !pv.is_empty() {
            let meth: String = if is_mut {
                format!("\u{1}addrMa:{}", pv)
            } else {
                format!("\u{1}addrA:{}", pv)
            };
            return Ok(Expr::MethodCall {
                var: pv,
                method: meth,
                args: Vec::new(),
            });
        }
        let mut fvar: String = String::new();
        let mut ffld: String = String::new();
        if let Expr::FieldGet { var, field } = &place {
            fvar = var.clone();
            ffld = field.clone();
        }
        if !fvar.is_empty() && !ffld.is_empty() {
            let meth2: String = if is_mut {
                format!("\u{1}addrFm:{}:{}", fvar, ffld)
            } else {
                format!("\u{1}addrF:{}:{}", fvar, ffld)
            };
            return Ok(Expr::MethodCall {
                var: fvar,
                method: meth2,
                args: Vec::new(),
            });
        }
        let mut ivar: String = String::new();
        let mut iidx: u32 = 0;
        if let Expr::Index { var, idx } = &place {
            ivar = var.clone();
            iidx = *idx;
        }
        if !ivar.is_empty() {
            let meth3: String = if is_mut {
                format!("\u{1}addrIm:{}:{}", ivar, iidx)
            } else {
                format!("\u{1}addrI:{}:{}", ivar, iidx)
            };
            return Ok(Expr::MethodCall {
                var: ivar,
                method: meth3,
                args: Vec::new(),
            });
        }
        let mut fivar: String = String::new();
        let mut fifld: String = String::new();
        let mut fiidx: u32 = 0;
        if let Expr::FieldIndex { var, field, idx } = &place {
            fivar = var.clone();
            fifld = field.clone();
            fiidx = *idx;
        }
        if !fivar.is_empty() && !fifld.is_empty() {
            let meth4: String = if is_mut {
                format!("\u{1}addrIFm:{}:{}:{}", fivar, fifld, fiidx)
            } else {
                format!("\u{1}addrIF:{}:{}:{}", fivar, fifld, fiidx)
            };
            return Ok(Expr::MethodCall {
                var: fivar,
                method: meth4,
                args: Vec::new(),
            });
        }
        let mut evar: String = String::new();
        let mut efld: String = String::new();
        let mut eidx: u32 = 0;
        if let Expr::ElemField { var, idx, field } = &place {
            evar = var.clone();
            eidx = *idx;
            efld = field.clone();
        }
        if !evar.is_empty() && !efld.is_empty() {
            let meth5: String = if is_mut {
                format!("\u{1}addrEFm:{}:{}:{}", evar, efld, eidx)
            } else {
                format!("\u{1}addrEF:{}:{}:{}", evar, efld, eidx)
            };
            return Ok(Expr::MethodCall {
                var: evar,
                method: meth5,
                args: Vec::new(),
            });
        }
        let mut dvar: String = String::new();
        let mut dfld: String = String::new();
        let mut didx: u32 = 0;
        let mut dsub: String = String::new();
        if let Expr::FieldElemField { var, field, idx, subfield } = &place {
            dvar = var.clone();
            dfld = field.clone();
            didx = *idx;
            dsub = subfield.clone();
        }
        if !dvar.is_empty() && !dfld.is_empty() && !dsub.is_empty() {
            let meth6: String = if is_mut {
                format!("\u{1}addrFFm:{}:{}:{}:{}", dvar, dfld, didx, dsub)
            } else {
                format!("\u{1}addrFF:{}:{}:{}:{}", dvar, dfld, didx, dsub)
            };
            return Ok(Expr::MethodCall {
                var: dvar,
                method: meth6,
                args: Vec::new(),
            });
        }
        Err(self.err_here(
            "addr_of!/addr_of_mut!: derzeit nur variablen, struct-felder, vec-/feld-indizes und element-felder unterstuetzt",
        ))
    }

    fn first_generic_ty_name(&self) -> String {
        let mut out: String = String::new();
        let mut depth: i32 = 0;
        let mut i: usize = self.pos;
        let lim: usize = self.pos + 32;
        while i < self.toks.len() && i < lim {
            let t0: TokPos = self.toks[i].clone();
            match t0.tok {
                Tok::Ident(n) => {
                    if depth == 0 {
                        out = n.clone();
                    }
                }
                Tok::Punct(Punct::Lt) => depth += 1,
                Tok::Punct(Punct::Gt) => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                Tok::Punct(Punct::Comma) => {
                    if depth == 0 {
                        break;
                    }
                }
                Tok::Punct(Punct::PathSep) => {}
                Tok::Punct(Punct::Amp) => {}
                _ => {}
            }
            i += 1;
        }
        out
    }

    fn suffix_literal_expr(&mut self, e: Expr, ty: Ty) -> Expr {
        let mut out: Expr = e.clone();
        if let Expr::IntLit { value, suffix } = &e {
            if *suffix == Ty::Unit {
                out = Expr::IntLit {
                    value: *value,
                    suffix: ty,
                };
            }
        } else if let Expr::FloatLit { value, suffix } = &e {
            if *suffix == Ty::Unit {
                out = Expr::FloatLit {
                    value: *value,
                    suffix: ty,
                };
            }
        } else if let Expr::Unary { op, expr } = &e {
            let inner: Expr = self.exprs[*expr as usize].clone();
            let ni: Expr = self.suffix_literal_expr(inner, ty);
            let nid: u32 = self.px(ni);
            let op0: UnOp = *op;
            out = Expr::Unary {
                op: op0,
                expr: nid,
            };
        }
        out
    }

    fn parse_primary_ident(
        &mut self,
        name: String,
        start_pos: usize,
    ) -> Result<Expr, ParseError> {
        let mut mi: Expr = Expr::Unreachable;
        if self.try_parse_mem_intrinsic(&name, &mut mi)? {
            return Ok(mi);
        }
        if name == "offset_of" && self.is_punct(Punct::Not) {
            let off: i64 = self.parse_offset_of_tail()?;
            return Ok(Expr::IntLit {
                value: off,
                suffix: Ty::Unit,
            });
        }
        if (name == "addr_of" || name == "addr_of_mut") && self.is_punct(Punct::Not) {
            return self.parse_addr_of_macro(name == "addr_of_mut");
        }
        let entry_pos: usize = self.pos;
        if name == "async" {
            let mut is_move: bool = false;
            if self.is_kw(Kw::Move) {
                is_move = true;
            }
            if is_move {
                self.bump();
            }
            if self.is_punct(Punct::LBrace) {
                self.async_depth += 1;
                let body: Vec<Stmt> = self.parse_block_tail(true)?;
                self.async_depth -= 1;
                return Ok(Expr::AsyncBlock { body });
            }
            let _ = start_pos;
            return Err(self.err_here(
                "'async' wird nur als 'async { ausdruck }' bzw. 'async move { ausdruck }' unterstützt (teilmenge)",
            ));
        }
        if name == "join" && self.is_punct(Punct::Not) {
            self.bump();
            self.expect_punct(Punct::LParen, "'('")?;
            let mut items: Vec<u32> = Vec::new();
            if !self.is_punct(Punct::RParen) {
                loop {
                    let mut e: Expr = self.parse_expr()?;
                    let mut is_ab: bool = false;
                    let mut ab_body: Vec<Stmt> = Vec::new();
                    if let Expr::AsyncBlock { body } = &e {
                        ab_body = body.clone();
                        is_ab = true;
                    }
                    if is_ab {
                        let body0: Vec<Stmt> = ab_body;
                        let mut ret_ty: Ty = Ty::I32;
                        let nb0: usize = body0.len();
                        if nb0 > 0 {
                            let last0: Stmt = body0[nb0 - 1].clone();
                            if let Stmt::Tail { expr } = last0 {
                                let te: Expr = *expr;
                                let te_i: Expr = te.clone();
                                if let Expr::IntLit { suffix, .. } = te_i {
                                    if suffix == Ty::I64 || suffix == Ty::F32 || suffix == Ty::F64 {
                                        ret_ty = suffix;
                                    }
                                }
                                let te_f: Expr = te.clone();
                                if let Expr::FloatLit { suffix, .. } = te_f {
                                    if suffix == Ty::F64 {
                                        ret_ty = Ty::F64;
                                    } else {
                                        ret_ty = Ty::F32;
                                    }
                                }
                                let te_b: Expr = te.clone();
                                if let Expr::BoolLit(_) = te_b {
                                    ret_ty = Ty::Bool;
                                }
                                let te_s: Expr = te.clone();
                                if let Expr::StrLit { .. } = te_s {
                                    return Err(self.err_here(
                                        "async-Block als Task: skalare rückgabe (i32/i64/f32/f64/bool) nötig",
                                    ));
                                }
                            }
                        }
                        let mut locals: Vec<String> = Vec::new();
                        let mut fvars: Vec<String> = Vec::new();
                        let mut fwrites: Vec<String> = Vec::new();
                        self.ab_free_stmts(&body0, &mut locals, &mut fvars, &mut fwrites);
                        if !fwrites.is_empty() {
                            let wn: String = fwrites[0].clone();
                            return Err(self.err_here(&format!(
                                "async-Block als Task kann äußere variable '{wn}' nicht mutieren (nur lesen)"
                            )));
                        }
                        let mut abparams: Vec<Param> = Vec::new();
                        let mut abargs: Vec<Expr> = Vec::new();
                        let mut fvi: usize = 0;
                        while fvi < fvars.len() {
                            let vn: String = fvars[fvi].clone();
                            fvi += 1;
                            abparams.push(Param {
                                name: vn.clone(),
                                ty: Ty::I32,
                                vec_elem: Ty::Unit,
                                vec_name: String::new(),
                                ty_name: String::new(),
                                opt_elem: Ty::Unit,
                                opt_name: String::new(),
                                mutable: false,
                                mut_ref: false,
                                by_ref: false,
                            });
                            abargs.push(Expr::Var(vn));
                        }
                        let bname: String = format!("__ab${}", self.trait_methods.len());
                        self.trait_methods.push(FuncDecl {
                            name: bname.clone(),
                            module: String::new(),
                            vis_pub: false,
            vis_scope: String::new(),
                            tparams: Vec::new(),
                            bound_names: Vec::new(),
                            bound_traits: Vec::new(),
                            const_names: Vec::new(),
                            const_vals: Vec::new(),
                            impl_tparams: Vec::new(),
                            impl_args: Vec::new(),
                            export: false,
                            params: abparams,
                            ret: ret_ty,
                            ret_name: String::new(),
                            ret_gen: Vec::new(),
                            ret_opt: Ty::Unit,
                            ret_opt_name: String::new(),
                            ret_opt_tuple: Vec::new(),
                            ret_vec: Ty::Unit,
                            ret_vec_name: String::new(),
                            ret_tuple: Vec::new(),
                            ret_res: false,
                            ret_ok: PayloadTy::Unit,
                            ret_err: PayloadTy::Unit,
                            has_self: false,
                            self_mut: false,
                            is_async: true,
                            is_const: false,
                            body: body0,
                        });
                        e = Expr::Call { name: bname, args: abargs };
                    }
                    items.push(self.px(e));
                    if self.eat_punct(Punct::Comma) {
                        if self.is_punct(Punct::RParen) {
                            break;
                        }
                        continue;
                    }
                    break;
                }
            }
            self.expect_punct(Punct::RParen, "')'")?;
            return Ok(Expr::Join { items });
        }
        if name == "Ordering" && self.is_punct(Punct::PathSep) {
            self.bump();
            let vname: String = self.ident()?;
            let mut tag: i64 = 0;
            if vname == "Less" {
                tag = -1;
            } else if vname == "Greater" {
                tag = 1;
            } else if vname != "Equal" {
                return Err(self.err_here(
                    "Ordering unterstützt nur Less/Equal/Greater",
                ));
            }
            return Ok(Expr::IntLit {
                value: tag,
                suffix: Ty::Unit,
            });
        }
        if name == "unreachable" && self.is_punct(Punct::Not) {
            self.bump();
            self.expect_punct(Punct::LParen, "'(' nach unreachable")?;
            self.skip_macro_tail()?;
            return Ok(Expr::Unreachable);
        }
        if name == "vec" && self.is_punct(Punct::Not) && self.peek_punct(1) == Some(Punct::LBracket) {
            self.bump();
            self.bump();
            let mut items: Vec<Expr> = Vec::new();
            loop {
                if self.is_punct(Punct::RBracket) {
                    self.bump();
                    break;
                }
                let first0 = self.parse_expr()?;
                let first_e = self.deref_marker_unwrap(first0);
                if self.eat_punct(Punct::Semicolon) {
                    let count = self.parse_expr()?;
                    self.expect_punct(Punct::RBracket, "']' nach vec!")?;
                    return Ok(Expr::VecRepeat {
                        elem: self.px(first_e),
                        count: self.px(count),
                    });
                }
                items.push(first_e);
                if self.eat_punct(Punct::Comma) {
                    if self.is_punct(Punct::RBracket) {
                        self.bump();
                        break;
                    }
                    continue;
                }
                self.expect_punct(Punct::RBracket, "']' nach vec!")?;
                break;
            }
            return Ok(Expr::VecLit { items });
        }
        if (name == "assert" || name == "assert_eq" || name == "assert_ne")
            && self.is_punct(Punct::Not)
        {
            self.bump();
            self.expect_punct(Punct::LParen, "'(' nach assert")?;
            let first: Expr = self.parse_expr()?;
            if name == "assert" {
                if self.eat_punct(Punct::Comma) {
                    self.skip_macro_tail()?;
                } else {
                    self.expect_punct(Punct::RParen, "')' nach assert")?;
                }
                let ce = Expr::Unary {
                    op: UnOp::Not,
                    expr: self.px(first),
                };
                return Ok(self.assert_trap_expr(ce));
            }
            self.expect_punct(Punct::Comma, "',' nach assert-operand")?;
            let second: Expr = self.parse_expr()?;
            if self.eat_punct(Punct::Comma) {
                self.skip_macro_tail()?;
            } else {
                self.expect_punct(Punct::RParen, "')' nach assert")?;
            }
            let eq = Expr::Binary {
                op: BinOp::Eq,
                lhs: self.px(first),
                rhs: self.px(second),
            };
            if name == "assert_ne" {
                return Ok(self.assert_trap_expr(eq));
            }
            let ce2 = Expr::Unary {
                op: UnOp::Not,
                expr: self.px(eq),
            };
            return Ok(self.assert_trap_expr(ce2));
        }
        if (name == "panic" || name == "todo" || name == "unimplemented")
            && self.is_punct(Punct::Not)
        {
            self.bump();
            self.expect_punct(Punct::LParen, "'(' nach panic")?;
            self.skip_macro_tail()?;
            return Ok(Expr::Unreachable);
        }
        if name == "matches" && self.is_punct(Punct::Not) {
            return self.parse_matches_macro();
        }
        if name == "format" && self.is_punct(Punct::Not) {
            return self.parse_format_macro();
        }
        if (name == "print" || name == "println") && self.is_punct(Punct::Not) {
            return self.parse_print_macro(name == "println");
        }
        if (name == "write" || name == "writeln") && self.is_punct(Punct::Not) {
            return self.parse_write_macro(name == "writeln");
        }
        if name == "cfg" && self.is_punct(Punct::Not) {
            return self.parse_cfg_macro();
        }
        if name == "String" && self.is_punct(Punct::PathSep) {
            let mut m: String = String::new();
            if let Some(Tok::Ident(mm)) = self.tok_at(self.pos + 1) {
                m = mm;
            }
            if m == "new" {
                self.bump();
                self.bump();
                self.expect_punct(Punct::LParen, "'(' nach String::new")?;
                self.expect_punct(Punct::RParen, "')' nach String::new")?;
                return Ok(Expr::StrLit {
                    value: String::new(),
                });
            }
            if m == "with_capacity" || m == "with_cap" {
                self.bump();
                self.bump();
                self.expect_punct(Punct::LParen, "'(' nach String::with_capacity")?;
                let _cap = self.parse_expr()?;
                self.expect_punct(Punct::RParen, "')' nach String::with_capacity")?;
                return Ok(Expr::StrLit {
                    value: String::new(),
                });
            }
            if m == "from" {
                self.bump();
                self.bump();
                self.expect_punct(Punct::LParen, "'(' nach String::from")?;
                let e = self.parse_expr()?;
                self.eat_punct(Punct::Comma);
                self.expect_punct(Punct::RParen, "')' nach String::from")?;
                return match e {
                    Expr::StrLit { .. } => Ok(e),
                    _ => Err(self.err_here(
                        "String::from nur mit string-literal unterstützt",
                    )),
                };
            }
        }
        if name == "None" {
            return Ok(Expr::OptLit {
                some: false,
                arg: NO_EXPR,
            });
        }
        if name == "Some" && self.is_punct(Punct::LParen) {
            self.bump();
            let arg0 = self.parse_expr()?;
            let arg = self.deref_marker_unwrap(arg0);
            self.expect_punct(Punct::RParen, "')'")?;
            let arg_id = self.px(arg);
            return Ok(Expr::OptLit {
                some: true,
                arg: arg_id,
            });
        }
        if (name == "Ok" || name == "Err") && self.is_punct(Punct::LParen) {
            self.bump();
            if self.is_punct(Punct::LParen) && self.peek_punct(1) == Some(Punct::RParen) {
                self.bump();
                self.bump();
                self.expect_punct(Punct::RParen, "')'")?;
                return Ok(Expr::ResLit {
                    ok: name == "Ok",
                    arg: NO_EXPR,
                });
            }
            let arg0 = self.parse_expr()?;
            let arg = self.deref_marker_unwrap(arg0);
            self.expect_punct(Punct::RParen, "')'")?;
            let arg_id = self.px(arg);
            return Ok(Expr::ResLit {
                ok: name == "Ok",
                arg: arg_id,
            });
        }
        if (name == "HashMap" || name == "HashSet" || name == "BTreeMap" || name == "BTreeSet" || name == "std" || name == "collections" || name == "Rc" || name == "Arc" || name == "Cell" || name == "RefCell" || name == "rc" || name == "sync" || name == "cell" || name == "borrow" || name == "Cow" || name == "borrow" || name == "ManuallyDrop")
            && self.is_punct(Punct::PathSep)
        {
            let mut hsegs: Vec<String> = vec![name.clone()];
            while self.is_punct(Punct::PathSep) {
                self.bump();
                if self.is_punct(Punct::Lt) {
                    self.bump();
                    self.skip_generic_args()?;
                    break;
                }
                hsegs.push(self.ident()?);
            }
            let hsl = hsegs.len();
            if hsl >= 2
                && hsegs[hsl - 1] == "new"
                && (hsegs[hsl - 2] == "HashMap" || hsegs[hsl - 2] == "HashSet" || hsegs[hsl - 2] == "BTreeMap" || hsegs[hsl - 2] == "BTreeSet")
            {
                self.expect_punct(Punct::LParen, "'(' nach HashMap::new")?;
                self.expect_punct(Punct::RParen, "')' nach HashMap::new")?;
                return Ok(Expr::VecNew {
                    elem: Ty::Unit,
                    name: String::new(),
                    cap: self.px(Expr::IntLit {
                        value: 0,
                        suffix: Ty::Unit,
                    }),
                });
            }
            let mut rce: Expr = Expr::Unreachable;
            if self.parse_rc_cell_path(&hsegs, hsl, &mut rce)? {
                return Ok(rce);
            }
            if hsl >= 2 && hsegs[hsl - 1] == "into_inner" && hsegs[hsl - 2] == "ManuallyDrop" {
                self.expect_punct(Punct::LParen, "'(' nach ManuallyDrop::into_inner")?;
                let iarg = self.parse_expr()?;
                self.expect_punct(Punct::RParen, "')' nach ManuallyDrop::into_inner")?;
                return Ok(iarg);
            }
            if hsl >= 2 && (hsegs[hsl - 1] == "Owned" || hsegs[hsl - 1] == "Borrowed") && hsegs[hsl - 2] == "Cow" {
                self.expect_punct(Punct::LParen, "'(' nach Cow::Owned")?;
                if self.is_punct(Punct::Amp) {
                    self.bump();
                    self.eat_kw(Kw::Mut);
                }
                let carg = self.parse_expr()?;
                self.expect_punct(Punct::RParen, "')' nach Cow::Owned")?;
                return Ok(carg);
            }
            self.pos = entry_pos;
        }
        if vec_like_name(&name)
            && self.is_punct(Punct::PathSep)
            && matches!(self.tok_at(self.pos + 1), Some(Tok::Ident(n)) if n == "new" || n == "with_capacity" || n == "with_cap")
        {
            let mut mname: String = String::new();
            if let Some(Tok::Ident(n)) = self.tok_at(self.pos + 1) {
                mname = n.clone();
            }
            self.bump();
            self.bump();
            self.expect_punct(Punct::LParen, "'(' nach Vec-konstruktor")?;
            if mname == "new" {
                self.expect_punct(Punct::RParen, "')' nach Vec::new")?;
                return Ok(Expr::VecNew {
                    elem: Ty::Unit,
                    name: String::new(),
                    cap: self.px(Expr::IntLit {
                        value: 0,
                        suffix: Ty::Unit,
                    }),
                });
            }
            let cap = self.parse_expr()?;
            self.expect_punct(Punct::RParen, "')' nach Vec::with_capacity")?;
            return Ok(Expr::VecNew {
                elem: Ty::Unit,
                name: String::new(),
                cap: self.px(cap),
            });
        }
        if name == "Vec" && self.is_punct(Punct::Lt) {
            self.expect_punct(Punct::Lt, "'<'")?;
            let (elem, vname) = self.parse_vec_elem2()?;
            self.expect_punct(Punct::Gt, "'>'")?;
            self.expect_punct(Punct::PathSep, "'::' nach Vec<...>")?;
            let m = self.ident()?;
            if m != "with_cap" && m != "with_capacity" {
                return Err(self.err_here(&format!(
                    "unbekannte vec-methode '{m}' (erlaubt: 'with_cap'/'with_capacity' als konstruktor)"
                )));
            }
            self.expect_punct(Punct::LParen, "'('")?;
            let cap = self.parse_expr()?;
            self.expect_punct(Punct::RParen, "')'")?;
            return Ok(Expr::VecNew {
                elem,
                name: vname,
                cap: self.px(cap),
            });
        }
        let mut tf_name: String = String::new();
        let mut tf_src_ty: Ty = Ty::Unit;
        if self.is_punct(Punct::PathSep) && self.peek_punct(1) == Some(Punct::Lt) {
            self.bump();
            self.bump();
            let tf_first: String = self.first_generic_ty_name();
            if let Some(tfi) = parse_type_name(&tf_first) {
                tf_src_ty = tfi;
            }
            let mut cvals: Vec<i64> = Vec::new();
            let mut is_int: bool = false;
            if let Some(Tok::Int(v, _)) = self.tok_at(self.pos) {
                cvals.push(v);
                is_int = true;
                self.bump();
                while self.eat_punct(Punct::Comma) {
                    if let Some(Tok::Int(v2, _)) = self.tok_at(self.pos) {
                        cvals.push(v2);
                        self.bump();
                    } else {
                        return Err(self.err_here("const-argument (int) nach ',' erwartet"));
                    }
                }
            }
            if !is_int {
                self.skip_generic_args()?;
            } else {
                self.expect_punct(Punct::Gt, "'>' nach const-argument")?;
                let mut reqn: String = format!("__const_freq#{}", name);
                let mut iname: String = name.clone();
                let mut cvi: usize = 0;
                while cvi < cvals.len() {
                    let vv: i64 = cvals[cvi];
                    reqn = format!("{reqn}#{vv}");
                    iname = format!("{iname}${vv}");
                    cvi += 1;
                }
                self.synth_structs.push(StructDecl {
                    derive_mask: 0,
                    name: reqn,
                    tparams: Vec::new(),
                    const_names: Vec::new(),
                    field_arr: Vec::new(),
                    fields: Vec::new(),
                    field_names: Vec::new(),
                    field_tys: Vec::new(),
                    field_custom: Vec::new(),
                    field_custom_flat: Vec::new(),
                    field_vec: Vec::new(),
                    field_vec_name: Vec::new(),
                    field_opt_elem: Vec::new(),
                    field_opt_name: Vec::new(),
                });
                tf_name = iname;
            }
        }
        if self.is_punct(Punct::LParen) {
            self.bump();
            let mut args: Vec<Expr> = Vec::new();
            if !self.is_punct(Punct::RParen) {
                loop {
                    args.push(self.parse_arg_expr()?);
                    if self.eat_punct(Punct::Comma) {
                        if self.is_punct(Punct::RParen) {
                            break;
                        }
                        continue;
                    }
                    break;
                }
            }
            self.expect_punct(Punct::RParen, "')'")?;
            let mut cname: String = name.clone();
            if tf_name != "" {
                cname = tf_name.clone();
            } else if let Some(target) = self.use_lookup(&name) {
                cname = target;
            }
            let mut cidx: i32 = -1;
            let mut ci0: usize = 0;
            while ci0 < self.clo_names.len() {
                if self.clo_names[ci0] == cname {
                    cidx = ci0 as i32;
                }
                ci0 += 1;
            }
            if cidx >= 0 {
                let ciu: usize = cidx as usize;
                let off: usize = self.clo_poff[ciu] as usize;
                let mut endp: usize = self.clo_params.len();
                if ciu + 1 < self.clo_poff.len() {
                    endp = self.clo_poff[ciu + 1] as usize;
                }
                let np: usize = endp - off;
                if np != args.len() {
                    return Err(self.err_here(
                        "closure nur als argument von 'Option::map(..)' unterstützt (falsche argumentzahl)",
                    ));
                }
                if np == args.len() {
                    let body_id: u32 = self.clo_body[ciu];
                    let mut blk: Vec<Stmt> = Vec::new();
                    let mut ai: usize = 0;
                    while ai < np {
                        let pname: String = self.clo_params[off + ai].clone();
                        let a0: Expr = args[ai].clone();
                        blk.push(Stmt::Let {
                            name: pname,
                            mutable: false,
                            ty: None,
                            ty_name: None,
                            vec_elem: None,
                            vec_name: String::new(),
                            opt_elem: None,
                            opt_name: String::new(),
                            init: Box::new(a0),
                            init_has: true,
                        });
                        ai += 1;
                    }
                    let bd: Expr = self.exprs[body_id as usize].clone();
                    blk.push(Stmt::Tail { expr: Box::new(bd) });
                    return Ok(Expr::Block { body: blk });
                }
            }
            if args.len() == 1 && (name == "size_of_val" || name == "align_of_val") {
                let mut vn: String = String::new();
                let a0v: Expr = args[0].clone();
                match &a0v {
                    Expr::Var(v) => {
                        vn = v.clone();
                    }
                    _ => {}
                }
                if !vn.is_empty() {
                    let mut isz: bool = false;
                    if name == "size_of_val" {
                        isz = true;
                    }
                    let rv: Option<Expr> = self.repr_val_of(&vn, isz);
                    if let Some(iv) = rv {
                        return Ok(iv);
                    }
                }
            }
            if (name == "transmute" || cname == "transmute") && tf_src_ty != Ty::Unit && args.len() == 1 {
                let a0m: Expr = args[0].clone();
                let a1m: Expr = self.suffix_literal_expr(a0m, tf_src_ty);
                args[0] = a1m;
            }
            return Ok(Expr::Call {
                name: cname,
                args,
            });
        }
        if self.is_punct(Punct::PathSep) {
            let mut segs: Vec<String> = vec![name.clone()];
            let mut path_src_ty: Ty = Ty::Unit;
            while self.is_punct(Punct::PathSep) {
                self.bump();
                if self.is_punct(Punct::Lt) {
                    self.bump();
                    let tf_first2: String = self.first_generic_ty_name();
                    if let Some(tfi2) = parse_type_name(&tf_first2) {
                        path_src_ty = tfi2;
                    }
                    self.skip_generic_args()?;
                    break;
                }
                segs.push(self.ident()?);
            }
            if segs.len() >= 2 && segs[0] != "crate" && segs[0] != "self" && segs[0] != "super" {
                let head: String = segs[0].clone();
                let mut is_ty: bool = false;
                if self.struct_names.iter().any(|n| *n == head) {
                    is_ty = true;
                }
                if self.enum_names.iter().any(|n| *n == head) {
                    is_ty = true;
                }
                if !is_ty {
                    if let Some(tp) = self.use_lookup(&head) {
                        let mut ns: Vec<String> = Vec::new();
                        for part in tp.split("::") {
                            ns.push(part.to_string());
                        }
                        let mut k2: usize = 1;
                        while k2 < segs.len() {
                            ns.push(segs[k2].clone());
                            k2 += 1;
                        }
                        segs = ns;
                    }
                }
            }
            let last_p: String = segs.last().cloned().unwrap_or_default();
            if last_p == "offset_of" && self.is_punct(Punct::Not) {
                let off: i64 = self.parse_offset_of_tail()?;
                return Ok(Expr::IntLit {
                    value: off,
                    suffix: Ty::Unit,
                });
            }
            if (last_p == "addr_of" || last_p == "addr_of_mut") && self.is_punct(Punct::Not) {
                return self.parse_addr_of_macro(last_p == "addr_of_mut");
            }
            let mut struct_variant = false;
            if segs.len() >= 2 {
                let en = segs[segs.len() - 2].clone();
                let vn = segs[segs.len() - 1].clone();
                let esf_key0: String = format!("{}\u{1}{}", en, vn);
                struct_variant = self.esf_keys.contains(&esf_key0);
            }
            let ename0 = if segs.len() >= 2 {
                segs[segs.len() - 2].clone()
            } else {
                String::new()
            };
            let ext_variant = !struct_variant
                && !ename0.is_empty()
                && !self.enum_names.contains(&ename0)
                && self.is_punct(Punct::LBrace)
                && matches!(self.tok_at(self.pos + 1), Some(Tok::Ident(_)))
                && matches!(self.tok_at(self.pos + 2), Some(Tok::Punct(Punct::Colon)));
            if (struct_variant || ext_variant) && self.is_punct(Punct::LBrace) {
                self.bump();
                let mut field_names: Vec<String> = Vec::new();
                let mut field_vals: Vec<Expr> = Vec::new();
                if !self.is_punct(Punct::RBrace) {
                    loop {
                        if self.is_punct(Punct::RBrace) {
                            break;
                        }
                        let fname = self.ident()?;
                        let value = self.parse_field_value_or_shorthand(fname.clone())?;
                        field_names.push(fname);
                        field_vals.push(value);
                        if self.eat_punct(Punct::Comma) {
                            continue;
                        }
                        break;
                    }
                }
                self.expect_punct(Punct::RBrace, "'}'")?;
                let last = segs.last().cloned().unwrap_or_default();
                let ename = if segs.len() >= 2 {
                    segs[segs.len() - 2].clone()
                } else {
                    String::new()
                };
                let mut order: Vec<String> = Vec::new();
                let mut order_ok: bool = false;
                let esf_key1: String = format!("{}\u{1}{}", ename, last);
                let mut esf_ei: usize = self.esf_keys.len();
                let mut esf_k: usize = 0;
                while esf_k < self.esf_keys.len() {
                    if self.esf_keys[esf_k] == esf_key1 {
                        esf_ei = esf_k;
                    }
                    esf_k += 1;
                }
                if esf_ei < self.esf_keys.len() {
                    let esf_s0: u32 = self.esf_fields_off[esf_ei];
                    let mut esf_s1: u32 = self.esf_fields_flat.len() as u32;
                    if esf_ei + 1 < self.esf_fields_off.len() {
                        let esf_nx: u32 = self.esf_fields_off[esf_ei + 1];
                        esf_s1 = esf_nx;
                    }
                    let mut esf_oi: u32 = esf_s0;
                    while esf_oi < esf_s1 {
                        let esf_name: String = self.esf_fields_flat[esf_oi as usize].clone();
                        order.push(esf_name);
                        esf_oi += 1;
                    }
                    order_ok = true;
                }
                let mut args: Vec<Expr> = Vec::new();
                if order_ok {
                    if field_vals.len() != order.len() {
                        return Err(self.err_here(&format!(
                            "variante '{ename}::{last}': {} felder erwartet, {} angegebene",
                            order.len(),
                            field_vals.len()
                        )));
                    }
                    for n in order.iter() {
                        let mut pos: usize = field_names.len();
                        let mut fj: usize = 0;
                        while fj < field_names.len() {
                            let fn_: String = field_names[fj].clone();
                            if fn_ == *n {
                                pos = fj;
                            }
                            fj += 1;
                        }
                        if pos >= field_vals.len() {
                            return Err(self.err_here(&format!("feld '{n}' fehlt")));
                        }
                        let vv: Expr = field_vals[pos].clone();
                        args.push(vv);
                    }
                } else {
                    let mut fi2: usize = 0;
                    while fi2 < field_vals.len() {
                        let fv: Expr = field_vals[fi2].clone();
                        args.push(fv);
                        fi2 += 1;
                    }
                }
                return Ok(Expr::EnumLit {
                    name: ename,
                    variant: last,
                    args,
                });
            }
            let mut args: Vec<Expr> = Vec::new();
            let has_args = self.is_punct(Punct::LParen);
            if has_args {
                self.bump();
                if !self.is_punct(Punct::RParen) {
                    loop {
                        args.push(self.parse_arg_expr()?);
                        if self.eat_punct(Punct::Comma) {
                            if self.is_punct(Punct::RParen) {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect_punct(Punct::RParen, "')'")?;
            }
            let last = segs.last().cloned().unwrap_or_default();
            if last == "transmute" && path_src_ty != Ty::Unit && args.len() == 1 {
                let a0p: Expr = args[0].clone();
                let a1p: Expr = self.suffix_literal_expr(a0p, path_src_ty);
                args[0] = a1p;
            }
            if has_args && args.len() == 1 && (last == "size_of_val" || last == "align_of_val") {
                let mut vn: String = String::new();
                let a0v: Expr = args[0].clone();
                match &a0v {
                    Expr::Var(v) => {
                        vn = v.clone();
                    }
                    _ => {}
                }
                if !vn.is_empty() {
                    let mut isz: bool = false;
                    if last == "size_of_val" {
                        isz = true;
                    }
                    let rv: Option<Expr> = self.repr_val_of(&vn, isz);
                    if let Some(iv) = rv {
                        return Ok(iv);
                    }
                }
            }
            if segs.len() == 2 && !has_args {
                let mut pc_num: i64 = 0;
                let mut pc_fnum: f64 = 0.0;
                let mut pc_ty: Ty = Ty::Unit;
                let mut pc_isf: bool = false;
                let mut pc_has: bool = false;
                prim_const_lit(
                    &segs[0], &segs[1], &mut pc_num, &mut pc_fnum,
                    &mut pc_ty, &mut pc_isf, &mut pc_has,
                );
                if pc_has {
                    if pc_isf {
                        return Ok(Expr::FloatLit {
                            value: pc_fnum,
                            suffix: pc_ty,
                        });
                    }
                    return Ok(Expr::IntLit {
                        value: pc_num,
                        suffix: pc_ty,
                    });
                }
            }
            if segs.len() >= 2 {
                let ek: String = segs[segs.len() - 2].clone();
                let ev: String = segs[segs.len() - 1].clone();
                if ek == "ErrorKind" {
                    let mut kv: i64 = 4;
                    if ev == "NotFound" {
                        kv = 0;
                    }
                    if ev == "PermissionDenied" {
                        kv = 1;
                    }
                    if ev == "AlreadyExists" {
                        kv = 2;
                    }
                    if ev == "InvalidInput" {
                        kv = 3;
                    }
                    if ev == "Unsupported" {
                        kv = 5;
                    }
                    return Ok(Expr::IntLit {
                        value: kv,
                        suffix: Ty::Unit,
                    });
                }
            }
            if segs.len() == 2
                && (segs[0] == "crate" || segs[0] == "self" || segs[0] == "super")
            {
                if has_args {
                    return Ok(Expr::Call {
                        name: last,
                        args,
                    });
                }
                return Ok(Expr::Var(last));
            }
            if segs.len() == 2 && !has_args {
                let qc: String = format!("{}::{}", segs[0], segs[1]);
                if self.is_known_const(&qc) {
                    return Ok(Expr::Var(qc));
                }
            }
            if segs.len() == 2 && last == "default" && has_args && args.is_empty() {
                let call_name = format!("{}::{}", segs[0], segs[1]);
                return Ok(Expr::Call {
                    name: call_name,
                    args,
                });
            }
            if segs.len() == 2 {
                let call_name = format!("{}::{}", segs[0], segs[1]);
                if call_name == "Duration::ZERO"
                    || call_name == "Duration::MAX"
                    || call_name == "SystemTime::UNIX_EPOCH"
                {
                    return Ok(Expr::Call {
                        name: call_name,
                        args,
                    });
                }
                if has_args && call_name == "Duration::try_from_secs_f64" {
                    return Ok(Expr::Call {
                        name: String::from("__wrs_dur_try_secs_f64"),
                        args,
                    });
                }
                if has_args && call_name == "Duration::try_from_secs_f32" {
                    return Ok(Expr::Call {
                        name: String::from("__wrs_dur_try_secs_f32"),
                        args,
                    });
                }
                if has_args && call_name == "Duration::from_secs_f64" {
                    return Ok(Expr::Call {
                        name: String::from("__wrs_dur_from_secs_f64"),
                        args,
                    });
                }
                if has_args && call_name == "Duration::from_secs_f32" {
                    return Ok(Expr::Call {
                        name: String::from("__wrs_dur_from_secs_f32"),
                        args,
                    });
                }
                let known_method = self.methods.iter().any(|n| *n == call_name);
                let known_enum = self.enum_names.iter().any(|n| *n == segs[0]);
                if known_method || (!known_enum && has_args) {
                    if call_name == "fs::canonicalize" {
                        self.saw_canonicalize = true;
                    }
                    if call_name == "env::var" {
                        self.saw_env_var = true;
                    }
                    return Ok(Expr::Call {
                        name: call_name,
                        args,
                    });
                }
                return Ok(Expr::EnumLit {
                    name: segs[0].clone(),
                    variant: last,
                    args,
                });
            }
            let second = segs[segs.len() - 2].clone();
            let is_enum_second = self.enum_names.iter().any(|n| *n == second);
            if is_enum_second {
                return Ok(Expr::EnumLit {
                    name: second,
                    variant: last,
                    args,
                });
            }
            if has_args {
                let mut crate_like: bool = false;
                if segs.len() > 0 {
                    if segs[0] == "crate" || segs[0] == "self" || segs[0] == "super" {
                        crate_like = true;
                    }
                }
                if crate_like {
                    return Ok(Expr::Call {
                        name: last,
                        args,
                    });
                }
                let mut full: String = String::new();
                let mut fi: usize = 0;
                while fi < segs.len() {
                    if fi > 0 {
                        full.push_str("::");
                    }
                    full.push_str(&segs[fi]);
                    fi += 1;
                }
                if full.starts_with("std::fs::") {
                    let cut: String = full[5..full.len()].to_string();
                    full = cut;
                }
                if full.starts_with("std::env::") {
                    let cut2: String = full[5..full.len()].to_string();
                    full = cut2;
                }
                if full.starts_with("std::time::") {
                    let rest: String = full[11..full.len()].to_string();
                    if rest.starts_with("Duration::")
                        || rest.starts_with("Instant::")
                        || rest.starts_with("SystemTime::")
                    {
                        full = rest;
                    }
                }
                if full.starts_with("time::") {
                    let rest: String = full[6..full.len()].to_string();
                    if rest.starts_with("Duration::")
                        || rest.starts_with("Instant::")
                        || rest.starts_with("SystemTime::")
                    {
                        full = rest;
                    }
                }
                if full == "Duration::try_from_secs_f64" {
                    return Ok(Expr::Call {
                        name: String::from("__wrs_dur_try_secs_f64"),
                        args,
                    });
                }
                if full == "Duration::try_from_secs_f32" {
                    return Ok(Expr::Call {
                        name: String::from("__wrs_dur_try_secs_f32"),
                        args,
                    });
                }
                if full == "Duration::from_secs_f64" {
                    return Ok(Expr::Call {
                        name: String::from("__wrs_dur_from_secs_f64"),
                        args,
                    });
                }
                if full == "Duration::from_secs_f32" {
                    return Ok(Expr::Call {
                        name: String::from("__wrs_dur_from_secs_f32"),
                        args,
                    });
                }
                if full == "fs::canonicalize" {
                    self.saw_canonicalize = true;
                }
                if full == "env::var" {
                    self.saw_env_var = true;
                }
                return Ok(Expr::Call {
                    name: full,
                    args,
                });
            }
            return Ok(Expr::Var(last));
        }
        let mut allow_sl: bool = self.struct_free == 0;
        if !allow_sl && self.pos >= 2 {
            let pv0: TokPos = self.toks[self.pos - 2].clone();
            if let Tok::Punct(sp0) = pv0.tok {
                if sp0 == Punct::LParen || sp0 == Punct::Comma || sp0 == Punct::LBracket {
                    allow_sl = true;
                }
            }
        }
        if allow_sl
            && self.is_punct(Punct::LBrace)
            && matches!(
                self.tok_at(self.pos + 1),
                Some(Tok::Ident(_))
            )
            && matches!(
                self.tok_at(self.pos + 2),
                Some(Tok::Punct(Punct::Colon))
                    | Some(Tok::Punct(Punct::Comma))
                    | Some(Tok::Punct(Punct::RBrace))
            )
        {
            self.bump();
            let mut fields: Vec<(String, u32)> = Vec::new();
            let mut base: u32 = NO_EXPR;
            if !self.is_punct(Punct::RBrace) {
                loop {
    if self.is_punct(Punct::RBrace) {
        break;
    }
    if self.is_punct(Punct::DotDot) {
        self.bump();
        let be = self.parse_expr()?;
        base = self.px(be);
        break;
    }
    if self.is_kw(Kw::Pub) {
        self.bump();
    }
    let fname = self.ident()?;
                    let value = self.parse_field_value_or_shorthand(fname.clone())?;
                    if fields.iter().any(|(n, _): &(String, u32)| *n == fname) {
                        return Err(self.err_here(&format!("feld '{fname}' doppelt")));
                    }
                    let vid = self.px(value);
                    fields.push((fname, vid));
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    break;
                }
            }
            self.expect_punct(Punct::RBrace, "'}'")?;
            let mut un_idx: i32 = -1;
            let mut ui: usize = 0;
            while ui < self.union_names.len() {
                if self.union_names[ui] == name {
                    un_idx = ui as i32;
                }
                ui += 1;
            }
            if un_idx >= 0 {
                let ui2: usize = un_idx as usize;
                let s0: usize = self.union_field_off[ui2] as usize;
                let mut s1: usize = self.union_field_names_flat.len();
                if ui2 + 1 < self.union_field_off.len() {
                    s1 = self.union_field_off[ui2 + 1] as usize;
                }
                let mut ufi: usize = s0;
                while ufi < s1 {
                    let fnm2: String = self.union_field_names_flat[ufi].clone();
                    let mut have_f: bool = false;
                    if fields.iter().any(|(n, _): &(String, u32)| *n == fnm2) {
                        have_f = true;
                    }
                    if !have_f {
                        let zid: u32 = self.px(Expr::IntLit {
                            value: 0,
                            suffix: Ty::Unit,
                        });
                        fields.push((fnm2, zid));
                    }
                    ufi += 1;
                }
            }
            return Ok(Expr::StructLit {
                name: name.clone(),
                fields,
                base,
            });
        }
        if self.is_punct(Punct::Dot) {
            let mut is_aw0: bool = false;
            if let Some(Tok::Ident(nm)) = self.tok_at(self.pos + 1) {
                if nm == "await" {
                    is_aw0 = true;
                }
            }
            if is_aw0 {
                self.bump();
                self.bump();
                if self.async_depth == 0 {
                    let mut is_av: bool = false;
                    let mut avi: usize = 0;
                    while avi < self.async_vars.len() {
                        if self.async_vars[avi] == name {
                            is_av = true;
                        }
                        avi += 1;
                    }
                    if is_av {
                        return Err(self.err_here(
                            "'.await' auf async-block nur in async-funktionen/-bloecken",
                        ));
                    }
                }
                let v_id0: u32 = self.px(Expr::Var(name.clone()));
                return Ok(Expr::Await { expr: v_id0 });
            }
            self.bump();
            let mut field: String = self.field_name()?;
            if field == "parse"
                && self.is_punct(Punct::PathSep)
                && self.peek_punct(1) == Some(Punct::Lt)
            {
                self.bump();
                self.bump();
                let tn: String = self.ident()?;
                self.expect_punct(Punct::Gt, "'>' nach parse::<..>")?;
                field = format!("parse::{}", tn);
            }
            if self.is_punct(Punct::LParen) {
                self.bump();
                let mut args: Vec<Expr> = Vec::new();
                if !self.is_punct(Punct::RParen) {
                    loop {
                        args.push(self.parse_arg_expr()?);
                        if self.eat_punct(Punct::Comma) {
                            if self.is_punct(Punct::RParen) {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                }
                self.expect_punct(Punct::RParen, "')'")?;
                if field == "split_ascii_whitespace" {
                    field = String::from("split_whitespace");
                }
                self.map_char_pattern_args(&field, &mut args);
                if field == "components" && args.is_empty() {
                    args.push(Expr::StrLit { value: String::from("/") });
                    return Ok(Expr::MethodCall {
                        var: name.clone(),
                        method: String::from("split"),
                        args,
                    });
                }
                if field == "inspect" && args.len() == 1 {
                    let a0: Expr = args[0].clone();
                    if let Expr::Closure { params, tuple, body } = &a0 {
                        let params2: Vec<String> = params.clone();
                        let tuple2: bool = *tuple;
                        let body2: u32 = *body;
                        let ob: Expr = self.ast_of(body2);
                        let nb: Expr = inspect_wrap_true(ob);
                        let nbid: u32 = self.px(nb);
                        args = vec![Expr::Closure { params: params2, tuple: tuple2, body: nbid }];
                        field = String::from("filter");
                    }
                }
                return Ok(Expr::MethodCall {
                    var: name.clone(),
                    method: field,
                    args,
                });
            }
            let mut recv: String = name.clone();
            let mut last: String = field.clone();
            loop {
                if !self.is_punct(Punct::Dot) {
                    break;
                }
                let mut nxt: String = String::new();
                if let Some(Tok::Ident(n0)) = self.tok_at(self.pos + 1) {
                    nxt = n0;
                }
                if nxt.is_empty() {
                    break;
                }
                let is_call: bool = matches!(
                    self.tok_at(self.pos + 2),
                    Some(Tok::Punct(Punct::LParen))
                );
                if is_call {
                    self.bump();
                    self.bump();
                    self.expect_punct(Punct::LParen, "'(' nach methoden-name")?;
                    let mut args: Vec<Expr> = Vec::new();
                    if !self.is_punct(Punct::RParen) {
                        loop {
                            args.push(self.parse_arg_expr()?);
                            if self.eat_punct(Punct::Comma) {
                                if self.is_punct(Punct::RParen) {
                                    break;
                                }
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect_punct(Punct::RParen, "')'")?;
                    if nxt == "split_ascii_whitespace" {
                        nxt = String::from("split_whitespace");
                    }
                    return Ok(Expr::FieldMethodCall {
                        var: recv,
                        field: last,
                        method: nxt,
                        args,
                    });
                }
                self.bump();
                self.bump();
                recv = format!("{}.{}", recv, last);
                last = nxt;
            }
            return Ok(Expr::FieldGet {
                var: recv,
                field: last,
            });
        }
        Ok(Expr::Var(name.clone()))
    }


    fn consume_path_segs(&mut self, mut seg: String) -> Result<String, ParseError> {
        while self.is_punct(Punct::PathSep) {
            self.bump();
            seg = self.ident()?;
        }
        Ok(seg)
    }

    fn skip_balanced_parens(&mut self) -> Result<(), ParseError> {
        let mut depth = 0i32;
        loop {
            if !self.more() {
                return Err(self.err_here("erwartet ')'"));
            }
            let bt = self.bump();
            match bt.tok {
                Tok::Punct(Punct::LParen) => depth += 1,
                Tok::Punct(Punct::RParen) => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(());
                    }
                }
                _ => {}
            }
        }
    }

    fn parse_print_macro(&mut self, nl: bool) -> Result<Expr, ParseError> {
        self.expect_punct(Punct::Not, "'!' nach print")?;
        self.expect_punct(Punct::LParen, "'(' nach print!")?;
        if self.is_punct(Punct::RParen) {
            self.bump();
            let mut fmt: String = String::new();
            if nl {
                fmt = String::from("\n");
            }
            return Ok(Expr::Print { fmt, args: Vec::new() });
        }
        let bt1 = self.bump();
        let mut fmt: String = self.format_macro_fmt(bt1)?;
        if nl {
            fmt = format!("{}\n", fmt);
        }
        let mut args: Vec<Expr> = Vec::new();
        if self.eat_punct(Punct::Comma) && !self.is_punct(Punct::RParen) {
            loop {
                args.push(self.parse_arg_expr()?);
                if self.eat_punct(Punct::Comma) {
                    if self.is_punct(Punct::RParen) {
                        break;
                    }
                    continue;
                }
                break;
            }
        }
        self.expect_punct(Punct::RParen, "')' nach print!")?;
        Ok(Expr::Print { fmt, args })
    }

    fn parse_write_macro(&mut self, nl: bool) -> Result<Expr, ParseError> {
        self.expect_punct(Punct::Not, "'!' nach write")?;
        self.expect_punct(Punct::LParen, "'(' nach write!")?;
        let recv: Expr = self.parse_arg_expr()?;
        let mut vname: String = String::new();
        let mut ok: bool = false;
        if let Expr::Var(v) = &recv {
            vname = v.clone();
            ok = true;
        }
        if !ok {
            return Err(self.err_here("write!: empfänger muss eine variable sein"));
        }
        self.expect_punct(Punct::Comma, "',' nach write-empfänger")?;
        let bt1 = self.bump();
        let mut fmt: String = self.format_macro_fmt(bt1)?;
        if nl {
            fmt = format!("{}\n", fmt);
        }
        let mut args: Vec<Expr> = Vec::new();
        if self.eat_punct(Punct::Comma) && !self.is_punct(Punct::RParen) {
            loop {
                args.push(self.parse_arg_expr()?);
                if self.eat_punct(Punct::Comma) {
                    if self.is_punct(Punct::RParen) {
                        break;
                    }
                    continue;
                }
                break;
            }
        }
        self.expect_punct(Punct::RParen, "')' nach write!")?;
        let fe: Expr = Expr::Format { fmt, args };
        let mut a: Vec<Expr> = Vec::new();
        a.push(fe);
        Ok(Expr::MethodCall {
            var: vname,
            method: String::from("write_str"),
            args: a,
        })
    }

    fn parse_cfg_macro(&mut self) -> Result<Expr, ParseError> {
        self.expect_punct(Punct::Not, "'!' nach cfg")?;
        self.expect_punct(Punct::LParen, "'(' nach cfg!")?;
        let mut depth: i32 = 1;
        let mut words: String = String::new();
        loop {
            if self.pos >= self.toks.len() {
                return Err(self.err_here("')' nach cfg! erwartet"));
            }
            let tp: TokPos = self.toks[self.pos].clone();
            match tp.tok {
                Tok::Punct(Punct::LParen) => {
                    depth += 1;
                    self.bump();
                }
                Tok::Punct(Punct::RParen) => {
                    if depth == 1 {
                        self.bump();
                        depth = 0;
                        break;
                    }
                    depth -= 1;
                    self.bump();
                }
                Tok::Ident(w) => {
                    words.push(' ');
                    words.push_str(&w);
                    self.bump();
                }
                Tok::Str(w) => {
                    words.push(' ');
                    words.push_str(&w);
                    self.bump();
                }
                _ => {
                    self.bump();
                }
            }
        }
        if depth != 0 {
            return Err(self.err_here("')' nach cfg! erwartet"));
        }
        let mut val: bool = false;
        if words.contains("debug_assertions") {
            val = feat_has(&self.features, &String::from("\u{1}debug_assertions"));
        }
        if words.contains("target_arch") && words.contains("wasm32") {
            val = true;
        }
        if words.contains("target_os") && words.contains("unknown") {
            val = true;
        }
        if words.contains("target_family") && words.contains("wasm") {
            val = true;
        }
        if words.contains(" not ") || words.starts_with("not") {
            val = !val;
        }
        Ok(Expr::BoolLit(val))
    }

    fn format_macro_fmt(&mut self, bt1: TokPos) -> Result<String, ParseError> {
        if let Tok::Str(t) = bt1.tok {
            return Ok(t);
        }
        return Err(self.err_at(
            self.pos.saturating_sub(1),
            "format! braucht ein string-literal",
        ));
    }

    fn assert_trap_expr(&mut self, cond: Expr) -> Expr {
        let cid: u32 = self.px(cond);
        let mut trap_block: Vec<Stmt> = Vec::new();
        trap_block.push(Stmt::Tail {
            expr: Box::new(Expr::Unreachable),
        });
        Expr::If {
            cond: cid,
            then_block: trap_block,
            else_block: Vec::new(),
            else_has: false,
        }
    }

    fn skip_macro_tail(&mut self) -> Result<(), ParseError> {
        let mut depth: i32 = 0;
        loop {
            if self.is_punct(Punct::LParen) {
                depth += 1;
                self.bump();
                continue;
            }
            if self.is_punct(Punct::RParen) {
                if depth == 0 {
                    self.bump();
                    return Ok(());
                }
                depth -= 1;
                self.bump();
                continue;
            }
            if self.pos >= self.toks.len() {
                return Err(self.err_here("')' nach makro erwartet"));
            }
            self.bump();
        }
    }

    fn deref_marker_unwrap(&self, e: Expr) -> Expr {
        if let Expr::MethodCall { var, method, args } = &e {
            if method == "\u{1}deref" && args.is_empty() {
                return Expr::Var(var.clone());
            }
        }
        e
    }

    fn parse_format_macro(&mut self) -> Result<Expr, ParseError> {
        self.expect_punct(Punct::Not, "'!' nach format")?;
        self.expect_punct(Punct::LParen, "'(' nach format!")?;
        let bt1 = self.bump();
        let fmt = self.format_macro_fmt(bt1)?;
        let mut args: Vec<Expr> = Vec::new();
        if self.eat_punct(Punct::Comma) && !self.is_punct(Punct::RParen) {
            loop {
                let a0: Expr = self.parse_arg_expr()?;
                let a1: Expr = self.deref_marker_unwrap(a0);
                args.push(a1);
                if self.eat_punct(Punct::Comma) {
                    if self.is_punct(Punct::RParen) {
                        break;
                    }
                    continue;
                }
                break;
            }
        }
        self.expect_punct(Punct::RParen, "')' nach format!")?;
        Ok(Expr::Format { fmt, args })
    }

    fn opt_unwrap_or_call(&mut self, inner: &Expr, dflt: Vec<Expr>) -> Expr {
        if let Expr::Var(v) = inner {
            return Expr::MethodCall {
                var: v.clone(),
                method: "unwrap_or".to_string(),
                args: dflt,
            };
        }
        Expr::Chain {
            recv: self.px(inner.clone()),
            method: "unwrap_or".to_string(),
            args: dflt,
        }
    }

    fn tok_ident_text(&self, bt: TokPos) -> String {
        if let Tok::Ident(t) = bt.tok {
            return t;
        }
        String::new()
    }

    fn matches_pat_after_variant(&mut self, variant: String) -> Result<MatchPat, ParseError> {
        if self.is_punct(Punct::LParen) {
            if matches!(self.tok_at(self.pos + 1), Some(Tok::Ident(_)))
                && self.peek_punct(2) == Some(Punct::PathSep)
            {
                self.bump();
                self.ident()?;
                self.expect_punct(Punct::PathSep, "'::' im matches!-muster")?;
                let inner_variant = self.ident()?;
                self.expect_punct(Punct::RParen, "')' nach innerem muster")?;
                return Ok(MatchPat::SomeEnumNested {
                    variant,
                    inner_variant,
                });
            }
            if matches!(
                self.tok_at(self.pos + 1),
                Some(Tok::Punct(Punct::DotDot))
            ) {
                self.skip_balanced_parens()?;
                return Ok(MatchPat::SomeEnum {
                    variant,
                    binds: Vec::new(),
                });
            }
            let binds = self.parse_binds()?;
            return Ok(MatchPat::SomeEnum { variant, binds });
        }
        if self.is_punct(Punct::LBrace) {
            let mut depth = 0i32;
            loop {
                if self.is_punct(Punct::LBrace) {
                    depth += 1;
                }
                if self.is_punct(Punct::RBrace) {
                    depth -= 1;
                }
                self.bump();
                if depth <= 0 {
                    break;
                }
            }
            return Ok(MatchPat::SomeEnum {
                variant,
                binds: Vec::new(),
            });
        }
        Ok(MatchPat::SomeEnum {
            variant,
            binds: Vec::new(),
        })
    }

    fn matches_nested_lit(
        &mut self,
        en: &str,
        vn: &str,
    ) -> Result<Expr, ParseError> {
        let mut args: Vec<Expr> = Vec::new();
        if self.is_punct(Punct::LParen) {
            if self.peek_punct(1) == Some(Punct::DotDot) {
                return Err(self.err_here(
                    "verschachteltes matches!-muster mit '..' wird nicht unterstützt",
                ));
            }
            self.bump();
            let mut handled: bool = false;
            let t1 = self.tok_at(self.pos);
            if let Some(Tok::Ident(nm)) = &t1 {
                if nm == "_" && self.peek_punct(1) == Some(Punct::RParen) {
                    self.bump();
                    self.bump();
                    args.push(Expr::Var(String::from("\u{1}pw")));
                    handled = true;
                }
            }
            if !handled {
                let ti = self.tok_at(self.pos);
                if let Some(Tok::Int(v, s)) = ti {
                    if self.peek_punct(1) == Some(Punct::RParen) {
                        self.bump();
                        self.bump();
                        args.push(Expr::IntLit {
                            value: v,
                            suffix: suffix_ty(s),
                        });
                        handled = true;
                    }
                }
            }
            if !handled {
                let ts = self.tok_at(self.pos);
                if let Some(Tok::Str(w)) = ts {
                    if self.peek_punct(1) == Some(Punct::RParen) {
                        self.bump();
                        self.bump();
                        args.push(Expr::StrLit { value: w });
                        handled = true;
                    }
                }
            }
            if !handled {
                let tn = self.tok_at(self.pos);
                if let Some(Tok::Ident(first)) = tn {
                    if self.peek_punct(1) == Some(Punct::PathSep) {
                        self.bump();
                        self.bump();
                        let inner_var: String = self.ident()?;
                        let inner_lit: Expr = self.matches_nested_lit(&first, &inner_var)?;
                        args.push(inner_lit);
                        self.expect_punct(Punct::RParen, "')' nach innerem muster")?;
                        handled = true;
                    } else if self.peek_punct(1) == Some(Punct::RParen) {
                        self.bump();
                        self.bump();
                        args.push(Expr::Var(String::from("\u{1}pw")));
                        handled = true;
                    }
                }
            }
            if !handled {
                return Err(self.err_here(
                    "verschachteltes matches!-muster nicht unterstützt",
                ));
            }
        }
        Ok(Expr::EnumLit {
            name: en.to_string(),
            variant: vn.to_string(),
            args,
        })
    }

    fn parse_matches_macro(&mut self) -> Result<Expr, ParseError> {
        self.expect_punct(Punct::Not, "'!' nach matches")?;
        self.expect_punct(Punct::LParen, "'(' nach matches!")?;
        let inner = self.parse_expr()?;
        self.expect_punct(Punct::Comma, "',' in matches!")?;
        let mut res_pat: String = String::new();
        if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
            if (n == "Ok" || n == "Err") && self.peek_punct(1) == Some(Punct::LParen) {
                res_pat = n.clone();
            }
        }
        if !res_pat.is_empty() {
            self.bump();
            self.expect_punct(Punct::LParen, "'(' nach Ok/Err")?;
            let mut bind: String = String::from("_");
            if matches!(self.tok_at(self.pos), Some(Tok::Ident(_))) {
                bind = self.ident()?;
            }
            self.expect_punct(Punct::RParen, "')' nach Ok/Err")?;
            let mut guard: Option<Expr> = None;
            if self.eat_kw(Kw::If) {
                guard = Some(self.parse_expr()?);
            }
            self.expect_punct(Punct::RParen, "')' nach matches!")?;
            let pat: MatchPat = if res_pat == "Ok" {
                MatchPat::ResOk(bind)
            } else {
                MatchPat::ResErr(bind)
            };
            let arm: MatchCallArm = MatchCallArm {
                pat,
                guard,
                body: Vec::new(),
                val: Some(Expr::BoolLit(true)),
            };
            let wild = one_mcall(MatchCallArm {
                pat: MatchPat::Wild,
                guard: None,
                body: Vec::new(),
                val: Some(Expr::BoolLit(false)),
            });
            return Ok(Expr::MatchCall {
                init: self.px(inner),
                arms: one_mcall(arm),
                wild,
            });
        }
        if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Some")
            && self.peek_punct(1) == Some(Punct::LParen)
            && matches!(
                self.tok_at(self.pos + 2),
                Some(Tok::Ident(_))
            )
            && matches!(
                self.tok_at(self.pos + 3),
                Some(Tok::Punct(Punct::PathSep))
            )
        {
            let mut arms: Vec<MatchCallArm> = Vec::new();
            loop {
                self.bump();
                self.expect_punct(Punct::LParen, "'(' nach Some")?;
                self.ident()?;
                self.expect_punct(Punct::PathSep, "'::' im matches!-muster")?;
                let variant = self.ident()?;
                let pat = self.matches_pat_after_variant(variant)?;
                self.expect_punct(Punct::RParen, "')' nach Some")?;
                let mut guard: Option<Expr> = None;
                if self.eat_kw(Kw::If) {
                    guard = Some(self.parse_expr()?);
                }
                arms.push(MatchCallArm {
                    pat,
                    guard,
                    body: Vec::new(),
                    val: Some(Expr::BoolLit(true)),
                });
                if !self.eat_punct(Punct::Pipe) {
                    break;
                }
            }
            self.expect_punct(Punct::RParen, "')' nach matches!")?;
            let wild = one_mcall(MatchCallArm {
                pat: MatchPat::Wild,
                guard: None,
                body: Vec::new(),
                val: Some(Expr::BoolLit(false)),
            });
            return Ok(Expr::MatchCall {
                init: self.px(inner),
                arms,
                wild,
            });
        }
        let mut alts: Vec<Expr> = Vec::new();
        loop {
            if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "_") {
                self.bump();
                alts.push(Expr::BoolLit(true));
            } else if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Some" || n == "None")
            {
                let bt2 = self.bump();
                let n = self.tok_ident_text(bt2);
                if self.is_punct(Punct::LParen) {
                    if n == "Some"
                        && matches!(
                            self.tok_at(self.pos + 1),
                            Some(Tok::Int(..))
                        )
                    {
                        self.bump();
                        let bt3 = self.bump();
                        let mut value: i64 = 0;
                        let mut suffix: OptTy = OptTy::None;
                        match bt3.tok {
                            Tok::Int(v, s) => {
                                value = v;
                                suffix = s;
                            }
                            _ => {}
                        }
                        self.expect_punct(Punct::RParen, "')' nach matches!-literal")?;
                        let dflt: Vec<Expr> = vec![Expr::IntLit {
                            value: -1,
                            suffix: Ty::Unit,
                        }];
                        let u = self.opt_unwrap_or_call(&inner, dflt);
                        alts.push(Expr::Binary {
                            op: BinOp::Eq,
                            lhs: self.px(u),
                            rhs: self.px(Expr::IntLit {
                                value,
                                suffix: suffix_ty(suffix),
                            }),
                        });
                    } else {
                        self.skip_balanced_parens()?;
                        alts.push(Expr::OptIs {
                            expr: self.px(inner.clone()),
                            some: n == "Some",
                        });
                    }
                } else {
                    alts.push(Expr::OptIs {
                        expr: self.px(inner.clone()),
                        some: n == "Some",
                    });
                }
            } else if matches!(
                self.tok_at(self.pos),
                Some(Tok::Int(..))
            ) {
                let bt4 = self.bump();
                let mut value: i64 = 0;
                let mut suffix: OptTy = OptTy::None;
                match bt4.tok {
                    Tok::Int(v, s) => {
                        value = v;
                        suffix = s;
                    }
                    _ => {}
                }
                let mut rng_done: bool = false;
                if self.is_punct(Punct::DotDot) || self.is_punct(Punct::DotDotEq) {
                    let incl: bool = self.is_punct(Punct::DotDotEq);
                    self.bump();
                    let bt5 = self.bump();
                    let mut upper: i64 = 0;
                    let mut usfx: OptTy = OptTy::None;
                    match bt5.tok {
                        Tok::Int(v, s) => {
                            upper = v;
                            usfx = s;
                        }
                        _ => {}
                    }
                    let lo: Expr = Expr::Binary {
                        op: BinOp::Ge,
                        lhs: self.px(inner.clone()),
                        rhs: self.px(Expr::IntLit {
                            value,
                            suffix: suffix_ty(suffix),
                        }),
                    };
                    let mut hop: BinOp = BinOp::Lt;
                    if incl {
                        hop = BinOp::Le;
                    }
                    let hi: Expr = Expr::Binary {
                        op: hop,
                        lhs: self.px(inner.clone()),
                        rhs: self.px(Expr::IntLit {
                            value: upper,
                            suffix: suffix_ty(usfx),
                        }),
                    };
                    alts.push(Expr::Binary {
                        op: BinOp::And,
                        lhs: self.px(lo),
                        rhs: self.px(hi),
                    });
                    rng_done = true;
                }
                if !rng_done {
                    alts.push(Expr::Binary {
                        op: BinOp::Eq,
                        lhs: self.px(inner.clone()),
                        rhs: self.px(Expr::IntLit {
                            value,
                            suffix: suffix_ty(suffix),
                        }),
                    });
                }
            } else {
                let first_i = self.ident()?;
                let mut msegs: Vec<String> = vec![first_i];
                while self.is_punct(Punct::PathSep) {
                    self.bump();
                    msegs.push(self.ident()?);
                }
                if msegs.len() < 2 {
                    return Err(self.err_here(
                        "matches!-muster braucht 'Enum::Variante'",
                    ));
                }
                let vn = msegs[msegs.len() - 1].clone();
                let en = msegs[msegs.len() - 2].clone();
                if self.is_punct(Punct::LParen) {
                    let mut bname: String = String::new();
                    if let Some(Tok::Ident(nm1)) = self.tok_at(self.pos + 1) {
                        if self.peek_punct(2) == Some(Punct::RParen) {
                            bname = nm1.clone();
                        }
                    }
                    if !bname.is_empty()
                        && matches!(self.tok_at(self.pos + 3), Some(Tok::Kw(Kw::If)))
                    {
                        self.bump();
                        self.bump();
                        self.bump();
                        self.bump();
                        let guard_e: Expr = self.parse_expr()?;
                        self.expect_punct(Punct::RParen, "')' nach matches!")?;
                        if let Expr::Var(sv) = &inner {
                            let arm: MArm = MArm {
                                at_bind: String::new(),
                                variant: vn.clone(),
                                inner: None,
                                binds: vec![bname.clone()],
                                guard: Some(guard_e),
                                body: Vec::new(),
                                val: Some(Expr::BoolLit(true)),
                            };
                            let wild_arm: MArm = MArm {
                                at_bind: String::new(),
                                variant: String::new(),
                                inner: None,
                                binds: Vec::new(),
                                guard: None,
                                body: Vec::new(),
                                val: Some(Expr::BoolLit(false)),
                            };
                            return Ok(Expr::MatchE {
                                scrutinee: sv.clone(),
                                field: None,
                                arms: one_marm(arm),
                                wild: one_marm(wild_arm),
                            });
                        }
                    }
                }
                let mut lit_done: bool = false;
                if self.is_punct(Punct::LParen) {
                    let mut pn1: String = String::new();
                    let mut pv1: String = String::new();
                    let mut path_ok: bool = false;
                    let tp1 = self.tok_at(self.pos + 1);
                    if let Some(Tok::Ident(n1)) = &tp1 {
                        if self.peek_punct(2) == Some(Punct::PathSep) {
                            let tp3 = self.tok_at(self.pos + 3);
                            if let Some(Tok::Ident(n3)) = &tp3 {
                                pn1 = n1.clone();
                                pv1 = n3.clone();
                                path_ok = true;
                            }
                        }
                    }
                    if path_ok {
                        self.bump();
                        self.bump();
                        self.bump();
                        self.bump();
                        let inner_lit: Expr = self.matches_nested_lit(&pn1, &pv1)?;
                        self.expect_punct(Punct::RParen, "')' nach innerem muster")?;
                        let el = Expr::EnumLit {
                            name: en.clone(),
                            variant: vn.clone(),
                            args: vec![inner_lit],
                        };
                        alts.push(Expr::Binary {
                            op: BinOp::Eq,
                            lhs: self.px(inner.clone()),
                            rhs: self.px(el),
                        });
                        lit_done = true;
                    }
                }
                if !lit_done && self.is_punct(Punct::LParen) {
                    let mut in_name: String = String::new();
                    let mut in_var: String = String::new();
                    let mut nunit: bool = false;
                    let mut nint: bool = false;
                    let mut nstr: bool = false;
                    let mut nwild: bool = false;
                    let mut niv: i64 = 0;
                    let mut nisuf: OptTy = OptTy::None;
                    let mut nsv: String = String::new();
                    let tn1 = self.tok_at(self.pos + 1);
                    if let Some(Tok::Ident(nm1)) = &tn1 {
                        if self.peek_punct(2) == Some(Punct::PathSep) {
                            let tn3 = self.tok_at(self.pos + 3);
                            if let Some(Tok::Ident(nm3)) = &tn3 {
                                in_name = nm1.clone();
                                in_var = nm3.clone();
                                if self.peek_punct(4) == Some(Punct::RParen) {
                                    nunit = true;
                                } else if self.peek_punct(4) == Some(Punct::LParen) {
                                    let tn5 = self.tok_at(self.pos + 5);
                                    if let Some(Tok::Int(nv, nsfx)) = tn5 {
                                        if self.peek_punct(6) == Some(Punct::RParen) {
                                            niv = nv;
                                            nisuf = nsfx;
                                            nint = true;
                                        }
                                    }
                                    let tn5s = self.tok_at(self.pos + 5);
                                    if let Some(Tok::Str(nw)) = tn5s {
                                        if self.peek_punct(6) == Some(Punct::RParen) {
                                            nsv = nw;
                                            nstr = true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    if in_name.len() > 0
                        && self.peek_punct(4) == Some(Punct::LParen)
                    {
                        let tn5w = self.tok_at(self.pos + 5);
                        if let Some(Tok::Ident(nw9)) = &tn5w {
                            if nw9 == "_" && self.peek_punct(6) == Some(Punct::RParen) {
                                nwild = true;
                            }
                        }
                    }
                    if !nunit && !nint && !nstr && !nwild
                        && in_name.len() > 0
                        && self.peek_punct(4) == Some(Punct::LParen)
                    {
                        return Err(self.err_here(
                            "verschachteltes matches!-muster mit wildcard/bindendem payload wird nicht unterstützt",
                        ));
                    }
                    if nunit || nint || nstr || nwild {
                        let mut iargs: Vec<Expr> = Vec::new();
                        if nwild {
                            iargs.push(Expr::Var(String::from("\u{1}pw")));
                        }
                        if nint {
                            iargs.push(Expr::IntLit {
                                value: niv,
                                suffix: suffix_ty(nisuf),
                            });
                        }
                        if nstr {
                            iargs.push(Expr::StrLit { value: nsv.clone() });
                        }
                        let inner_lit = Expr::EnumLit {
                            name: in_name.clone(),
                            variant: in_var.clone(),
                            args: iargs,
                        };
                        let el = Expr::EnumLit {
                            name: en.clone(),
                            variant: vn.clone(),
                            args: vec![inner_lit],
                        };
                        let nb: usize = if nunit { 5 } else { 8 };
                        let mut bi9: usize = 0;
                        while bi9 < nb {
                            self.bump();
                            bi9 += 1;
                        }
                        alts.push(Expr::Binary {
                            op: BinOp::Eq,
                            lhs: self.px(inner.clone()),
                            rhs: self.px(el),
                        });
                        lit_done = true;
                    }
                }
                if !lit_done && self.is_punct(Punct::LParen) {
                    let mut iv: i64 = 0;
                    let mut isuf: OptTy = OptTy::None;
                    let mut sv: String = String::new();
                    let mut ilit: bool = false;
                    let mut slit: bool = false;
                    let after = self.tok_at(self.pos + 1);
                    if let Some(Tok::Int(v, sfx)) = after {
                        if self.peek_punct(2) == Some(Punct::RParen) {
                            iv = v;
                            isuf = sfx;
                            ilit = true;
                        }
                    }
                    let after_s = self.tok_at(self.pos + 1);
                    if let Some(Tok::Str(w)) = after_s {
                        if self.peek_punct(2) == Some(Punct::RParen) {
                            sv = w;
                            slit = true;
                        }
                    }
                    if ilit {
                        self.bump();
                        self.bump();
                        self.bump();
                        let el = Expr::EnumLit {
                            name: en.clone(),
                            variant: vn.clone(),
                            args: vec![Expr::IntLit {
                                value: iv,
                                suffix: suffix_ty(isuf),
                            }],
                        };
                        alts.push(Expr::Binary {
                            op: BinOp::Eq,
                            lhs: self.px(inner.clone()),
                            rhs: self.px(el),
                        });
                        lit_done = true;
                    }
                    if slit {
                        self.bump();
                        self.bump();
                        self.bump();
                        let el = Expr::EnumLit {
                            name: en.clone(),
                            variant: vn.clone(),
                            args: vec![Expr::StrLit { value: sv }],
                        };
                        alts.push(Expr::Binary {
                            op: BinOp::Eq,
                            lhs: self.px(inner.clone()),
                            rhs: self.px(el),
                        });
                        lit_done = true;
                    }
                    if !lit_done {
                        self.skip_balanced_parens()?;
                    }
                }
                if !lit_done && self.is_punct(Punct::LBrace) {
                    let mut depth = 0i32;
                    loop {
                        if self.is_punct(Punct::LBrace) {
                            depth += 1;
                        }
                        if self.is_punct(Punct::RBrace) {
                            depth -= 1;
                        }
                        self.bump();
                        if depth <= 0 {
                            break;
                        }
                    }
                }
                if !lit_done {
                    alts.push(Expr::EnumIs {
                        expr: self.px(inner.clone()),
                        name: en,
                        variant: vn,
                    });
                }
            }
            if self.eat_punct(Punct::Pipe) {
                continue;
            }
            break;
        }
        self.expect_punct(Punct::RParen, "')' nach matches!")?;
        if alts.is_empty() {
            return Err(self.err_here("matches! braucht muster"));
        }
        let mut e = alts[0].clone();
        let mut ai: usize = 1;
        while ai < alts.len() {
            let n = alts[ai].clone();
            e = Expr::Binary {
                op: BinOp::Or,
                lhs: self.px(e),
                rhs: self.px(n),
            };
            ai += 1;
        }
        Ok(e)
    }

    fn while_let_binds(&mut self, tuple: bool) -> Result<Vec<String>, ParseError> {
        if !tuple {
            return self.parse_binds();
        }
        self.bump();
        self.bump();
        let mut names: Vec<String> = Vec::new();
        if !self.is_punct(Punct::RParen) {
            loop {
                names.push(self.parse_bind_ident()?);
                if self.eat_punct(Punct::Comma) {
                    continue;
                }
                break;
            }
        }
        self.expect_punct(Punct::RParen, "')' im tuple-muster")?;
        self.expect_punct(Punct::RParen, "')' nach Some")?;
        Ok(names)
    }

    fn parse_while_let(&mut self) -> Result<Stmt, ParseError> {
        self.eat_kw(Kw::While);
        self.expect_kw(Kw::Let, "'let' nach 'while'")?;
        let first = self.ident()?;
        let vname = if self.is_punct(Punct::PathSep) {
            self.consume_path_segs(first)?
        } else if first == "Some" || first == "None" || first == "Ok" || first == "Err" {
            first
        } else {
            return Err(self.err_here("'while let'-muster braucht 'Enum::Variante'"));
        };
        let tuple = self.is_punct(Punct::LParen) && self.peek_punct(1) == Some(Punct::LParen);
        let binds = self.while_let_binds(tuple)?;
        self.expect_punct(Punct::Assign, "'=' im 'while let'")?;
        let scrut0 = self.parse_expr()?;
        let scrut_expr = self.deref_marker_unwrap(scrut0);
        let body = self.parse_block()?;
        if !tuple {
            let mut vec_op: bool = false;
            if let Expr::MethodCall { method, args, .. } = &scrut_expr {
                if args.is_empty() {
                    if method == "pop" || method == "pop_back" || method == "pop_front"
                        || method == "front" || method == "back" {
                        vec_op = true;
                    }
                }
            }
            if vec_op {
                return Ok(Stmt::Loop {
                    body: vec![Stmt::IfLet {
                        expr: Box::new(scrut_expr),
                        variant: vname,
                        tuple: false,
                        inner_variant: None,
                        tuple_vars: Vec::new(),
                        binds,
                        then_body: body,
                        else_body: vec![Stmt::Break],
                    }],
                });
            }
            if let Expr::Var(scrutinee) = scrut_expr {
                return Ok(Stmt::Loop {
                    body: vec![Stmt::Match {
                        scrutinee,
                        field: None,
                        arms: vec![
                            Arm {
                                at_bind: String::new(),
                                variant: Some(vname),
                                inner: None,
                                guard: None,
                                binds,
                                body,
                            },
                            Arm {
                                at_bind: String::new(),
                                variant: None,
                                inner: None,
                                guard: None,
                                binds: Vec::new(),
                                body: vec![Stmt::Break],
                            },
                        ],
                    }],
                });
            }
        }
        Ok(Stmt::WhileLet {
            expr: Box::new(scrut_expr),
            variant: vname,
            tuple,
            binds,
            body,
        })
    }

    fn parse_slice_pat(&mut self) -> Result<SlicePat, ParseError> {
        self.expect_punct(Punct::LBracket, "'[' im slice-muster")?;
        let mut pre: Vec<String> = Vec::new();
        let mut suf: Vec<String> = Vec::new();
        let mut dots: bool = false;
        let mut rest: String = String::new();
        loop {
            if self.is_punct(Punct::RBracket) {
                self.bump();
                break;
            }
            if self.is_punct(Punct::DotDot) {
                if dots {
                    return Err(self.err_here("nur ein '..' im slice-muster"));
                }
                self.bump();
                dots = true;
                if self.eat_punct(Punct::Comma) {
                    continue;
                }
                self.expect_punct(Punct::RBracket, "']' nach '..'")?;
                break;
            }
            let nm: String = self.parse_bind_ident()?;
            if self.is_punct(Punct::At) {
                if dots {
                    return Err(self.err_here("'@ ..' nur einmal im slice-muster"));
                }
                self.bump();
                self.expect_punct(Punct::DotDot, "'..' nach '@'")?;
                dots = true;
                rest = nm;
                if self.eat_punct(Punct::Comma) {
                    continue;
                }
                self.expect_punct(Punct::RBracket, "']' nach '@ ..'")?;
                break;
            }
            if dots {
                suf.push(nm);
            } else {
                pre.push(nm);
            }
            if self.eat_punct(Punct::Comma) {
                continue;
            }
            self.expect_punct(Punct::RBracket, "']' im slice-muster")?;
            break;
        }
        Ok(SlicePat { pre, suf, dots, rest })
    }

    fn parse_slice_scrut_place(
        &mut self,
        vname: &mut String,
        vfield: &mut String,
    ) -> Result<(), ParseError> {
        let e = self.parse_expr()?;
        if let Expr::MethodCall { var, method, args } = &e {
            if (method == "as_slice" || method == "as_mut_slice") && args.is_empty() {
                *vname = var.clone();
                return Ok(());
            }
        }
        if let Expr::FieldMethodCall {
            var,
            field,
            method,
            args,
        } = &e
        {
            if (method == "as_slice" || method == "as_mut_slice") && args.is_empty() {
                *vname = var.clone();
                *vfield = field.clone();
                return Ok(());
            }
        }
        Err(self.err_here("slice-muster: 'v.as_slice()' als scrutinee erwartet"))
    }

    fn slice_len_expr(&self, vname: &str, vfield: &str) -> Expr {
        if vfield.is_empty() {
            return Expr::MethodCall {
                var: vname.to_string(),
                method: String::from("len"),
                args: Vec::new(),
            };
        }
        Expr::FieldMethodCall {
            var: vname.to_string(),
            field: vfield.to_string(),
            method: String::from("len"),
            args: Vec::new(),
        }
    }

    fn slice_idx_expr(&self, vname: &str, vfield: &str, idx: u32) -> Expr {
        if vfield.is_empty() {
            return Expr::Index {
                var: vname.to_string(),
                idx,
            };
        }
        Expr::FieldIndex {
            var: vname.to_string(),
            field: vfield.to_string(),
            idx,
        }
    }

    fn slice_pat_build(
        &mut self,
        pat: &SlicePat,
        vname: &str,
        vfield: &str,
        binds: &mut Vec<Stmt>,
        cond: &mut u32,
    ) {
        let npre: i64 = pat.pre.len() as i64;
        let nsuf: i64 = pat.suf.len() as i64;
        let mut need: i64 = npre;
        let mut exact: bool = true;
        if pat.dots {
            need = npre + nsuf;
            exact = false;
        }
        let mut op: BinOp = BinOp::Ge;
        if exact {
            op = BinOp::Eq;
        }
        let le0: Expr = self.slice_len_expr(vname, vfield);
        let l0: u32 = self.px(le0);
        let r0: u32 = self.px(Expr::IntLit {
            value: need,
            suffix: Ty::Unit,
        });
        *cond = self.px(Expr::Binary { op, lhs: l0, rhs: r0 });
        if !pat.rest.is_empty() {
            let mut place: Expr = Expr::Var(vname.to_string());
            if !vfield.is_empty() {
                place = Expr::FieldGet {
                    var: vname.to_string(),
                    field: vfield.to_string(),
                };
            }
            let init: Expr = Expr::Call {
                name: String::from("@slice_rest"),
                args: vec![
                    place,
                    Expr::IntLit {
                        value: npre,
                        suffix: Ty::Unit,
                    },
                    Expr::IntLit {
                        value: nsuf,
                        suffix: Ty::Unit,
                    },
                ],
            };
            binds.push(Stmt::Let {
                name: pat.rest.clone(),
                mutable: false,
                ty: None,
                ty_name: None,
                vec_elem: None,
                vec_name: String::new(),
                opt_elem: None,
                opt_name: String::new(),
                init: Box::new(init),
                init_has: true,
            });
        }
        let mut i: usize = 0;
        while i < pat.pre.len() {
            let nm: String = pat.pre[i].clone();
            let idx: u32 = self.px(Expr::IntLit {
                value: i as i64,
                suffix: Ty::Unit,
            });
            let init: Expr = self.slice_idx_expr(vname, vfield, idx);
            binds.push(Stmt::Let {
                name: nm,
                mutable: false,
                ty: None,
                ty_name: None,
                vec_elem: None,
                vec_name: String::new(),
                opt_elem: None,
                opt_name: String::new(),
                init: Box::new(init),
                init_has: true,
            });
            i += 1;
        }
        let mut j: usize = 0;
        while j < pat.suf.len() {
            let nm2: String = pat.suf[j].clone();
            let back: i64 = (pat.suf.len() - j) as i64;
            let lex: Expr = self.slice_len_expr(vname, vfield);
            let lx: u32 = self.px(lex);
            let sub: Expr = Expr::Binary {
                op: BinOp::Sub,
                lhs: lx,
                rhs: self.px(Expr::IntLit {
                    value: back,
                    suffix: Ty::Unit,
                }),
            };
            let idx2: u32 = self.px(sub);
            let init2: Expr = self.slice_idx_expr(vname, vfield, idx2);
            binds.push(Stmt::Let {
                name: nm2,
                mutable: false,
                ty: None,
                ty_name: None,
                vec_elem: None,
                vec_name: String::new(),
                opt_elem: None,
                opt_name: String::new(),
                init: Box::new(init2),
                init_has: true,
            });
            j += 1;
        }
    }

    fn slice_match_ahead(&self) -> bool {
        let mut i: usize = self.pos;
        let mut last: String = self.peek_ident();
        if last.is_empty() {
            return false;
        }
        i += 1;
        loop {
            if !matches!(self.tok_at(i), Some(Tok::Punct(Punct::Dot))) {
                break;
            }
            i += 1;
            if let Some(Tok::Ident(n1)) = self.tok_at(i) {
                last = n1;
                i += 1;
            } else {
                return false;
            }
        }
        if last != "as_slice" && last != "as_mut_slice" {
            return false;
        }
        matches!(self.tok_at(i), Some(Tok::Punct(Punct::LParen)))
            && matches!(self.tok_at(i + 1), Some(Tok::Punct(Punct::RParen)))
            && matches!(self.tok_at(i + 2), Some(Tok::Punct(Punct::LBrace)))
    }

    fn parse_slice_match_parts(
        &mut self,
        vname: &mut String,
        vfield: &mut String,
        arms: &mut Vec<SliceArm>,
        wild: &mut Vec<Stmt>,
        wild_has: &mut bool,
    ) -> Result<(), ParseError> {
        self.parse_slice_scrut_place(vname, vfield)?;
        self.expect_punct(Punct::LBrace, "'{' nach slice-match")?;
        loop {
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            if !self.more() {
                return Err(self.err_here("erwartet '}'"));
            }
            if self.skip_arm_if_cfg()? {
                continue;
            }
            if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "_") {
                self.bump();
                self.expect_punct(Punct::FatArrow, "'=>' nach slice-muster")?;
                let body = self.parse_arm_body_block()?;
                *wild = body;
                *wild_has = true;
                self.eat_punct(Punct::Comma);
                continue;
            }
            if self.is_punct(Punct::LBracket) {
                let pat = self.parse_slice_pat()?;
                self.expect_punct(Punct::FatArrow, "'=>' nach slice-muster")?;
                let body = self.parse_arm_body_block()?;
                arms.push(SliceArm { pat, body });
                self.eat_punct(Punct::Comma);
                continue;
            }
            return Err(self.err_here("slice-match: muster '[...]' oder '_' erwartet"));
        }
        Ok(())
    }

    fn parse_slice_match_stmt(&mut self) -> Result<Stmt, ParseError> {
        let mut vname: String = String::new();
        let mut vfield: String = String::new();
        let mut arms: Vec<SliceArm> = Vec::new();
        let mut wild: Vec<Stmt> = Vec::new();
        let mut wild_has: bool = false;
        self.parse_slice_match_parts(&mut vname, &mut vfield, &mut arms, &mut wild, &mut wild_has)?;
        if arms.is_empty() {
            return Err(self.err_here("slice-match braucht mindestens ein '[...]'-muster"));
        }
        let mut acc: Vec<Stmt> = wild;
        let mut has_else: bool = wild_has;
        for arm in arms.into_iter().rev() {
            let pat: SlicePat = arm.pat;
            let mut binds: Vec<Stmt> = Vec::new();
            let mut cond: u32 = NO_EXPR;
            self.slice_pat_build(&pat, &vname, &vfield, &mut binds, &mut cond);
            let mut full: Vec<Stmt> = binds;
            let body: Vec<Stmt> = arm.body;
            for s0 in body.into_iter() {
                full.push(s0);
            }
            let ife: Expr = Expr::If {
                cond,
                then_block: full,
                else_block: acc,
                else_has: has_else,
            };
            acc = one_stmt_vec(Stmt::Expr {
                expr: Box::new(ife),
            });
            has_else = true;
        }
        let mut out: Option<Stmt> = None;
        for s0 in acc.into_iter() {
            out = Some(s0);
        }
        if let Some(st0) = out {
            return Ok(st0);
        }
        Err(self.err_here("intern: slice-match-aufbau"))
    }

    fn parse_slice_match_expr(&mut self) -> Result<Expr, ParseError> {
        let mut vname: String = String::new();
        let mut vfield: String = String::new();
        let mut arms: Vec<SliceArm> = Vec::new();
        let mut wild: Vec<Stmt> = Vec::new();
        let mut wild_has: bool = false;
        self.parse_slice_match_parts(&mut vname, &mut vfield, &mut arms, &mut wild, &mut wild_has)?;
        if arms.is_empty() {
            return Err(self.err_here("slice-match braucht mindestens ein '[...]'-muster"));
        }
        let mut eblock: Vec<Stmt> = wild;
        let mut ehas: bool = wild_has;
        for arm in arms.into_iter().rev() {
            let pat: SlicePat = arm.pat;
            let mut binds: Vec<Stmt> = Vec::new();
            let mut cond: u32 = NO_EXPR;
            self.slice_pat_build(&pat, &vname, &vfield, &mut binds, &mut cond);
            let mut full: Vec<Stmt> = binds;
            let body: Vec<Stmt> = arm.body;
            for s0 in body.into_iter() {
                full.push(s0);
            }
            let ife: Expr = Expr::If {
                cond,
                then_block: full,
                else_block: eblock,
                else_has: ehas,
            };
            eblock = one_stmt_vec(Stmt::Tail {
                expr: Box::new(ife),
            });
            ehas = true;
        }
        let mut out: Option<Expr> = None;
        for s0 in eblock.into_iter() {
            if let Stmt::Tail { expr } = s0 {
                out = Some(*expr);
            }
        }
        if let Some(e0) = out {
            return Ok(e0);
        }
        Err(self.err_here("intern: slice-match-ausdruck"))
    }

    #[allow(unused_assignments)]
    fn rewrite_split_once_iflet(
        &mut self,
        var: &str,
        field: &str,
        is_field: bool,
        method: &str,
        args: &Vec<Expr>,
        binds: &Vec<String>,
        then_body: Vec<Stmt>,
        else_body: Vec<Stmt>,
    ) -> Result<Stmt, ParseError> {
        let mut sep: Expr = args[0].clone();
        let mut sep_len: Expr = Expr::Unreachable;
        let mut cvi: i64 = 0;
        let mut cvi_ok: bool = false;
        let sep0: Expr = sep.clone();
        match sep0 {
            Expr::IntLit { value: cv, .. } => {
                cvi = cv;
                cvi_ok = true;
            }
            _ => {}
        }
        if cvi_ok && cvi >= 0 && cvi < 128 {
            sep = Expr::StrLit {
                value: one_char_string(cvi),
            };
            sep_len = Expr::IntLit {
                value: 1,
                suffix: Ty::Unit,
            };
        }
        match &sep {
            Expr::StrLit { value } => {
                sep_len = Expr::IntLit {
                    value: value.len() as i64,
                    suffix: Ty::Unit,
                };
            }
            Expr::Var(sv) => {
                sep_len = Expr::MethodCall {
                    var: sv.clone(),
                    method: String::from("len"),
                    args: Vec::new(),
                };
            }
            _ => {
                return Err(self.err_here(
                    "split_once/rsplit_once: trenner muss string-literal oder -variable sein",
                ))
            }
        }
        let idx_name = format!("\u{1}so{}", self.pos);
        let zero = self.px(Expr::IntLit {
            value: 0,
            suffix: Ty::Unit,
        });
        let i1 = self.px(Expr::Var(idx_name.clone()));
        let mut recv_e: Expr = Expr::Var(var.to_string());
        if is_field {
            recv_e = Expr::FieldGet {
                var: var.to_string(),
                field: field.to_string(),
            };
        }
        let recv_a = self.px(recv_e.clone());
        let a_init = Expr::StrSlice {
            recv: recv_a,
            start: zero,
            end: i1,
        };
        let i2 = self.px(Expr::Var(idx_name.clone()));
        let sl = self.px(sep_len);
        let bstart = self.px(Expr::Binary {
            op: BinOp::Add,
            lhs: i2,
            rhs: sl,
        });
        let recv_b = self.px(recv_e);
        let b_init = Expr::StrSlice {
            recv: recv_b,
            start: bstart,
            end: NO_EXPR,
        };
        let mut body2: Vec<Stmt> = Vec::new();
        body2.push(Stmt::Let {
            name: binds[0].clone(),
            mutable: false,
            ty: Some(Ty::Str),
            ty_name: None,
            vec_elem: None,
            vec_name: String::new(),
            opt_elem: None,
            opt_name: String::new(),
            init: Box::new(a_init),
            init_has: true,
        });
        body2.push(Stmt::Let {
            name: binds[1].clone(),
            mutable: false,
            ty: Some(Ty::Str),
            ty_name: None,
            vec_elem: None,
            vec_name: String::new(),
            opt_elem: None,
            opt_name: String::new(),
            init: Box::new(b_init),
            init_has: true,
        });
        for s0 in then_body.into_iter() {
            body2.push(s0);
        }
        let find_name: String = if method == "rsplit_once" {
            String::from("rfind")
        } else {
            String::from("find")
        };
        let mut find_expr: Expr = Expr::Unreachable;
        if is_field {
            find_expr = Expr::FieldMethodCall {
                var: var.to_string(),
                field: field.to_string(),
                method: find_name,
                args: vec![sep.clone()],
            };
        } else {
            find_expr = Expr::MethodCall {
                var: var.to_string(),
                method: find_name,
                args: vec![sep.clone()],
            };
        }
        Ok(Stmt::IfLet {
            expr: Box::new(find_expr),
            variant: String::from("Some"),
            tuple: false,
            inner_variant: None,
            tuple_vars: Vec::new(),
            binds: vec![idx_name],
            then_body: body2,
            else_body,
        })
    }

    #[allow(unused_assignments)]
    fn parse_if_let(&mut self) -> Result<Stmt, ParseError> {
        self.eat_kw(Kw::If);
        self.expect_kw(Kw::Let, "'let' nach 'if'")?;
        if self.is_punct(Punct::LBracket) {
            let pat = self.parse_slice_pat()?;
            self.expect_punct(Punct::Assign, "'=' im 'if let'")?;
            let mut vname: String = String::new();
            let mut vfield: String = String::new();
            self.parse_slice_scrut_place(&mut vname, &mut vfield)?;
            let mut binds: Vec<Stmt> = Vec::new();
            let mut cond: u32 = NO_EXPR;
            self.slice_pat_build(&pat, &vname, &vfield, &mut binds, &mut cond);
            let then0 = self.parse_block_tail(true)?;
            let mut else_body: Vec<Stmt> = Vec::new();
            let mut else_has: bool = false;
            if self.eat_kw(Kw::Else) {
                else_has = true;
                if self.is_kw(Kw::If) {
                    self.bump();
                    if self.is_kw(Kw::Let) {
                        let inner = self.parse_if_let()?;
                        else_body = one_stmt_vec(inner);
                    } else {
                        let inner = self.parse_if_expr()?;
                        else_body = one_stmt_vec(Stmt::Expr {
                            expr: Box::new(inner),
                        });
                    }
                } else {
                    else_body = self.parse_block_tail(true)?;
                }
            }
            let mut full: Vec<Stmt> = binds;
            for s0 in then0.into_iter() {
                full.push(s0);
            }
            return Ok(Stmt::Expr {
                expr: Box::new(Expr::If {
                    cond,
                    then_block: full,
                    else_block: else_body,
                    else_has,
                }),
            });
        }
        let first = self.ident()?;
        let sep: bool = self.is_punct(Punct::PathSep);
        let is_opt: bool = first == "Some" || first == "None" || first == "Ok" || first == "Err";
        let mut vname: String = first.clone();
        if sep {
            vname = self.consume_path_segs(first.clone())?;
        }
        if !sep && !is_opt {
            return Err(self.err_here("'if let'-muster braucht 'Enum::Variante'"));
        }
        let mut nested: Option<String> = None;
        let mut inner_binds: Vec<String> = Vec::new();
        let mut tuple = false;
        let mut tuple_vars: Vec<(u32, String, Vec<String>)> = Vec::new();
        let mut binds: Vec<String> = Vec::new();
        let unit_pat: bool = self.is_punct(Punct::LParen)
            && self.peek_punct(1) == Some(Punct::LParen)
            && self.peek_punct(2) == Some(Punct::RParen)
            && self.peek_punct(3) == Some(Punct::RParen);
        if unit_pat {
            self.bump();
            self.bump();
            self.bump();
            self.bump();
        } else if self.is_punct(Punct::LParen) && self.peek_punct(1) == Some(Punct::LParen) {
            self.bump();
            self.bump();
            if !self.is_punct(Punct::RParen) {
                loop {
                    let first = self.parse_bind_ident()?;
                    if first == "_" {
                        binds.push(String::from("_"));
                    } else if self.is_punct(Punct::PathSep) {
                        self.bump();
                        let variant = self.ident()?;
                        let mut vb: Vec<String> = Vec::new();
                        if self.is_punct(Punct::LParen) {
                            vb = self.parse_binds()?;
                        }
                        let synth = format!("\u{1}tv{}", binds.len());
                        binds.push(synth);
                        tuple_vars.push(((binds.len() - 1) as u32, variant, vb));
                    } else {
                        binds.push(first);
                    }
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    break;
                }
            }
            self.expect_punct(Punct::RParen, "')' im tuple-muster")?;
            self.expect_punct(Punct::RParen, "')' nach Some")?;
            tuple = true;
        } else if self.is_punct(Punct::LParen)
            && matches!(
                self.tok_at(self.pos + 1),
                Some(Tok::Ident(_))
            )
            && matches!(
                self.tok_at(self.pos + 2),
                Some(Tok::Punct(Punct::PathSep))
            )
        {
            self.bump();
            let first = self.ident()?;
            let iv = self.consume_path_segs(first)?;
            if self.is_punct(Punct::LParen) {
                inner_binds = self.parse_binds()?;
            } else if self.is_punct(Punct::LBrace) {
                inner_binds = self.parse_binds()?;
            }
            self.expect_punct(Punct::RParen, "')' nach verschachteltem muster")?;
            let pname = format!("\u{1}np{}", self.pos);
            nested = Some(iv);
            binds.push(pname);
        } else {
            self.parse_binds_into(&mut binds)?;
        }
        self.expect_punct(Punct::Assign, "'=' im 'if let'")?;
        let scrut0 = self.parse_expr()?;
        let scrut_expr = self.deref_marker_unwrap(scrut0);
        let mut scrut_match: Expr = scrut_expr.clone();
        loop {
            let mut un0: bool = false;
            if let Expr::Chain { recv, method, args } = &scrut_match {
                if (method == "cloned" || method == "copied") && args.is_empty() {
                    let inner0: Expr = self.ast_of(*recv);
                    scrut_match = inner0;
                    un0 = true;
                }
            }
            if !un0 {
                break;
            }
        }
        let mut then_body = self.parse_block_tail(true)?;
        let mut else_body: Vec<Stmt> = Vec::new();
        if self.eat_kw(Kw::Else) {
            if self.is_kw(Kw::If) {
                self.bump();
                if self.is_kw(Kw::Let) {
                    let inner = self.parse_if_let()?;
                    else_body = one_stmt_vec(inner);
                } else {
                    let inner = self.parse_if_expr()?;
                    let st: Stmt = Stmt::Expr { expr: Box::new(inner) };
                    else_body = one_stmt_vec(st);
                }
            } else {
                else_body = self.parse_block_tail(true)?;
            }
        }
        if tuple {
            if tuple_vars.is_empty() && binds.len() == 2 {
                if let Expr::MethodCall { var, method, args } = &scrut_match {
                    if (method == "split_once" || method == "rsplit_once") && args.len() == 1 {
                        return self.rewrite_split_once_iflet(
                            var,
                            "",
                            false,
                            method,
                            args,
                            &binds,
                            then_body,
                            else_body,
                        );
                    }
                }
                if let Expr::FieldMethodCall { var, field, method, args } = &scrut_match {
                    if (method == "split_once" || method == "rsplit_once") && args.len() == 1 {
                        return self.rewrite_split_once_iflet(
                            var,
                            field,
                            true,
                            method,
                            args,
                            &binds,
                            then_body,
                            else_body,
                        );
                    }
                }
            }
            return Ok(Stmt::IfLet {
                expr: Box::new(scrut_expr),
                variant: vname,
                tuple: true,
                inner_variant: None,
                tuple_vars,
                binds,
                then_body,
                else_body,
            });
        }
        if let Some(iv) = nested {
            let pname = binds[0].clone();
            let stmt_inner = two_arm_match(
                pname,
                None,
                Arm {
                    at_bind: String::new(),
                    variant: Some(iv.clone()),
                    inner: None,
                    guard: None,
                    binds: inner_binds.clone(),
                    body: then_body.clone(),
                },
                Arm {
                    at_bind: String::new(),
                    variant: None,
                    inner: None,
                    guard: None,
                    binds: Vec::new(),
                    body: else_body.clone(),
                },
            );
            let inner = one_stmt_vec(stmt_inner);
            return match scrut_expr {
                Expr::Var(scrutinee) => Ok(mk_iflet_match(
                    scrutinee,
                    None,
                    vname,
                    binds,
                    inner,
                    else_body,
                )),
                Expr::FieldGet { var, field } => Ok(mk_iflet_match(
                    var,
                    Some(field),
                    vname,
                    binds,
                    inner,
                    else_body,
                )),
                other => Ok(Stmt::IfLet {
                    expr: Box::new(other),
                    variant: vname,
                    tuple,
                    inner_variant: Some(iv),
                    tuple_vars: Vec::new(),
                    binds: inner_binds,
                    then_body,
                    else_body,
                }),
            };
        }
        let mut then_v: Expr = Expr::Unreachable;
        let then_has = split_block_tail(&mut then_body, &mut then_v);
        let mut else_v: Expr = Expr::Unreachable;
        let else_has = split_block_tail(&mut else_body, &mut else_v);
        let has_else = !else_body.is_empty() || else_has;
        let then_ok = then_has || block_diverges(&mut then_body);
        let else_ok = else_has || block_diverges(&mut else_body);
        let do_translate = (then_has || else_has) && has_else && then_ok && else_ok;
        match scrut_expr {
            Expr::Var(scrutinee) => {
                if do_translate {
                    let marm = mk_match_arm(vname.clone(), binds.clone(), then_body, opt_expr(then_has, then_v));
                    let wm = mk_match_arm(String::new(), Vec::new(), else_body, opt_expr(else_has, else_v));
                    return Ok(Stmt::Tail {
                        expr: Box::new(mk_match_e(scrutinee, None, marm, wm)),
                    });
                }
                if then_has {
                    then_body.push(Stmt::Tail { expr: Box::new(then_v) });
                }
                if else_has {
                    else_body.push(Stmt::Tail { expr: Box::new(else_v) });
                }
                Ok(two_arm_match(
                    scrutinee,
                    None,
                    Arm {
                        at_bind: String::new(),
                        variant: Some(vname),
                        inner: None,
                        guard: None,
                        binds,
                        body: then_body,
                    },
                    Arm {
                        at_bind: String::new(),
                        variant: None,
                        inner: None,
                        guard: None,
                        binds: Vec::new(),
                        body: else_body,
                    },
                ))
            }
            Expr::FieldGet { var, field } => {
                if do_translate {
                    let marm = mk_match_arm(vname.clone(), binds.clone(), then_body, opt_expr(then_has, then_v));
                    let wm = mk_match_arm(String::new(), Vec::new(), else_body, opt_expr(else_has, else_v));
                    return Ok(Stmt::Tail {
                        expr: Box::new(mk_match_e(var, Some(field), marm, wm)),
                    });
                }
                if then_has {
                    then_body.push(Stmt::Tail { expr: Box::new(then_v) });
                }
                if else_has {
                    else_body.push(Stmt::Tail { expr: Box::new(else_v) });
                }
                Ok(two_arm_match(
                    var,
                    Some(field),
                    Arm {
                        at_bind: String::new(),
                        variant: Some(vname),
                        inner: None,
                        guard: None,
                        binds,
                        body: then_body,
                    },
                    Arm {
                        at_bind: String::new(),
                        variant: None,
                        inner: None,
                        guard: None,
                        binds: Vec::new(),
                        body: else_body,
                    },
                ))
            }
            other => {
                if do_translate {
                    let tmp = format!("\u{1}ib{}", self.pos);
                    let let_stmt: Stmt = Stmt::Let {
                        name: tmp.clone(),
                        mutable: false,
                        ty: None,
                        ty_name: None,
                        vec_elem: None,
                        vec_name: String::new(),
                        opt_elem: None,
                        opt_name: String::new(),
                        init: Box::new(other),
                        init_has: true,
                    };
                    let marm = mk_match_arm(
                        vname.clone(),
                        binds.clone(),
                        then_body,
                        opt_expr(then_has, then_v),
                    );
                    let wm = mk_match_arm(
                        String::new(),
                        Vec::new(),
                        else_body,
                        opt_expr(else_has, else_v),
                    );
                    let me = mk_match_e(tmp, None, marm, wm);
                    let mut blk: Vec<Stmt> = Vec::new();
                    blk.push(let_stmt);
                    blk.push(Stmt::Tail { expr: Box::new(me) });
                    return Ok(Stmt::Tail {
                        expr: Box::new(Expr::Block { body: blk }),
                    });
                }
                if then_has {
                    then_body.push(Stmt::Tail { expr: Box::new(then_v) });
                }
                if else_has {
                    else_body.push(Stmt::Tail { expr: Box::new(else_v) });
                }
                Ok(Stmt::IfLet {
                    expr: Box::new(other),
                    variant: vname,
                    tuple,
                    inner_variant: None,
                    tuple_vars: Vec::new(),
                    binds,
                    then_body,
                    else_body,
                })
            }
        }
    }

    fn match_call_ahead(&self) -> bool {
        if self.int_match_call_ahead() {
            return false;
        }
        if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "None")
            && matches!(self.tok_at(self.pos + 1), Some(Tok::Punct(Punct::LBrace)))
        {
            return true;
        }
        let mut i = self.pos;
        if !matches!(self.tok_at(i), Some(Tok::Ident(_))) {
            return false;
        }
        i += 1;
        loop {
            match self.tok_at(i) {
                Some(Tok::Punct(Punct::LParen)) => return true,
                Some(Tok::Punct(Punct::Dot)) | Some(Tok::Punct(Punct::PathSep)) => {
                    if !matches!(self.tok_at(i + 1), Some(Tok::Ident(_))) {
                        return false;
                    }
                    i += 2;
                }
                _ => return false,
            }
        }
    }

    fn parse_match_call_pat(&mut self) -> Result<MatchPat, ParseError> {
        if self.is_punct(Punct::LParen) {
            self.bump();
            let n0: String = self.parse_bind_ident()?;
            self.expect_punct(Punct::Comma, "',' im tupel-muster")?;
            let n1: String = self.parse_bind_ident()?;
            self.expect_punct(Punct::RParen, "')' im tupel-muster")?;
            let mut items: Vec<Expr> = Vec::new();
            items.push(Expr::Var(n0));
            items.push(Expr::Var(n1));
            let tup: Expr = Expr::TupleLit { items };
            let id: u32 = self.px(tup);
            return Ok(MatchPat::SomeLit(id));
        }
        let first = self.ident()?;
        if first == "_" {
            return Ok(MatchPat::Wild);
        }
        if first == "None" {
            return Ok(MatchPat::NonePat);
        }
        if first == "Some" {
            self.expect_punct(Punct::LParen, "'(' nach Some")?;
            let p = self.match_call_some_pat()?;
            self.expect_punct(Punct::RParen, "')' nach Some")?;
            return Ok(p);
        }
        if first == "Ok" || first == "Err" {
            self.expect_punct(Punct::LParen, "'(' nach Ok/Err")?;
            let mut bind: String = String::from("_");
            if self.is_punct(Punct::LParen) && self.peek_punct(1) == Some(Punct::RParen) {
                self.bump();
                self.bump();
            } else if matches!(self.tok_at(self.pos), Some(Tok::Ident(_)))
                && self.peek_punct(1) == Some(Punct::PathSep)
            {
                self.ident()?;
                while self.is_punct(Punct::PathSep) {
                    self.bump();
                    self.ident()?;
                }
            } else {
                bind = self.ident()?;
            }
            self.expect_punct(Punct::RParen, "')' nach Ok/Err")?;
            if first == "Ok" {
                return Ok(MatchPat::ResOk(bind));
            }
            return Ok(MatchPat::ResErr(bind));
        }
        Err(self.err_here(
            "'match'-aufruf muster braucht 'None', 'Some(..)', 'Ok(..)', 'Err(..)' oder '_'",
        ))
    }

    fn match_call_some_pat(&mut self) -> Result<MatchPat, ParseError> {
        if matches!(self.tok_at(self.pos), Some(Tok::Ident(_)))
            && matches!(
                self.tok_at(self.pos + 1),
                Some(Tok::Punct(Punct::PathSep))
            )
        {
            self.ident()?;
            self.expect_punct(Punct::PathSep, "'::' im match-muster")?;
            let variant = self.ident()?;
            if self.is_punct(Punct::LParen)
                && matches!(self.tok_at(self.pos + 1), Some(Tok::Ident(_)))
                && self.peek_punct(2) == Some(Punct::PathSep)
            {
                self.bump();
                self.ident()?;
                self.expect_punct(Punct::PathSep, "'::' im match-muster")?;
                let inner_variant = self.ident()?;
                self.expect_punct(Punct::RParen, "')' nach innerem muster")?;
                return Ok(MatchPat::SomeEnumNested {
                    variant,
                    inner_variant,
                });
            }
            if matches!(
                self.tok_at(self.pos + 1),
                Some(Tok::Punct(Punct::DotDot))
            ) {
                self.skip_balanced_parens()?;
                return Ok(MatchPat::SomeEnum {
                    variant,
                    binds: Vec::new(),
                });
            }
            let binds = self.parse_binds()?;
            return Ok(MatchPat::SomeEnum { variant, binds });
        }
        if matches!(self.tok_at(self.pos), Some(Tok::Ident(_))) {
            let b = self.ident()?;
            return Ok(MatchPat::SomeBind(b));
        }
        let slv = self.parse_expr()?;
        Ok(MatchPat::SomeLit(self.px(slv)))
    }

    fn mcall_arms_to_marm(
        &mut self,
        arms: &Vec<MatchCallArm>,
        wild: &Vec<MatchCallArm>,
    ) -> Result<(Vec<MArm>, Vec<MArm>), ParseError> {
        let mut out: Vec<MArm> = Vec::new();
        let mut wout: Vec<MArm> = Vec::new();
        let mut i: usize = 0;
        while i < arms.len() {
            let arm: MatchCallArm = arms[i].clone();
            i += 1;
            let mut ma: MArm = MArm {
                at_bind: String::new(),
                variant: String::new(),
                inner: None,
                binds: Vec::new(),
                guard: arm.guard.clone(),
                body: arm.body.clone(),
                val: arm.val.clone(),
            };
            match &arm.pat {
                crate::ast::MatchPat::Wild => {
                    wout.push(MArm {
                        at_bind: String::new(),
                        variant: String::new(),
                        inner: None,
                        binds: Vec::new(),
                        guard: arm.guard.clone(),
                        body: arm.body.clone(),
                        val: arm.val.clone(),
                    });
                    continue;
                }
                crate::ast::MatchPat::NonePat => {
                    ma.variant = String::from("None");
                }
                crate::ast::MatchPat::SomeBind(x) => {
                    ma.variant = String::from("Some");
                    ma.binds.push(x.clone());
                }
                crate::ast::MatchPat::SomeEnum { variant, binds } => {
                    ma.variant = String::from("Some");
                    ma.inner = Some(variant.clone());
                    ma.binds = binds.clone();
                }
                crate::ast::MatchPat::SomeLit(id) => {
                    let lit: Expr = self.ast_of(*id);
                    let synth: String = format!("\u{1}olp{}", self.synth_name);
                    self.synth_name = format!("{}x", self.synth_name);
                    let lhs_id: u32 = self.px(Expr::Var(synth.clone()));
                    let rhs_id: u32 = self.px(lit);
                    let cid: u32 = self.px(Expr::Binary {
                        op: BinOp::Eq,
                        lhs: lhs_id,
                        rhs: rhs_id,
                    });
                    let mut gid: u32 = cid;
                    if let Some(og) = &arm.guard {
                        let ogc: Expr = og.clone();
                        let og_id: u32 = self.px(ogc);
                        gid = self.px(Expr::Binary {
                            op: BinOp::And,
                            lhs: cid,
                            rhs: og_id,
                        });
                    }
                    ma.variant = String::from("Some");
                    ma.binds.push(synth);
                    ma.guard = Some(self.ast_of(gid));
                }
                crate::ast::MatchPat::SomeEnumNested { .. } => {
                    return Err(self.err_here(
                        "literal Option-scrutinee: verschachteltes Some(..)-muster nicht unterstuetzt",
                    ));
                }
                crate::ast::MatchPat::ResOk(_) | crate::ast::MatchPat::ResErr(_) => {
                    return Err(self.err_here(
                        "literal Option-scrutinee: Ok/Err-muster nicht unterstuetzt",
                    ));
                }
            }
            out.push(ma);
        }
        let mut wi: usize = 0;
        while wi < wild.len() {
            let arm: MatchCallArm = wild[wi].clone();
            wi += 1;
            wout.push(MArm {
                at_bind: String::new(),
                variant: String::new(),
                inner: None,
                binds: Vec::new(),
                guard: arm.guard.clone(),
                body: arm.body.clone(),
                val: arm.val.clone(),
            });
        }
        Ok((out, wout))
    }

    fn none_arm_expr(&mut self, arm: &MatchCallArm) -> Expr {
        let mut b: Vec<Stmt> = arm.body.clone();
        if let Some(v) = &arm.val {
            b.push(Stmt::Tail { expr: Box::new(v.clone()) });
        }
        Expr::Block { body: b }
    }

    fn build_none_selected(
        &mut self,
        cands: &Vec<MatchCallArm>,
    ) -> Result<Expr, ParseError> {
        let mut acc: Option<Expr> = None;
        let mut i: usize = cands.len();
        while i > 0 {
            i -= 1;
            let arm: MatchCallArm = cands[i].clone();
            if arm.guard.is_none() {
                acc = Some(self.none_arm_expr(&arm));
                continue;
            }
            let mut tb: Vec<Stmt> = arm.body.clone();
            if let Some(v) = &arm.val {
                tb.push(Stmt::Tail { expr: Box::new(v.clone()) });
            }
            let aex: Expr = match acc {
                Some(a0) => a0,
                None => Expr::Unreachable,
            };
            let mut eb: Vec<Stmt> = Vec::new();
            eb.push(Stmt::Tail { expr: Box::new(aex) });
            let mut gg: Expr = Expr::BoolLit(true);
            if let Some(g0) = &arm.guard {
                let gc: Expr = g0.clone();
                gg = gc;
            }
            let cid: u32 = self.px(gg);
            acc = Some(Expr::If {
                cond: cid,
                then_block: tb,
                else_block: eb,
                else_has: true,
            });
        }
        match acc {
            Some(x) => Ok(x),
            None => Err(self.err_here("match None: None- oder _-arm fehlt")),
        }
    }

    fn desugar_mcall_optlit(
        &mut self,
        init_id: u32,
        arms: Vec<MatchCallArm>,
        wild: Vec<MatchCallArm>,
        as_stmt: bool,
    ) -> Result<Expr, ParseError> {
        let init_e: Expr = self.ast_of(init_id);
        if let Expr::OptLit { some, .. } = &init_e {
            if !*some {
                let mut cands: Vec<MatchCallArm> = Vec::new();
                let mut ci: usize = 0;
                while ci < arms.len() {
                    let a0: MatchCallArm = arms[ci].clone();
                    if matches!(a0.pat, MatchPat::NonePat) || matches!(a0.pat, MatchPat::Wild) {
                        cands.push(a0);
                    }
                    ci += 1;
                }
                let mut cw: usize = 0;
                while cw < wild.len() {
                    let a0: MatchCallArm = wild[cw].clone();
                    if matches!(a0.pat, MatchPat::NonePat) || matches!(a0.pat, MatchPat::Wild) {
                        cands.push(a0);
                    }
                    cw += 1;
                }
                return self.build_none_selected(&cands);
            }
            let (ma, mw) = self.mcall_arms_to_marm(&arms, &wild)?;
            let tmp: String = format!("\u{1}ol{}", self.synth_name);
            self.synth_name = format!("{}x", self.synth_name);
            let letst: Stmt = Stmt::Let {
                name: tmp.clone(),
                mutable: false,
                ty: None,
                ty_name: None,
                vec_elem: None,
                vec_name: String::new(),
                opt_elem: None,
                opt_name: String::new(),
                init: Box::new(init_e),
                init_has: true,
            };
            if as_stmt {
                let mut s_arms: Vec<Arm> = Vec::new();
                let mut ai: usize = 0;
                while ai < ma.len() {
                    let m0: MArm = ma[ai].clone();
                    let mut body: Vec<Stmt> = m0.body.clone();
                    if let Some(v0) = &m0.val {
                        body.push(Stmt::Tail { expr: Box::new(v0.clone()) });
                    }
                    let mut var0: Option<String> = None;
                    if !m0.variant.is_empty() {
                        var0 = Some(m0.variant.clone());
                    }
                    s_arms.push(Arm {
                        variant: var0,
                        inner: m0.inner.clone(),
                        at_bind: m0.at_bind.clone(),
                        binds: m0.binds.clone(),
                        guard: m0.guard.clone(),
                        body,
                    });
                    ai += 1;
                }
                let mut wi: usize = 0;
                while wi < mw.len() {
                    let m0: MArm = mw[wi].clone();
                    let mut body: Vec<Stmt> = m0.body.clone();
                    if let Some(v0) = &m0.val {
                        body.push(Stmt::Tail { expr: Box::new(v0.clone()) });
                    }
                    s_arms.push(Arm {
                        variant: None,
                        inner: None,
                        at_bind: String::new(),
                        binds: Vec::new(),
                        guard: m0.guard.clone(),
                        body,
                    });
                    wi += 1;
                }
                let mst: Stmt = Stmt::Match {
                    scrutinee: tmp,
                    field: None,
                    arms: s_arms,
                };
                return Ok(Expr::Block {
                    body: vec![letst, mst],
                });
            }
            let me: Expr = Expr::MatchE {
                scrutinee: tmp,
                field: None,
                arms: ma,
                wild: mw,
            };
            return Ok(Expr::Block {
                body: vec![letst, Stmt::Tail { expr: Box::new(me) }],
            });
        }
        Ok(Expr::MatchCall {
            init: init_id,
            arms,
            wild,
        })
    }

    fn parse_match_call_expr(&mut self, as_stmt: bool) -> Result<Expr, ParseError> {
        let init0 = self.parse_expr()?;
        let init = self.deref_marker_unwrap(init0);
        self.expect_punct(Punct::LBrace, "'{' nach match-scrutinee")?;
        let mut arms: Vec<MatchCallArm> = Vec::new();
        let mut wild: Vec<MatchCallArm> = Vec::new();
        loop {
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            if !self.more() {
                return Err(self.err_here("erwartet '}'"));
            }
            if self.skip_arm_if_cfg()? {
                continue;
            }
            let mut pats: Vec<MatchPat> = Vec::new();
            loop {
                let pat = self.parse_match_call_pat()?;
                pats.push(pat);
                if !self.eat_punct(Punct::Pipe) {
                    break;
                }
            }
            let mut guard: Option<Expr> = None;
            if self.eat_kw(Kw::If) {
                guard = Some(self.parse_expr()?);
            }
            self.expect_punct(Punct::FatArrow, "'=>' nach muster")?;
            let mut body = self.parse_arm_body_block()?;
            let mut val: Option<Expr> = None;
            take_arm_tail(&mut body, &mut val);
            for pat in pats.into_iter() {
                let arm: MatchCallArm = MatchCallArm {
                    pat,
                    guard: guard.clone(),
                    body: body.clone(),
                    val: val.clone(),
                };
                if matches!(arm.pat, MatchPat::Wild) {
                    wild.push(arm);
                } else {
                    arms.push(arm);
                }
            }
            self.eat_punct(Punct::Comma);
        }
        let init_id: u32 = self.px(init);
        self.desugar_mcall_optlit(init_id, arms, wild, as_stmt)
    }

    fn arm_attr_start(&self, mut i: usize) -> usize {
        while matches!(self.tok_at(i), Some(Tok::Attr(_))) {
            i += 1;
        }
        i
    }

    fn int_match_ahead(&self) -> bool {
        if matches!(
            self.tok_at(self.pos + 1),
            Some(Tok::Punct(Punct::Dot))
        ) {
            return false;
        }
        let a: usize = self.arm_attr_start(self.pos + 2);
        match self.tok_at(a) {
            Some(Tok::Int(..)) => true,
            Some(Tok::Punct(Punct::DotDotEq)) => true,
            Some(Tok::Kw(Kw::True)) | Some(Tok::Kw(Kw::False)) => true,
            Some(Tok::Ident(n)) if n != "_" && n != "Some" && n != "None" && n != "ref" => {
                !matches!(
                    self.tok_at(a + 1),
                    Some(Tok::Punct(Punct::PathSep))
                        | Some(Tok::Punct(Punct::LParen))
                        | Some(Tok::Punct(Punct::LBrace))
                        | Some(Tok::Punct(Punct::At))
                )
            }
            _ => false,
        }
    }

    fn int_match_call_ahead(&self) -> bool {
        let mut i = self.pos;
        let mut depth = 0i32;
        while i < self.toks.len() {
            if let Some(t) = self.tok_at(i) {
                match t {
                    Tok::Punct(Punct::LParen) => depth += 1,
                    Tok::Punct(Punct::RParen) => depth -= 1,
                    Tok::Punct(Punct::LBrace) if depth == 0 => {
                        let a: usize = self.arm_attr_start(i + 1);
                        return match self.tok_at(a) {
                            Some(Tok::Int(..)) => true,
                            Some(Tok::Punct(Punct::DotDotEq)) => true,
                            Some(Tok::Kw(Kw::True)) | Some(Tok::Kw(Kw::False)) => true,
                            Some(Tok::Ident(n)) if n == "_" => true,
                            _ => false,
                        };
                    }
                    _ => {}
                }
            }
            i += 1;
        }
        false
    }

    fn parse_arm_body_block(&mut self) -> Result<Vec<Stmt>, ParseError> {
        if self.is_punct(Punct::LBrace) {
            return self.parse_block_tail(true);
        }
        if self.is_kw(Kw::Return) {
            self.bump();
            let mut value: Option<Expr> = None;
            if !self.is_punct(Punct::Semicolon)
                && !self.is_punct(Punct::RBrace)
                && !self.is_punct(Punct::Comma)
            {
                if self.is_punct(Punct::Star) && self.ret_scalar_ctx {
                    self.deref_ok = true;
                }
                value = Some(self.parse_expr()?);
                self.deref_ok = false;
            }
            self.eat_punct(Punct::Semicolon);
            if let Some(v) = value {
                return Ok(vec![Stmt::Return { value: Box::new(v), has: true }]);
            }
            return Ok(vec![Stmt::Return { value: Box::new(Expr::Unreachable), has: false }]);
        }
        if self.is_kw(Kw::Break) {
            self.bump();
            self.eat_punct(Punct::Semicolon);
            return Ok(vec![Stmt::Break]);
        }
        if self.is_kw(Kw::Continue) {
            self.bump();
            self.eat_punct(Punct::Semicolon);
            return Ok(vec![Stmt::Continue]);
        }
        let e = self.parse_expr()?;
        if let Some(op) = self.compound_assign_op() {
            self.bump();
            let rhs = self.parse_rhs_deref()?;
            self.eat_punct(Punct::Semicolon);
            let value: Expr = Expr::Binary {
                op,
                lhs: self.px(e.clone()),
                rhs: self.px(rhs),
            };
            match &e {
                Expr::Var(name) => {
                    return Ok(vec![Stmt::Assign {
                        name: name.clone(),
                        value: Box::new(value),
                    }])
                }
                Expr::FieldGet { var, field } => {
                    return Ok(vec![Stmt::AssignField {
                        var: var.clone(),
                        field: field.clone(),
                        value: Box::new(value),
                    }])
                }
                Expr::Index { var, idx } => {
                    return Ok(vec![Stmt::StoreIndex {
                        var: var.clone(),
                        idx: idx.clone(),
                        value: Box::new(value),
                    }])
                }
                Expr::FieldIndex { var, field, idx } => {
                    return Ok(vec![Stmt::StoreFieldIndex {
                        var: var.clone(),
                        field: field.clone(),
                        idx: idx.clone(),
                        value: Box::new(value),
                    }])
                }
                Expr::ElemField { var, idx, field } => {
                    return Ok(vec![Stmt::StoreElemField {
                        var: var.clone(),
                        idx: idx.clone(),
                        field: field.clone(),
                        value: Box::new(value),
                    }])
                }
                _ => return Err(self.err_here("verbund-zuweisung nur an variablen")),
            }
        }
        if self.eat_punct(Punct::Assign) {
            let rhs = self.parse_rhs_deref()?;
            self.eat_punct(Punct::Semicolon);
            let chn0 = self.chain_store_name(&e);
            if let Some(cn0) = chn0 {
                return Ok(vec![Stmt::Assign {
                    name: cn0,
                    value: Box::new(rhs),
                }]);
            }
            match &e {
                Expr::Var(name) => {
                    return Ok(vec![Stmt::Assign {
                        name: name.clone(),
                        value: Box::new(rhs),
                    }])
                }
                Expr::FieldGet { var, field } => {
                    return Ok(vec![Stmt::AssignField {
                        var: var.clone(),
                        field: field.clone(),
                        value: Box::new(rhs),
                    }])
                }
                Expr::Index { var, idx } => {
                    return Ok(vec![Stmt::StoreIndex {
                        var: var.clone(),
                        idx: idx.clone(),
                        value: Box::new(rhs),
                    }])
                }
                Expr::FieldIndex { var, field, idx } => {
                    return Ok(vec![Stmt::StoreFieldIndex {
                        var: var.clone(),
                        field: field.clone(),
                        idx: idx.clone(),
                        value: Box::new(rhs),
                    }])
                }
                Expr::ElemField { var, idx, field } => {
                    return Ok(vec![Stmt::StoreElemField {
                        var: var.clone(),
                        idx: idx.clone(),
                        field: field.clone(),
                        value: Box::new(rhs),
                    }])
                }
                _ => return Err(self.err_here("zuweisung nur an variablen")),
            }
        }
        Ok(vec![Stmt::Tail { expr: Box::new(e) }])
    }

    fn int_match_pat_expr(&mut self, bt5: TokPos) -> Result<Expr, ParseError> {
        match bt5.tok {
            Tok::Int(value, suffix) => Ok(Expr::IntLit {
                value,
                suffix: suffix_ty(suffix),
            }),
            Tok::Ident(n) => Ok(Expr::Var(n)),
            Tok::Kw(Kw::True) => Ok(Expr::BoolLit(true)),
            Tok::Kw(Kw::False) => Ok(Expr::BoolLit(false)),
            _other => Err(self.err_at(
                self.pos.saturating_sub(1),
                "int-match-pattern erwartet",
            )),
        }
    }

    fn int_pat_cond(&mut self, scrutinee: &Expr, pat: &Expr) -> Expr {
        Expr::Binary {
            op: BinOp::Eq,
            lhs: self.px(scrutinee.clone()),
            rhs: self.px(pat.clone()),
        }
    }

    fn int_range_cond(
        &mut self,
        scrutinee: &Expr,
        lo: &Expr,
        hi: &Expr,
        incl: bool,
        has_lo: bool,
    ) -> Expr {
        let sc_hi: u32 = self.px(scrutinee.clone());
        let hi_id: u32 = self.px(hi.clone());
        let mut cmp_hi: BinOp = BinOp::Lt;
        if incl {
            cmp_hi = BinOp::Le;
        }
        let mut cond: Expr = Expr::Binary {
            op: cmp_hi,
            lhs: sc_hi,
            rhs: hi_id,
        };
        if has_lo {
            let sc_lo: u32 = self.px(scrutinee.clone());
            let lo_id: u32 = self.px(lo.clone());
            let ge: Expr = Expr::Binary {
                op: BinOp::Ge,
                lhs: sc_lo,
                rhs: lo_id,
            };
            let ge_id: u32 = self.px(ge);
            let hi_cond_id: u32 = self.px(cond);
            cond = Expr::Binary {
                op: BinOp::And,
                lhs: ge_id,
                rhs: hi_cond_id,
            };
        }
        cond
    }

    fn parse_int_match_expr(&mut self) -> Result<Expr, ParseError> {
        let scrutinee = self.parse_expr()?;
        self.expect_punct(Punct::LBrace, "'{' nach match-scrutinee")?;
        let mut arms: Vec<IntArm> = Vec::new();
        let mut wild: Vec<Stmt> = Vec::new();
        let mut has_wild: bool = false;
        let mut saw_t: bool = false;
        let mut saw_f: bool = false;
        loop {
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            if !self.more() {
                return Err(self.err_here("erwartet '}'"));
            }
            if self.skip_arm_if_cfg()? {
                continue;
            }
            if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "_") {
                self.bump();
                if has_wild {
                    return Err(self.err_here("mehrere '_'-arme"));
                }
                has_wild = true;
                self.expect_punct(Punct::FatArrow, "'=>' nach pattern")?;
                let blk = self.parse_arm_body_block()?;
                wild = blk;
            } else {
                let mut conds: Vec<Expr> = Vec::new();
                let mut bind: String = String::new();
                let mut alt_count: usize = 0;
                loop {
                    let bt5 = self.bump();
                    alt_count += 1;
                    if let Tok::Punct(Punct::DotDotEq) = bt5.tok {
                        let e2 = self.bump();
                        let hi = self.int_match_pat_expr(e2)?;
                        let lo_dummy: Expr = Expr::IntLit {
                            value: 0,
                            suffix: Ty::Unit,
                        };
                        let rc = self.int_range_cond(&scrutinee, &lo_dummy, &hi, true, false);
                        conds.push(rc);
                    } else {
                        let p = self.int_match_pat_expr(bt5.clone())?;
                        if self.is_punct(Punct::DotDotEq) || self.is_punct(Punct::DotDot) {
                            let incl: bool = self.is_punct(Punct::DotDotEq);
                            self.bump();
                            let e2 = self.bump();
                            let hi = self.int_match_pat_expr(e2)?;
                            let rc = self.int_range_cond(&scrutinee, &p, &hi, incl, true);
                            conds.push(rc);
                        } else {
                            let mut is_bind: bool = false;
                            if let Tok::Ident(n) = &bt5.tok {
                                if !self.is_known_const(n) {
                                    is_bind = true;
                                    bind = n.clone();
                                }
                            }
                            if is_bind {
                                conds.push(Expr::BoolLit(true));
                            } else {
                                if let Expr::BoolLit(b) = &p {
                                    if *b {
                                        saw_t = true;
                                    } else {
                                        saw_f = true;
                                    }
                                }
                                let c0 = self.int_pat_cond(&scrutinee, &p);
                                conds.push(c0);
                            }
                        }
                    }
                    if self.eat_punct(Punct::Pipe) {
                        continue;
                    }
                    break;
                }
                if !bind.is_empty() && alt_count > 1 {
                    return Err(self.err_here(
                        "or-pattern mit bindung im int-match wird nicht unterstützt",
                    ));
                }
                let mut guard: Expr = Expr::Unreachable;
                let mut has_guard: bool = false;
                if self.is_kw(Kw::If) {
                    self.bump();
                    let g = self.parse_expr()?;
                    guard = g;
                    has_guard = true;
                }
                self.expect_punct(Punct::FatArrow, "'=>' nach pattern")?;
                let mut blk = self.parse_arm_body_block()?;
                if !bind.is_empty() {
                    let mut blk2: Vec<Stmt> = Vec::new();
                    blk2.push(Stmt::Let {
                        name: bind.clone(),
                        mutable: false,
                        ty: None,
                        ty_name: None,
                        vec_elem: None,
                        vec_name: String::new(),
                        opt_elem: None,
                        opt_name: String::new(),
                        init: Box::new(scrutinee.clone()),
                        init_has: true,
                    });
                    for s0 in blk.into_iter() {
                        blk2.push(s0);
                    }
                    blk = blk2;
                }
                let mut catch_all: bool = false;
                if !bind.is_empty() && !has_guard && conds.len() == 1 {
                    let c0: Expr = conds[0].clone();
                    if let Expr::BoolLit(b0) = c0 {
                        if b0 {
                            catch_all = true;
                        }
                    }
                }
                if catch_all {
                    if !has_wild {
                        has_wild = true;
                        wild = blk.clone();
                    }
                } else {
                    arms.push(IntArm {
                        conds,
                        body: blk,
                        bind,
                        guard,
                        has_guard,
                    });
                }
            }
            self.eat_punct(Punct::Comma);
        }
        if !has_wild {
            if saw_t && saw_f {
                has_wild = true;
                wild = one_stmt_vec(Stmt::Tail {
                    expr: Box::new(Expr::Unreachable),
                });
            }
        }
        if !has_wild {
            return Err(self.err_here("match braucht '_'-fallback-arm"));
        }
        let mut else_block: Vec<Stmt> = wild;
        if arms.is_empty() {
            if else_block.len() == 1 {
                let mut e0: Expr = Expr::Unreachable;
                if split_last_tail(&else_block, &mut e0) {
                    return Ok(e0);
                }
            }
            return Err(self.err_here("match mit nur '_'-arm braucht einen wert"));
        }
        for arm in arms.into_iter().rev() {
            let mut cond_id: u32 = 0;
            let mut ci: usize = 0;
            while ci < arm.conds.len() {
                let cnd: Expr = arm.conds[ci].clone();
                let rid: u32 = self.px(cnd);
                if ci == 0 {
                    cond_id = rid;
                } else {
                    cond_id = self.px(Expr::Binary {
                        op: BinOp::Or,
                        lhs: cond_id,
                        rhs: rid,
                    });
                }
                ci += 1;
            }
            if arm.has_guard {
                let mut gexpr: Expr = arm.guard;
                if !arm.bind.is_empty() {
                    let mut gbody: Vec<Stmt> = Vec::new();
                    gbody.push(Stmt::Let {
                        name: arm.bind.clone(),
                        mutable: false,
                        ty: None,
                        ty_name: None,
                        vec_elem: None,
                        vec_name: String::new(),
                        opt_elem: None,
                        opt_name: String::new(),
                        init: Box::new(scrutinee.clone()),
                        init_has: true,
                    });
                    gbody.push(Stmt::Tail {
                        expr: Box::new(gexpr),
                    });
                    gexpr = Expr::Block { body: gbody };
                }
                let gid: u32 = self.px(gexpr);
                cond_id = self.px(Expr::Binary {
                    op: BinOp::And,
                    lhs: cond_id,
                    rhs: gid,
                });
            }
            let ifx: Expr = Expr::If {
                cond: cond_id,
                then_block: arm.body,
                else_block,
                else_has: true,
            };
            else_block = one_stmt_vec(Stmt::Tail { expr: Box::new(ifx) });
        }
        if else_block.len() == 1 {
            let mut e0: Expr = Expr::Unreachable;
            if split_last_tail(&else_block, &mut e0) {
                return Ok(e0);
            }
            return Err(self.err_here("intern: int-match-aufbau"));
        }
        Err(self.err_here("intern: int-match-aufbau"))
    }

    fn str_match_ahead(&self) -> bool {
        let a: usize = self.arm_attr_start(self.pos + 2);
        matches!(self.tok_at(a), Some(Tok::Str(_)))
    }

    fn tuple_match_ahead(&self) -> bool {
        if !self.is_punct(Punct::LParen) {
            return false;
        }
        let mut depth = 0i32;
        let mut i = self.pos;
        let mut comma = false;
        while i < self.toks.len() {
            if let Some(t) = self.tok_at(i) {
                match t {
                    Tok::Punct(Punct::LParen) => depth += 1,
                    Tok::Punct(Punct::RParen) => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                    }
                    Tok::Punct(Punct::Comma) if depth == 1 => comma = true,
                    _ => {}
                };
            }
            i += 1;
        }
        comma
    }

    fn tpat_cond(&mut self, elem: &Expr, pat: &TPat) -> Option<Expr> {
        match pat {
            TPat::Wild => None,
            TPat::NonePat => Some(Expr::Chain {
                recv: self.px(elem.clone()),
                method: "is_none".to_string(),
                args: Vec::new(),
            }),
            TPat::SomeAny => Some(Expr::Chain {
                recv: self.px(elem.clone()),
                method: "is_some".to_string(),
                args: Vec::new(),
            }),
            TPat::SomeLit(lit) => {
                let dflt: Vec<Expr> = vec![Expr::IntLit {
                    value: -1,
                    suffix: Ty::Unit,
                }];
                let u: Expr = self.opt_unwrap_or_call(elem, dflt);
                Some(Expr::Binary {
                    op: BinOp::Eq,
                    lhs: self.px(u),
                    rhs: self.px(lit.clone()),
                })
            }
            TPat::Eq(lit) => Some(Expr::Binary {
                op: BinOp::Eq,
                lhs: self.px(elem.clone()),
                rhs: self.px(lit.clone()),
            }),
        }
    }

    fn parse_tpat(&mut self) -> Result<TPat, ParseError> {
        if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "_") {
            self.bump();
            return Ok(TPat::Wild);
        }
        if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "None") {
            self.bump();
            return Ok(TPat::NonePat);
        }
        if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "Some") {
            self.bump();
            self.expect_punct(Punct::LParen, "'(' nach Some")?;
            if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "_") {
                self.bump();
                self.expect_punct(Punct::RParen, "')' nach Some")?;
                return Ok(TPat::SomeAny);
            }
            let e = self.parse_expr()?;
            let lit: TPat = TPat::SomeLit(e);
            self.expect_punct(Punct::RParen, "')' nach Some")?;
            return Ok(lit);
        }
        Ok(TPat::Eq(self.parse_expr()?))
    }

    fn parse_tuple_match_expr(&mut self) -> Result<Expr, ParseError> {
        self.expect_punct(Punct::LParen, "'(' nach match")?;
        let mut elems: Vec<u32> = Vec::new();
        if !self.is_punct(Punct::RParen) {
            loop {
                let e = self.parse_expr()?;
                elems.push(self.px(e));
                if self.eat_punct(Punct::Comma) {
                    if self.is_punct(Punct::RParen) {
                        break;
                    }
                    continue;
                }
                break;
            }
        }
        self.expect_punct(Punct::RParen, "')'")?;
        self.expect_punct(Punct::LBrace, "'{' nach tuple-scrutinee")?;
        let mut arms: Vec<(u32, Vec<Stmt>)> = Vec::new();
        let mut wild: Vec<Stmt> = Vec::new();
        let mut has_wild: bool = false;
        loop {
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            if !self.more() {
                return Err(self.err_here("erwartet '}'"));
            }
            if self.skip_arm_if_cfg()? {
                continue;
            }
            let is_wild = matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "_")
                && matches!(self.tok_at(self.pos + 1), Some(Tok::Punct(Punct::FatArrow)));
            if is_wild {
                self.bump();
                self.expect_punct(Punct::FatArrow, "'=>' nach _")?;
                has_wild = true;
                wild = self.parse_arm_body_block()?;
            } else {
                let mut arm_cond: u32 = 0;
                let mut have_arm: bool = false;
                loop {
                    self.expect_punct(Punct::LParen, "'(' im tuple-muster")?;
                    let mut pats: Vec<TPat> = Vec::new();
                    if !self.is_punct(Punct::RParen) {
                        loop {
                            let pat = self.parse_tpat()?;
                            pats.push(pat);
                            if self.eat_punct(Punct::Comma) {
                                if self.is_punct(Punct::RParen) {
                                    break;
                                }
                                continue;
                            }
                            break;
                        }
                    }
                    self.expect_punct(Punct::RParen, "')' im tuple-muster")?;
                    if pats.len() != elems.len() {
                        return Err(self.err_here(&format!(
                            "tuple-muster: {} elemente erwartet, {} angegebene",
                            elems.len(),
                            pats.len()
                        )));
                    }
                    let mut cid: u32 = 0;
                    let mut have_c: bool = false;
                    for (i, p) in pats.iter().enumerate() {
                        let eid = elems[i];
                        let e_owned = self.ast_of(eid);
                        let cc = self.tpat_cond(&e_owned, p);
                        if let Some(c) = cc {
                            let rid = self.px(c);
                            if have_c {
                                cid = self.px(Expr::Binary {
                                    op: BinOp::And,
                                    lhs: cid,
                                    rhs: rid,
                                });
                            } else {
                                cid = rid;
                                have_c = true;
                            }
                        }
                    }
                    if have_c {
                        if have_arm {
                            arm_cond = self.px(Expr::Binary {
                                op: BinOp::Or,
                                lhs: arm_cond,
                                rhs: cid,
                            });
                        } else {
                            arm_cond = cid;
                            have_arm = true;
                        }
                    }
                    if self.eat_punct(Punct::Pipe) {
                        continue;
                    }
                    break;
                }
                if !have_arm {
                    return Err(self.err_here(
                        "tuple-muster ohne bedingung (alle wildcards) nicht unterstuetzt",
                    ));
                }
                self.expect_punct(Punct::FatArrow, "'=>' nach tuple-muster")?;
                let blk = self.parse_arm_body_block()?;
                arms.push((arm_cond, blk));
            }
            self.eat_punct(Punct::Comma);
        }
        if !has_wild {
            return Err(self.err_here("match braucht '_'-fallback-arm"));
        }
        let mut else_block: Vec<Stmt> = wild;
        for (cond, blk) in arms.into_iter().rev() {
            let ifx: Expr = Expr::If {
                cond,
                then_block: blk,
                else_block,
                else_has: true,
            };
            else_block = one_stmt_vec(Stmt::Tail { expr: Box::new(ifx) });
        }
        if else_block.len() == 1 {
            let mut e0: Expr = Expr::Unreachable;
            if split_last_tail(&else_block, &mut e0) {
                return Ok(e0);
            }
            return Err(self.err_here("intern: tuple-match-aufbau"));
        }
        Err(self.err_here("intern: tuple-match-aufbau"))
    }

    fn str_match_pat_text(&mut self, bt6: TokPos) -> Result<String, ParseError> {
        match bt6.tok {
            Tok::Str(text) => Ok(text),
            _other => Err(self.err_at(
                self.pos.saturating_sub(1),
                "string-match-pattern erwartet",
            )),
        }
    }

    fn parse_str_match_expr(&mut self) -> Result<Expr, ParseError> {
        let scrutinee = self.ident()?;
        self.expect_punct(Punct::LBrace, "'{' nach match-scrutinee")?;
        let mut arms: Vec<(Vec<Expr>, Vec<Stmt>)> = Vec::new();
        let mut wild: Vec<Stmt> = Vec::new();
        let mut has_wild: bool = false;
        loop {
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            if !self.more() {
                return Err(self.err_here("erwartet '}'"));
            }
            if self.skip_arm_if_cfg()? {
                continue;
            }
            if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "_") {
                self.bump();
                if has_wild {
                    return Err(self.err_here("mehrere '_'-arme"));
                }
                has_wild = true;
                self.expect_punct(Punct::FatArrow, "'=>' nach pattern")?;
                wild = self.parse_arm_body_block()?;
            } else {
                let mut pats: Vec<Expr> = Vec::new();
                loop {
                    let bt6 = self.bump();
                    let text = self.str_match_pat_text(bt6)?;
                    pats.push(Expr::StrLit { value: text });
                    if self.eat_punct(Punct::Pipe) {
                        continue;
                    }
                    break;
                }
                self.expect_punct(Punct::FatArrow, "'=>' nach pattern")?;
                let blk = self.parse_arm_body_block()?;
                arms.push((pats, blk));
            }
            self.eat_punct(Punct::Comma);
        }
        if !has_wild {
            return Err(self.err_here("match braucht '_'-fallback-arm"));
        }
        let mut else_block: Vec<Stmt> = wild;
        let scrut_expr: Expr = Expr::Var(scrutinee.clone());
        for (pats, blk) in arms.into_iter().rev() {
            let mut cond_id: u32 = 0;
            let mut have_cond: bool = false;
            for p in pats.iter() {
                let r = self.int_pat_cond(&scrut_expr, p);
                let rid = self.px(r);
                if have_cond {
                    cond_id = self.px(Expr::Binary {
                        op: BinOp::Or,
                        lhs: cond_id,
                        rhs: rid,
                    });
                } else {
                    cond_id = rid;
                    have_cond = true;
                }
            }
            let ifx: Expr = Expr::If {
                cond: cond_id,
                then_block: blk,
                else_block,
                else_has: true,
            };
            else_block = one_stmt_vec(Stmt::Tail { expr: Box::new(ifx) });
        }
        if else_block.len() == 1 {
            let mut e0: Expr = Expr::Unreachable;
            if split_last_tail(&else_block, &mut e0) {
                return Ok(e0);
            }
            return Err(self.err_here("intern: str-match-aufbau"));
        }
        Err(self.err_here("intern: str-match-aufbau"))
    }

    fn parse_bind_ident(&mut self) -> Result<String, ParseError> {
        let mut is_ref: bool = false;
        if let Some(Tok::Ident(r0)) = self.tok_at(self.pos) {
            if r0 == "ref" {
                self.bump();
                is_ref = true;
            }
        }
        if is_ref && self.is_kw(Kw::Mut) {
            return Err(self.err_here("'ref mut'-muster wird nicht unterstützt (nur 'ref')"));
        }
        if self.is_kw(Kw::Mut) {
            return Err(self.err_here("'mut'-muster wird nicht unterstützt (nur 'ref')"));
        }
        self.ident()
    }

    fn parse_binds(&mut self) -> Result<Vec<String>, ParseError> {
        let mut bs: Vec<String> = Vec::new();
        self.parse_binds_into(&mut bs)?;
        Ok(bs)
    }

    fn parse_binds_into(&mut self, bs: &mut Vec<String>) -> Result<(), ParseError> {
        if self.eat_punct(Punct::LParen) {
            if self.is_punct(Punct::DotDot) {
                self.bump();
                self.expect_punct(Punct::RParen, "')'")?;
                return Ok(());
            }
            if !self.is_punct(Punct::RParen) {
                loop {
                    let bname: String = self.parse_bind_ident()?;
                    if bname != "_" && self.is_punct(Punct::At) {
                        self.bump();
                        let lo_bt = self.bump();
                        let mut lo: i64 = 0;
                        let mut lsuf: OptTy = OptTy::None;
                        match lo_bt.tok {
                            Tok::Int(v, s) => {
                                lo = v;
                                lsuf = s;
                            }
                            _ => {}
                        }
                        let mut incl: bool = false;
                        if self.is_punct(Punct::DotDotEq) {
                            incl = true;
                            self.bump();
                        } else if self.is_punct(Punct::DotDot) {
                            self.bump();
                        }
                        let hi_bt = self.bump();
                        let mut hi: i64 = 0;
                        let mut hsuf: OptTy = OptTy::None;
                        match hi_bt.tok {
                            Tok::Int(v, s) => {
                                hi = v;
                                hsuf = s;
                            }
                            _ => {}
                        }
                        let bv: Expr = Expr::Var(bname.clone());
                        let ge: Expr = Expr::Binary {
                            op: BinOp::Ge,
                            lhs: self.px(bv.clone()),
                            rhs: self.px(Expr::IntLit {
                                value: lo,
                                suffix: suffix_ty(lsuf),
                            }),
                        };
                        let mut hop: BinOp = BinOp::Lt;
                        if incl {
                            hop = BinOp::Le;
                        }
                        let le: Expr = Expr::Binary {
                            op: hop,
                            lhs: self.px(bv),
                            rhs: self.px(Expr::IntLit {
                                value: hi,
                                suffix: suffix_ty(hsuf),
                            }),
                        };
                        let cond: Expr = Expr::Binary {
                            op: BinOp::And,
                            lhs: self.px(ge),
                            rhs: self.px(le),
                        };
                        if self.has_rng_guard {
                            let old_id: u32 = self.rng_gid;
                            let oldg: Expr = self.exprs[old_id as usize].clone();
                            let cid: u32 = self.px(cond);
                            let cge: Expr = self.exprs[cid as usize].clone();
                            let l_id: u32 = self.px(oldg);
                            let r_id: u32 = self.px(cge);
                            let nb: Expr = Expr::Binary {
                                op: BinOp::And,
                                lhs: l_id,
                                rhs: r_id,
                            };
                            self.rng_gid = self.px(nb);
                        } else {
                            self.rng_gid = self.px(cond);
                            self.has_rng_guard = true;
                        }
                    }
                    bs.push(bname);
                    if self.eat_punct(Punct::Comma) {
                        continue;
                    }
                    break;
                }
            }
            self.expect_punct(Punct::RParen, "')'")?;
            return Ok(());
        }
        if self.eat_punct(Punct::LBrace) {
            if !self.is_punct(Punct::RBrace) {
                loop {
                    if self.is_punct(Punct::DotDot) {
                        self.bump();
                        break;
                    }
                    if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "ref") {
                        self.bump();
                        if self.is_kw(Kw::Mut) {
                            return Err(self.err_here(
                                "'ref mut'-muster wird nicht unterstützt (nur 'ref')",
                            ));
                        }
                        bs.push(self.ident()?);
                        if self.eat_punct(Punct::Comma) {
                            if self.is_punct(Punct::RBrace) {
                                break;
                            }
                            continue;
                        }
                        break;
                    }
                    let fname = self.ident()?;
                    if self.is_punct(Punct::Colon) {
                        self.bump();
                        if matches!(self.tok_at(self.pos), Some(Tok::Ident(n)) if n == "_")
                        {
                            self.bump();
                            bs.push("_".to_string());
                        } else {
                            let bname = self.parse_bind_ident()?;
                            bs.push(format!("{fname}\u{1}{bname}"));
                        }
                    } else {
                        bs.push(fname);
                    }
                    if self.eat_punct(Punct::Comma) {
                        if self.is_punct(Punct::RBrace) {
                            break;
                        }
                        continue;
                    }
                    break;
                }
            }
            self.expect_punct(Punct::RBrace, "'}'")?;
        }
        Ok(())
    }

    fn field_ahead(&self) -> bool {
        let mut kind: i32 = 0;
        if let Some(t) = self.tok_at(self.pos + 1) {
            match t {
                Tok::Ident(_) => {
                    kind = 1;
                }
                Tok::Int(_, _) => {
                    kind = 2;
                }
                _ => {}
            }
        }
        if kind == 0 {
            return false;
        }
        !matches!(
            self.tok_at(self.pos + 2),
            Some(Tok::Punct(Punct::LParen))
        )
    }

    fn field_name(&mut self) -> Result<String, ParseError> {
        if let Some(Tok::Ident(n)) = self.tok_at(self.pos) {
            self.bump();
            return Ok(n);
        }
        if let Some(Tok::Int(v, _)) = self.tok_at(self.pos) {
            self.bump();
            return Ok(format!("f{}", v as i32));
        }
        Err(self.err_here("feldname erwartet"))
    }

    fn parse_match_alt(&mut self, first: String) -> Result<MatchAlt, ParseError> {
        let variant = self.consume_path_segs(first)?;
        if self.is_punct(Punct::LParen) {
            let nested = matches!(
                self.tok_at(self.pos + 1),
                Some(Tok::Ident(_))
            ) && self.peek_punct(2) == Some(Punct::PathSep);
            if nested {
                self.bump();
                self.ident()?;
                self.expect_punct(Punct::PathSep, "'::' im match-muster")?;
                let inner = self.ident()?;
                let ibinds: Vec<String> = self.parse_binds()?;
                self.expect_punct(Punct::RParen, "')' nach innerem muster")?;
                return Ok(MatchAlt {
                    variant,
                    inner: Some(inner),
                    binds: ibinds,
                });
            }
            let binds = self.parse_binds()?;
            return Ok(MatchAlt {
                variant,
                inner: None,
                binds,
            });
        }
        if self.is_punct(Punct::LBrace) {
            let binds = self.parse_binds()?;
            return Ok(MatchAlt {
                variant,
                inner: None,
                binds,
            });
        }
        Ok(MatchAlt {
            variant,
            inner: None,
            binds: Vec::new(),
        })
    }

    fn some_inner_ahead(&self) -> bool {
        if !self.is_punct(Punct::LParen) {
            return false;
        }
        if !matches!(self.tok_at(self.pos + 1), Some(Tok::Ident(_))) {
            return false;
        }
        if self.peek_punct(2) != Some(Punct::PathSep) {
            return false;
        }
        true
    }

    fn parse_some_inner_alt(&mut self) -> Result<MatchAlt, ParseError> {
        self.expect_punct(Punct::LParen, "'(' nach Some")?;
        let mut segs: Vec<String> = Vec::new();
        segs.push(self.ident()?);
        while self.is_punct(Punct::PathSep) {
            self.bump();
            segs.push(self.ident()?);
        }
        if segs.len() < 2 {
            return Err(self.err_here("inneres enum-muster braucht 'Enum::Variante'"));
        }
        let variant: String = segs[segs.len() - 1].clone();
        let mut binds: Vec<String> = Vec::new();
        if self.is_punct(Punct::LParen) {
            binds = self.parse_binds()?;
        }
        if self.is_punct(Punct::LBrace) {
            return Err(self.err_here(
                "struct-variante im Some(...)-muster nicht unterstützt",
            ));
        }
        self.expect_punct(Punct::RParen, "')' nach Some(...)-muster")?;
        Ok(MatchAlt {
            variant: String::from("Some"),
            inner: Some(variant),
            binds,
        })
    }

    fn parse_match_common(
        &mut self,
    ) -> Result<(String, Option<String>, Vec<MatchArmGroup>), ParseError> {
        if self.is_punct(Punct::Amp) {
            self.bump();
            self.eat_kw(Kw::Mut);
        }
        while self.is_punct(Punct::Star) {
            self.bump();
        }
        let scrutinee = self.ident()?;
        let mut field: Option<String> = None;
        if self.eat_punct(Punct::Dot) {
            field = Some(self.ident()?);
        }
        self.expect_punct(Punct::LBrace, "'{' nach match-scrutinee")?;
        let mut arms: Vec<MatchArmGroup> = Vec::new();
        loop {
            if self.is_punct(Punct::RBrace) {
                self.bump();
                break;
            }
            if !self.more() {
                return Err(self.err_here("erwartet '}'"));
            }
            if self.skip_arm_if_cfg()? {
                continue;
            }
            self.has_rng_guard = false;
            let mut first = self.ident()?;
            if first == "ref" {
                self.eat_kw(Kw::Mut);
                first = self.ident()?;
            }
            let mut at_bind: String = String::new();
            let mut pname: String = first.clone();
            let mut at_wild: String = String::new();
            if self.is_punct(Punct::At) {
                self.bump();
                at_bind = first;
                pname = self.ident()?;
                if pname == "_" {
                    at_wild = at_bind.clone();
                    at_bind = String::new();
                    pname = String::from("_");
                }
            }
            let mut alts: Vec<MatchAlt> = Vec::new();
            let mut binds: Vec<String> = Vec::new();
            let mut whole_bind: Option<String> = None;
            if pname == "_" {
                binds = self.parse_binds()?;
            } else if pname == "Some" && self.some_inner_ahead() {
                let alt0 = self.parse_some_inner_alt()?;
                binds = alt0.binds.clone();
                alts.push(alt0);
            } else if pname == "Some"
                || pname == "None"
                || pname == "Ok"
                || pname == "Err"
            {
                binds = self.parse_binds()?;
                alts.push(MatchAlt {
                    variant: pname,
                    inner: None,
                    binds: binds.clone(),
                });
            } else if !self.is_punct(Punct::PathSep) {
                whole_bind = Some(pname);
            } else {
                let a0 = self.parse_match_alt(pname)?;
                if !a0.binds.is_empty() {
                    binds = a0.binds.clone();
                }
                alts.push(a0);
                while self.is_punct(Punct::Pipe) {
                    self.bump();
                    let f2 = self.ident()?;
                    let a2 = self.parse_match_alt(f2)?;
                    if binds.is_empty() && !a2.binds.is_empty() {
                        binds = a2.binds.clone();
                    }
                    alts.push(a2);
                }
            }
            if !at_wild.is_empty() {
                binds = vec![at_wild];
            }
            if let Some(wb) = whole_bind {
                binds = vec![wb];
            }
            let mut guard: Option<Expr> = None;
            if self.has_rng_guard {
                let gid: u32 = self.rng_gid;
                let g0: Expr = self.exprs[gid as usize].clone();
                guard = Some(g0);
                self.has_rng_guard = false;
            }
            if self.eat_kw(Kw::If) {
                let g2: Expr = self.parse_expr()?;
                if let Some(gprev) = guard {
                    guard = Some(Expr::Binary {
                        op: BinOp::And,
                        lhs: self.px(gprev),
                        rhs: self.px(g2),
                    });
                } else {
                    guard = Some(g2);
                }
            }
            self.expect_punct(Punct::FatArrow, "'=>' nach variant")?;
            let mut body = self.parse_arm_body_block()?;
            let mut val: Option<Expr> = None;
            take_arm_tail(&mut body, &mut val);
            let group: MatchArmGroup = MatchArmGroup {
                alts,
                at_bind,
                binds,
                body,
                val,
                guard,
            };
            arms.push(group);
            self.eat_punct(Punct::Comma);
        }
        Ok((scrutinee, field, arms))
    }

    fn parse_match_expr(&mut self) -> Result<Expr, ParseError> {
        let (scrutinee, field, arm_data) = self.parse_match_common()?;
        let mut arms: Vec<MArm> = Vec::new();
        let mut wild: Vec<MArm> = Vec::new();
        for group in arm_data.into_iter() {
            if group.alts.is_empty() {
                wild.push(MArm {
                    at_bind: group.at_bind.clone(),
                    variant: String::new(),
                    inner: None,
                    binds: group.binds,
                    guard: group.guard,
                    body: group.body,
                    val: group.val,
                });
                continue;
            }
            for alt in group.alts.into_iter() {
                arms.push(MArm {
                    at_bind: group.at_bind.clone(),
                    variant: alt.variant,
                    inner: alt.inner,
                    binds: alt.binds,
                    guard: group.guard.clone(),
                    body: group.body.clone(),
                    val: group.val.clone(),
                });
            }
        }
        Ok(Expr::MatchE {
            scrutinee,
            field,
            arms,
            wild,
        })
    }

    fn if_let_pat_after_some(&mut self) -> Result<MatchPat, ParseError> {
        if matches!(self.tok_at(self.pos), Some(Tok::Ident(_)))
            && self.peek_punct(1) == Some(Punct::PathSep)
        {
            self.ident()?;
            self.expect_punct(Punct::PathSep, "'::' im if-let-muster")?;
            let variant = self.ident()?;
            if self.is_punct(Punct::LParen)
                && matches!(self.tok_at(self.pos + 1), Some(Tok::Ident(_)))
                && self.peek_punct(2) == Some(Punct::PathSep)
            {
                self.bump();
                self.ident()?;
                self.expect_punct(Punct::PathSep, "'::' im if-let-muster")?;
                let inner_variant = self.ident()?;
                self.expect_punct(Punct::RParen, "')' nach innerem muster")?;
                return Ok(MatchPat::SomeEnumNested {
                    variant,
                    inner_variant,
                });
            }
            let mut binds: Vec<String> = Vec::new();
            if self.is_punct(Punct::LParen) {
                binds = self.parse_binds()?;
            }
            return Ok(MatchPat::SomeEnum { variant, binds });
        }
        let b = self.parse_bind_ident()?;
        if b == "_" {
            return Err(self.err_here("'if let Some(x)'-ausdruck braucht eine bindung"));
        }
        Ok(MatchPat::SomeBind(b))
    }

    fn parse_if_let_expr(&mut self) -> Result<Expr, ParseError> {
        self.expect_kw(Kw::Let, "'let' nach 'if'")?;
        if self.is_punct(Punct::LBracket) {
            let pat = self.parse_slice_pat()?;
            self.expect_punct(Punct::Assign, "'=' im 'if let'")?;
            let mut vname: String = String::new();
            let mut vfield: String = String::new();
            self.parse_slice_scrut_place(&mut vname, &mut vfield)?;
            let mut binds: Vec<Stmt> = Vec::new();
            let mut cond: u32 = NO_EXPR;
            self.slice_pat_build(&pat, &vname, &vfield, &mut binds, &mut cond);
            let then0 = self.parse_block_tail(true)?;
            let mut else_body: Vec<Stmt> = Vec::new();
            let mut else_has: bool = false;
            if self.eat_kw(Kw::Else) {
                else_has = true;
                if self.is_kw(Kw::If) {
                    self.bump();
                    if self.is_kw(Kw::Let) {
                        let inner = self.parse_if_let_expr()?;
                        else_body = one_stmt_vec(Stmt::Tail {
                            expr: Box::new(inner),
                        });
                    } else {
                        let inner = self.parse_if_expr()?;
                        else_body = one_stmt_vec(Stmt::Tail {
                            expr: Box::new(inner),
                        });
                    }
                } else {
                    else_body = self.parse_block_tail(true)?;
                }
            }
            let mut full: Vec<Stmt> = binds;
            for s0 in then0.into_iter() {
                full.push(s0);
            }
            return Ok(Expr::If {
                cond,
                then_block: full,
                else_block: else_body,
                else_has,
            });
        }
        let first = self.ident()?;
        if first != "Some" {
            return Err(self.err_here("'if let'-ausdruck derzeit nur mit 'Some(..)'"));
        }
        self.expect_punct(Punct::LParen, "'(' nach Some")?;
        if self.is_punct(Punct::LParen)
            && matches!(
                self.tok_at(self.pos + 1),
                Some(Tok::Ident(_))
            )
        {
            self.bump();
            let mut nb: Vec<String> = Vec::new();
            loop {
                if self.is_punct(Punct::RParen) {
                    break;
                }
                nb.push(self.ident()?);
                if self.eat_punct(Punct::Comma) {
                    if self.is_punct(Punct::RParen) {
                        break;
                    }
                    continue;
                }
                break;
            }
            self.expect_punct(Punct::RParen, "')' im tuple-muster")?;
            self.expect_punct(Punct::RParen, "')' nach Some")?;
            let synth = format!("\u{1}ifl{}", self.pos);
            let mut pre: Vec<Stmt> = Vec::new();
            pre.push(Stmt::LetTuple {
                names: nb,
                mutable: false,
                init: Box::new(Expr::Var(synth.clone())),
                ty_ann: None,
            });
            self.pending_tuple_binds = pre;
            self.expect_punct(Punct::Assign, "'=' im 'if let'")?;
            let init0 = self.parse_expr()?;
            let init = self.deref_marker_unwrap(init0);
            let mut tbody = self.parse_block_tail(true)?;
            let mut tval: Option<Expr> = None;
            take_arm_tail(&mut tbody, &mut tval);
            let mut ebody: Vec<Stmt> = Vec::new();
            let mut eval: Option<Expr> = None;
            if self.eat_kw(Kw::Else) {
                if self.is_kw(Kw::If) {
                    self.bump();
                if self.is_kw(Kw::Let) {
                    eval = Some(self.parse_if_let_expr()?);
                } else {
                    eval = Some(self.parse_if_expr()?);
                }
                } else {
                    ebody = self.parse_block_tail(true)?;
                    take_arm_tail(&mut ebody, &mut eval);
                }
            }
            let mut full_body: Vec<Stmt> = Vec::new();
            let pb: Vec<Stmt> = self.pending_tuple_binds.clone();
            self.pending_tuple_binds = Vec::new();
            full_body.extend(pb);
            full_body.extend(tbody);
            let init_id: u32 = self.px(init);
            let arms_v: Vec<MatchCallArm> = vec![MatchCallArm {
                pat: MatchPat::SomeBind(synth),
                guard: None,
                body: full_body,
                val: tval,
            }];
            let wild_v: Vec<MatchCallArm> = one_mcall(MatchCallArm {
                pat: MatchPat::Wild,
                guard: None,
                body: ebody,
                val: eval,
            });
            return self.desugar_mcall_optlit(init_id, arms_v, wild_v, false);
        }
        let pat = self.if_let_pat_after_some()?;
        self.expect_punct(Punct::RParen, "')' nach Some")?;
        self.expect_punct(Punct::Assign, "'=' im 'if let'")?;
        let init0 = self.parse_expr()?;
        let init = self.deref_marker_unwrap(init0);
        let mut tbody = self.parse_block_tail(true)?;
        let mut tval: Option<Expr> = None;
        take_arm_tail(&mut tbody, &mut tval);
        let mut ebody: Vec<Stmt> = Vec::new();
        let mut eval: Option<Expr> = None;
        if self.eat_kw(Kw::Else) {
            if self.is_kw(Kw::If) {
                self.bump();
                if self.is_kw(Kw::Let) {
                    eval = Some(self.parse_if_let_expr()?);
                } else {
                    eval = Some(self.parse_if_expr()?);
                }
            } else {
                ebody = self.parse_block_tail(true)?;
                take_arm_tail(&mut ebody, &mut eval);
            }
        }
        let init_id: u32 = self.px(init);
        let arms_v: Vec<MatchCallArm> = vec![MatchCallArm {
            pat,
            guard: None,
            body: tbody,
            val: tval,
        }];
        let wild_v: Vec<MatchCallArm> = one_mcall(MatchCallArm {
            pat: MatchPat::Wild,
            guard: None,
            body: ebody,
            val: eval,
        });
        self.desugar_mcall_optlit(init_id, arms_v, wild_v, false)
    }

    fn parse_if_expr(&mut self) -> Result<Expr, ParseError> {
        self.struct_free += 1;
        let saved_do: bool = self.deref_ok;
        self.deref_ok = true;
        let cond = self.parse_expr()?;
        self.deref_ok = saved_do;
        self.struct_free -= 1;
        let then_block = self.parse_block_tail(true)?;
        let mut else_block: Vec<Stmt> = Vec::new();
        let mut has_else: bool = false;
        if self.eat_kw(Kw::Else) {
            has_else = true;
            if self.is_kw(Kw::If) {
                if self.peek_kw(1) == Some(Kw::Let) {
                    if self.value_arms_if_let_ahead(self.pos) {
                        self.bump();
                        let inner = self.parse_if_let_expr()?;
                        let st: Stmt = Stmt::Tail { expr: Box::new(inner) };
                        else_block = one_stmt_vec(st);
                    } else {
                        let inner = self.parse_if_let()?;
                        else_block = one_stmt_vec(inner);
                    }
                } else {
                    self.bump();
                    let inner = self.parse_if_expr()?;
                    let st: Stmt = Stmt::Tail { expr: Box::new(inner) };
                    else_block = one_stmt_vec(st);
                }
            } else {
                else_block = self.parse_block_tail(true)?;
            }
        }
        let cid = self.px(cond);
        if has_else {
            return Ok(Expr::If {
                cond: cid,
                then_block,
                else_block,
                else_has: true,
            });
        }
        Ok(Expr::If {
            cond: cid,
            then_block,
            else_block: Vec::new(),
            else_has: false,
        })
    }
}

