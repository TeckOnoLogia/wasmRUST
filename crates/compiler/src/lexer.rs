use crate::ast::parse_type_name;
use crate::ast::{OptTy, Ty};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kw {
    Fn,
    Let,
    Mut,
    Return,
    If,
    Else,
    While,
    Loop,
    Break,
    Continue,
    True,
    False,
    As,
    Pub,
    Unsafe,
    Extern,
    Use,
    Struct,
    Enum,
    Match,
    For,
    In,
    Impl,
    Mod,
    Const,
    Move,
    Static,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    Int(i64, OptTy),
    Float(f64, OptTy),
    Str(String),
    Kw(Kw),
    Punct(Punct),
    Attr(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Punct {
    Assign,
    LParen,
    RParen,
    LBrace,
    RBrace,
    Comma,
    Semicolon,
    Colon,
    Arrow,
    FatArrow,
    DotDot,
    DotDotEq,
    Eq,
    Ne,
    Le,
    Ge,
    Lt,
    Gt,
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Amp,
    Pipe,
    Caret,
    Shl,
    Shr,
    Dot,
    PathSep,
    LBracket,
    RBracket,
    Question,
    Dollar,
    AndAnd,
    OrOr,
    Not,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    PercentEq,
    AmpEq,
    PipeEq,
    CaretEq,
    ShlEq,
    ShrEq,
    At,
}

#[derive(Debug, Clone)]
pub struct TokPos {
    pub tok: Tok,
    pub line: usize,
    pub col: usize,
}

#[derive(Debug)]
pub struct LexError {
    pub msg: String,
    pub line: usize,
    pub col: usize,
}

pub struct LexOut {
    pub toks: Vec<TokPos>,
    pub has_macro: bool,
    pub has_unknown_bang: bool,
}

pub fn is_builtin_macro(nm: &str) -> bool {
    nm == "assert"
        || nm == "assert_eq"
        || nm == "assert_ne"
        || nm == "panic"
        || nm == "todo"
        || nm == "unimplemented"
        || nm == "unreachable"
        || nm == "cfg"
        || nm == "join"
        || nm == "format"
        || nm == "matches"
        || nm == "vec"
        || nm == "write"
        || nm == "writeln"
        || nm == "print"
        || nm == "println"
        || nm == "offset_of"
}

pub fn lex(src: &str) -> Result<Vec<TokPos>, LexError> {
    let lo: LexOut = lex_with_flag(src)?;
    Ok(lo.toks)
}

pub fn lex_with_flag(src: &str) -> Result<LexOut, LexError> {
    let mut lx: Lexer = Lexer {
        src,
        pos: 0,
        line: 1,
        col: 1,
        save_line: 1,
        save_col: 1,
    };
    let tcap: usize = src.len() / 3 + 64;
    let mut toks: Vec<TokPos> = Vec::with_capacity(tcap);
    let mut has_mr: bool = false;
    let mut unknown_bang: bool = false;
    let mut last_was_ident: bool = false;
    let mut last_ident_unknown: bool = false;
    while lx.peek(0).is_some() {
        lx.skip_ws_comment()?;
        lx.skip_inner_attrs()?;
        if lx.peek(0).is_none() {
            break;
        }
        lx.save();
        let t = lx.next_token()?;
        let mut is_not: bool = false;
        let mut is_ident: bool = false;
        let mut ident_unknown: bool = false;
        if let Tok::Punct(p0) = &t {
            if *p0 == Punct::Not {
                is_not = true;
            }
        }
        if let Tok::Ident(nm) = &t {
            is_ident = true;
            if *nm == "macro_rules" {
                has_mr = true;
            }
            if !is_builtin_macro(nm) {
                ident_unknown = true;
            }
        }
        if is_not && last_was_ident && last_ident_unknown {
            unknown_bang = true;
        }
        last_was_ident = is_ident;
        last_ident_unknown = ident_unknown;
        toks.push(TokPos {
            tok: t,
            line: lx.save_line,
            col: lx.save_col,
        });
    }
    Ok(LexOut {
        toks,
        has_macro: has_mr,
        has_unknown_bang: unknown_bang,
    })
}

pub fn parse_suffix(s: &str) -> Option<Ty> {
    Some(match s {
        "i32" | "u32" | "i8" | "u8" | "i16" | "u16" | "usize" | "isize" => Ty::I32,
        "i64" | "u64" => Ty::I64,
        "f32" => Ty::F32,
        "f64" => Ty::F64,
        "bool" => Ty::Bool,
        _ => return None,
    })
}

pub fn is_type_name(name: &str) -> bool {
    parse_type_name(name).is_some()
}

struct Lexer<'a> {
    src: &'a str,
    pos: usize,
    line: usize,
    col: usize,
    save_line: usize,
    save_col: usize,
}

impl<'a> Lexer<'a> {
    fn peek(&self, ahead: usize) -> Option<u8> {
        let bytes = self.src.as_bytes();
        let i = self.pos + ahead;
        if i >= bytes.len() {
            return None;
        }
        Some(bytes[i])
    }

    fn bump(&mut self) -> u32 {
        let b = self.peek(0);
        if b.is_some() {
            let c = b.unwrap();
            if c == b'\n' {
                self.line += 1;
                self.col = 1;
            } else {
                self.col += 1;
            }
            self.pos += 1;
            c as u32
        } else {
            256
        }
    }

    fn save(&mut self) {
        self.save_line = self.line;
        self.save_col = self.col;
    }

    fn err(&self, msg: &str) -> LexError {
        LexError {
            msg: format!("{}", msg),
            line: self.save_line,
            col: self.save_col,
        }
    }

    fn lex_escape(&mut self) -> Result<u32, LexError> {
        let eb = self.bump();
        if eb == 256 {
            return Err(self.err("nicht geschlossene escape-sequenz"));
        }
        if eb == b'\n' as u32 {
            return Ok(256);
        }
        if eb == b'n' as u32 {
            return Ok(b'\n' as u32);
        }
        if eb == b't' as u32 {
            return Ok(b'\t' as u32);
        }
        if eb == b'r' as u32 {
            return Ok(b'\r' as u32);
        }
        if eb == b'0' as u32 {
            return Ok(0);
        }
        if eb == b'\\' as u32 {
            return Ok(b'\\' as u32);
        }
        if eb == b'\'' as u32 {
            return Ok(b'\'' as u32);
        }
        if eb == b'"' as u32 {
            return Ok(b'"' as u32);
        }
        if eb == b'u' as u32 {
            if self.bump() != b'{' as u32 {
                return Err(self.err("erwartet '{' nach '\\u'"));
            }
            let mut v: u32 = 0;
            let mut nd: u32 = 0;
            loop {
                let c = self.bump();
                if c == 256 {
                    return Err(self.err("nicht geschlossenes '\\u{..}'"));
                }
                if c == b'}' as u32 {
                    break;
                }
                if c == b'_' as u32 {
                    continue;
                }
                let d = digit_val(c as u8, 16);
                if d < 0 {
                    return Err(self.err("unbekannte escape in string literal"));
                }
                v = v * 16 + d as u32;
                nd += 1;
            }
            if nd == 0 || v > 127 {
                return Err(self.err("nicht-ascii escape (nur ASCII unterstützt)"));
            }
            return Ok(v);
        }
        Err(self.err("unbekannte escape in string literal"))
    }

    fn skip_ws_comment(&mut self) -> Result<(), LexError> {
        loop {
            match (self.peek(0), self.peek(1), self.peek(2)) {
                (Some(b' '), _, _) | (Some(b'\t'), _, _) | (Some(b'\r'), _, _) => {
                    self.bump();
                }
                (Some(b'\n'), _, _) => {
                    self.bump();
                }
                (Some(0xEF), Some(0xBB), Some(0xBF)) => {
                    self.bump();
                    self.bump();
                    self.bump();
                }
                (Some(b'/'), Some(b'/'), _) => {
                    while let Some(c) = self.peek(0) {
                        if c == b'\n' {
                            break;
                        }
                        self.bump();
                    }
                }
                (Some(b'/'), Some(b'*'), _) => {
                    let (l, c0) = (self.line, self.col);
                    self.bump();
                    self.bump();
                    let mut depth = 1usize;
                    loop {
                        match (self.peek(0), self.peek(1)) {
                            (None, _) => {
                                return Err(self.linecol_err(
                                    "nicht geschlossener block-kommentar",
                                    l,
                                    c0,
                                ));
                            }
                            (Some(b'*'), Some(b'/')) => {
                                self.bump();
                                self.bump();
                                depth -= 1;
                                if depth == 0 {
                                    break;
                                }
                            }
                            (Some(b'/'), Some(b'*')) => {
                                self.bump();
                                self.bump();
                                depth += 1;
                            }
                            _ => {
                                self.bump();
                            }
                        }
                    }
                }
                _ => break,
            }
        }
        Ok(())
    }

    fn linecol_err(&self, msg: &str, line: usize, col: usize) -> LexError {
        LexError {
            msg: format!("{}", msg),
            line,
            col,
        }
    }

    fn skip_inner_attrs(&mut self) -> Result<(), LexError> {
        loop {
            self.skip_ws_comment()?;
            if self.peek(0) != Some(b'#') || self.peek(1) != Some(b'!') {
                return Ok(());
            }
            self.save();
            self.bump();
            self.bump();
            if self.peek(0) != Some(b'[') {
                return Err(self.err("erwartet '[' nach '#!'"));
            }
            self.bump();
            let mut text: String = String::new();
            let mut in_str: bool = false;
            loop {
                let nb: u32 = self.bump();
                if nb == 256 {
                    return Err(self.err("nicht geschlossenes inneres attribut"));
                }
                let ch: u8 = nb as u8;
                if in_str {
                    if ch == b'\\' {
                        let nb2: u32 = self.bump();
                        text.push('\\');
                        if nb2 != 256 {
                            text.push((nb2 as u8) as char);
                        }
                        continue;
                    }
                    if ch == b'"' {
                        in_str = false;
                    }
                    text.push(ch as char);
                    continue;
                }
                if ch == b'"' {
                    in_str = true;
                    text.push('"');
                    continue;
                }
                if ch == b']' {
                    break;
                }
                text.push(ch as char);
            }
            if text.starts_with("feature(") || text.starts_with("feature (") {
                return Err(self.err(
                    "inneres attribut 'feature(...)' wird auf stable rustc abgelehnt",
                ));
            }
        }
    }

    fn next_token(&mut self) -> Result<Tok, LexError> {
        let c = self.peek(0).unwrap();
        if !c.is_ascii() {
            return Err(self.err("nicht-ascii zeichen (nur ASCII unterstützt)"));
        }
        if c.is_ascii_digit() {
            return self.lex_number();
        }
        if c == b'\'' {
            let nxt = self.peek(1);
            if let Some(n) = nxt {
                if n == b'\\' {
                    self.bump();
                    self.bump();
                    let v: u32 = self.lex_escape()?;
                    if self.bump() != b'\'' as u32 {
                        return Err(self.err("nicht geschlossenes zeichen-literal"));
                    }
                    return Ok(Tok::Int(v as i64, OptTy::None));
                }
                if n != b'\\' && (n == b'_' || n.is_ascii_alphanumeric()) {
                    if self.peek(2) == Some(b'\'') {
                        self.bump();
                        self.bump();
                        self.bump();
                        return Ok(Tok::Int(n as i64, OptTy::None));
                    }
                    self.bump();
                    while let Some(w) = self.peek(0) {
                        if w == b'_' || w.is_ascii_alphanumeric() {
                            self.bump();
                        } else {
                            break;
                        }
                    }
                    self.skip_ws_comment()?;
                    return self.next_token();
                }
                if self.peek(2) == Some(b'\'') {
                    self.bump();
                    self.bump();
                    self.bump();
                    return Ok(Tok::Int(n as i64, OptTy::None));
                }
                return Err(self.err("nicht geschlossenes zeichen-literal"));
            }
            return Err(self.err("nicht geschlossenes zeichen-literal"));
        }
        if c == b'b' && self.peek(1) == Some(b'\'') {
            self.bump();
            self.bump();
            let nb0 = self.bump();
            if nb0 == 256 {
                return Err(self.err("nicht geschlossenes zeichen-literal"));
            }
            let cv: u32 = if nb0 == b'\\' as u32 {
                self.lex_escape()?
            } else {
                nb0
            };
            if self.bump() != b'\'' as u32 {
                return Err(self.err("nicht geschlossenes zeichen-literal"));
            }
            if cv > 255 {
                return Err(self.err("byte-literal außerhalb 0..=255"));
            }
            return Ok(Tok::Int(cv as i64, OptTy::None));
        }
        if c == b'b' && self.peek(1) == Some(b'"') {
            self.bump();
            self.bump();
            let mut text = String::new();
            loop {
                let nb3 = self.bump();
                if nb3 == 256 {
                    return Err(self.err("nicht geschlossenes byte-string literal"));
                } else if nb3 == b'"' as u32 {
                    break;
                } else if nb3 == b'\\' as u32 {
                    let eb2 = self.bump();
                    if eb2 == 256 {
                        return Err(self.err("nicht geschlossenes byte-string literal"));
                    } else if eb2 == b'n' as u32 {
                        text.push('\n');
                    } else if eb2 == b't' as u32 {
                        text.push('\t');
                    } else if eb2 == b'r' as u32 {
                        text.push('\r');
                    } else if eb2 == b'0' as u32 {
                        text.push(0 as char);
                    } else if eb2 == b'\\' as u32 || eb2 == b'"' as u32 {
                        text.push('\\');
                    } else {
                        text.push('\\');
                        text.push((eb2 as u8) as char);
                    }
                } else {
                    text.push((nb3 as u8) as char);
                }
            }
            return Ok(Tok::Str(text));
        }
        if c == b'_' || c.is_ascii_alphabetic() {
            return self.lex_ident();
        }
        if c == b'#' {
            self.bump();
            if self.peek(0) != Some(b'[') {
                return Err(self.err("erwartet '[' nach '#'"));
            }
            self.bump();
            let mut text2 = String::new();
            loop {
                let nb4 = self.bump();
                if nb4 == 256 {
                    return Err(self.err("nicht geschlossenes attribut"));
                } else if nb4 == b']' as u32 {
                    break;
                } else {
                    text2.push((nb4 as u8) as char);
                }
            }
            return Ok(Tok::Attr(text2));
        }
        if c == b'"' {
            self.bump();
            let mut raw: Vec<u8> = Vec::new();
            loop {
                let nb5 = self.bump();
                if nb5 == 256 {
                    return Err(self.err("nicht geschlossenes string literal"));
                } else if nb5 == b'"' as u32 {
                    break;
                } else if nb5 == b'\\' as u32 {
                    let ev: u32 = self.lex_escape()?;
                    if ev != 256 {
                        let cp: u32 = ev;
                        if cp < 128 {
                            raw.push(cp as u8);
                        } else if cp < 2048 {
                            raw.push((192 + (cp >> 6)) as u8);
                            raw.push((128 + (cp & 63)) as u8);
                        } else if cp < 65536 {
                            raw.push((224 + (cp >> 12)) as u8);
                            raw.push((128 + ((cp >> 6) & 63)) as u8);
                            raw.push((128 + (cp & 63)) as u8);
                        } else {
                            raw.push((240 + (cp >> 18)) as u8);
                            raw.push((128 + ((cp >> 12) & 63)) as u8);
                            raw.push((128 + ((cp >> 6) & 63)) as u8);
                            raw.push((128 + (cp & 63)) as u8);
                        }
                    }
                } else {
                    raw.push(nb5 as u8);
                }
            }
            let mut text3: String = String::new();
            if raw.len() > 0 {
                text3 = String::from_utf8_lossy(&raw).to_string();
            }
            return Ok(Tok::Str(text3));
        }
        if c == b'.' && self.peek(1) == Some(b'.') && self.peek(2) == Some(b'=') {
            self.bump();
            self.bump();
            self.bump();
            return Ok(Tok::Punct(Punct::DotDotEq));
        }
        if matches!(c, b'<' | b'>')
            && self.peek(1) == Some(c)
            && self.peek(2) == Some(b'=')
        {
            self.bump();
            self.bump();
            self.bump();
            return Ok(Tok::Punct(if c == b'<' {
                Punct::ShlEq
            } else {
                Punct::ShrEq
            }));
        }
        if self.peek(1).is_some() && (is_two_char(c, self.peek(1).unwrap())) {
            let (a, b) = (c, self.peek(1).unwrap());
            self.bump();
            self.bump();
            return Ok(Tok::Punct(match (a, b) {
                (b'=', b'=') => Punct::Eq,
                (b'+', b'=') => Punct::PlusEq,
                (b'-', b'=') => Punct::MinusEq,
                (b'*', b'=') => Punct::StarEq,
                (b'/', b'=') => Punct::SlashEq,
                (b'%', b'=') => Punct::PercentEq,
                (b'&', b'=') => Punct::AmpEq,
                (b'|', b'=') => Punct::PipeEq,
                (b'^', b'=') => Punct::CaretEq,
                (b'!', b'=') => Punct::Ne,
                (b'<', b'=') => Punct::Le,
                (b'>', b'=') => Punct::Ge,
                (b'&', b'&') => Punct::AndAnd,
                (b'|', b'|') => Punct::OrOr,
                (b'<', b'<') => Punct::Shl,
                (b'>', b'>') => Punct::Shr,
                (b'-', b'>') => Punct::Arrow,
                (b':', b':') => Punct::PathSep,
                (b'=', b'>') => Punct::FatArrow,
                (b'.', b'.') => Punct::DotDot,
                _ => Punct::Assign,
            }));
        }
        self.bump();
        Ok(Tok::Punct(match c {
            b'=' => Punct::Assign,
            b'.' => Punct::Dot,
            b'(' => Punct::LParen,
            b')' => Punct::RParen,
            b'{' => Punct::LBrace,
            b'}' => Punct::RBrace,
            b',' => Punct::Comma,
            b';' => Punct::Semicolon,
            b':' => Punct::Colon,
            b'<' => Punct::Lt,
            b'>' => Punct::Gt,
            b'+' => Punct::Plus,
            b'-' => Punct::Minus,
            b'*' => Punct::Star,
            b'/' => Punct::Slash,
            b'%' => Punct::Percent,
            b'&' => Punct::Amp,
            b'|' => Punct::Pipe,
            b'^' => Punct::Caret,
            b'?' => Punct::Question,
            b'$' => Punct::Dollar,
            b'!' => Punct::Not,
            b'[' => Punct::LBracket,
            b']' => Punct::RBracket,
            b'@' => Punct::At,
            _ => return Err(self.err("ungültiges zeichen")),
        }))
    }

    fn lex_ident(&mut self) -> Result<Tok, LexError> {
        let start = self.pos;
        while let Some(c) = self.peek(0) {
            if !(c == b'_' || c.is_ascii_alphanumeric()) {
                break;
            }
            self.bump();
        }
        let text: &str = &self.src[start..self.pos];
        let mut t: Tok = Tok::Ident(format!("{}", text));
        if text == "fn" {
            t = Tok::Kw(Kw::Fn);
        } else if text == "let" {
            t = Tok::Kw(Kw::Let);
        } else if text == "mut" {
            t = Tok::Kw(Kw::Mut);
        } else if text == "return" {
            t = Tok::Kw(Kw::Return);
        } else if text == "if" {
            t = Tok::Kw(Kw::If);
        } else if text == "else" {
            t = Tok::Kw(Kw::Else);
        } else if text == "while" {
            t = Tok::Kw(Kw::While);
        } else if text == "loop" {
            t = Tok::Kw(Kw::Loop);
        } else if text == "break" {
            t = Tok::Kw(Kw::Break);
        } else if text == "continue" {
            t = Tok::Kw(Kw::Continue);
        } else if text == "true" {
            t = Tok::Kw(Kw::True);
        } else if text == "false" {
            t = Tok::Kw(Kw::False);
        } else if text == "as" {
            t = Tok::Kw(Kw::As);
        } else if text == "pub" {
            t = Tok::Kw(Kw::Pub);
        } else if text == "unsafe" {
            t = Tok::Kw(Kw::Unsafe);
        } else if text == "extern" {
            t = Tok::Kw(Kw::Extern);
        } else if text == "use" {
            t = Tok::Kw(Kw::Use);
        } else if text == "struct" {
            t = Tok::Kw(Kw::Struct);
        } else if text == "enum" {
            t = Tok::Kw(Kw::Enum);
        } else if text == "match" {
            t = Tok::Kw(Kw::Match);
        } else if text == "for" {
            t = Tok::Kw(Kw::For);
        } else if text == "in" {
            t = Tok::Kw(Kw::In);
        } else if text == "impl" {
            t = Tok::Kw(Kw::Impl);
        } else if text == "mod" {
            t = Tok::Kw(Kw::Mod);
        } else if text == "const" {
            t = Tok::Kw(Kw::Const);
        } else if text == "move" {
            t = Tok::Kw(Kw::Move);
        } else if text == "static" {
            t = Tok::Kw(Kw::Static);
        } else if text == "dyn" {
            t = Tok::Ident(text.to_string());
        }
        Ok(t)
    }

    fn lex_number(&mut self) -> Result<Tok, LexError> {
        let mut radix: u32 = 10;
        let z0 = self.peek(0);
        let mut zero = false;
        if let Some(z) = z0 {
            if z == b'0' {
                zero = true;
            }
        }
        if zero {
            let p1 = self.peek(1);
            if let Some(r) = p1 {
                if r == b'x' || r == b'X' {
                    radix = 16;
                } else if r == b'b' || r == b'B' {
                    radix = 2;
                } else if r == b'o' || r == b'O' {
                    radix = 8;
                }
            }
            if radix != 10 {
                self.bump();
                self.bump();
            }
        }
        let mut value: i64 = 0;
        let mut any_digit = false;
        let mut is_float = false;
        let mut mant_u: u64 = 0;
        let mut frac_digits: i32 = 0;
        let mut after_dot = false;
        let mut exp_val: i32 = 0;
        let mut exp_neg = false;
        loop {
            if self.peek(0).is_none() {
                break;
            }
            let c = self.peek(0).unwrap();
            if c == b'_' {
                self.bump();
                continue;
            }
            if c == b'.' && radix == 10 && !is_float {
                let np = self.peek(1);
                let mut next_digit = false;
                if let Some(nn) = np {
                    if nn.is_ascii_digit() {
                        next_digit = true;
                    }
                }
                if next_digit {
                    is_float = true;
                    mant_u = value as u64;
                    after_dot = true;
                    self.bump();
                    continue;
                }
                break;
            }
            let d = digit_val(c, radix);
            if d < 0 {
                if radix == 10
                    && (c == b'e' || c == b'E')
                    && float_exp_ok(self.peek(1), self.peek(2))
                {
                    is_float = true;
                    if !after_dot {
                        mant_u = value as u64;
                    }
                    self.bump();
                    let sp = self.peek(0);
                    if let Some(s) = sp {
                        if s == b'+' || s == b'-' {
                            if s == b'-' {
                                exp_neg = true;
                            }
                            self.bump();
                        }
                    }
                    loop {
                        let ep = self.peek(0);
                        let mut ed = 0u8;
                        let mut isd = false;
                        if let Some(e) = ep {
                            if e.is_ascii_digit() {
                                ed = e;
                                isd = true;
                            }
                        }
                        if !isd {
                            break;
                        }
                        exp_val = exp_val * 10 + (ed - b'0') as i32;
                        self.bump();
                    }
                    break;
                }
                break;
            }
            any_digit = true;
            if is_float {
                if after_dot {
                    frac_digits += 1;
                }
                if mant_u <= 1000000000000000000u64 {
                    mant_u = mant_u * 10u64 + d as u64;
                } else if after_dot {
                    frac_digits -= 1;
                }
            } else {
                value = value.wrapping_mul(radix as i64).wrapping_add(d as i64);
            }
            self.bump();
        }
        if !any_digit {
            return Err(self.err("zahl ohne ziffern"));
        }
        while frac_digits > 0 && mant_u % 10 == 0 {
            mant_u = mant_u / 10;
            frac_digits -= 1;
        }
        let mut sfx = String::new();
        while let Some(wc) = self.peek(0) {
            if !wc.is_ascii_alphanumeric() {
                break;
            }
            sfx.push(wc as char);
            self.bump();
        }
        let mut suffix_ty: Option<Ty> = None;
        if !sfx.is_empty() {
            let ps = parse_suffix(&sfx);
            if ps.is_none() {
                return Err(self.err(&format!(
                    "unbekannter/zugelassener suffix: '{}' (erlaubt: i32 i64 f32 f64 usize u32 ...)",
                    sfx
                )));
            }
            suffix_ty = ps;
        }
        let mut sfxo: OptTy = OptTy::None;
        if let Some(t0) = suffix_ty {
            sfxo = OptTy::Some_(t0);
        }
        if is_float {
            let mut e: i32 = exp_val - frac_digits;
            if exp_neg {
                e = (0 - exp_val) - frac_digits;
            }
            if e < 0 {
                let k: i32 = 0 - e;
                if k <= 60 {
                    let mut m: u64 = mant_u;
                    let mut j: i32 = 0;
                    while j < k && m % 5 == 0 {
                        m = m / 5;
                        j += 1;
                    }
                    if j == k {
                        let mut q: f64 = 1.0;
                        let mut qi: i32 = 0;
                        while qi < k {
                            q = q * 2.0;
                            qi += 1;
                        }
                        let f2: f64 = (m as f64) / q;
                        if let Some(t) = suffix_ty {
                            if !matches!(t, Ty::F32 | Ty::F64) {
                                return Err(self.err("int suffix an float literal"));
                            }
                        }
                        return Ok(Tok::Float(f2, sfxo));
                    }
                }
            }
            let mut f: f64 = mant_u as f64;
            let mut p: f64 = 1.0;
            let mut ap: i32 = e;
            if ap < 0 {
                ap = 0 - ap;
            }
            let mut ei: i32 = 0;
            while ei < ap && ei < 400 {
                p = p * 10.0;
                ei += 1;
            }
            if e >= 0 {
                f = f * p;
            } else if e >= -308 {
                f = f / p;
            } else {
                f = f / 1.0e308;
                let rem: i32 = (0 - e) - 308;
                let mut q: f64 = 1.0;
                let mut qi: i32 = 0;
                while qi < rem && qi < 400 {
                    q = q * 10.0;
                    qi += 1;
                }
                f = f / q;
            }
            if let Some(t) = suffix_ty {
                if !matches!(t, Ty::F32 | Ty::F64) {
                    return Err(self.err("int suffix an float literal"));
                }
            }
            return Ok(Tok::Float(f, sfxo));
        }
        if let Some(t) = suffix_ty {
            if matches!(t, Ty::F32 | Ty::F64) {
                return Ok(Tok::Float(value as f64, sfxo));
            }
            if !matches!(t, Ty::I32 | Ty::I64) {
                return Err(self.err("float suffix an int literal"));
            }
        }
        Ok(Tok::Int(value, sfxo))
    }
}

fn is_two_char(a: u8, b: u8) -> bool {
    (a == b'=' && b == b'=')
        || (a == b'!' && b == b'=')
        || (a == b'<' && b == b'=')
        || (a == b'>' && b == b'=')
        || (a == b'&' && b == b'&')
        || (a == b'|' && b == b'|')
        || (a == b'<' && b == b'<')
        || (a == b'>' && b == b'>')
        || (a == b'-' && b == b'>')
        || (a == b':' && b == b':')
        || (a == b'+' && b == b'=')
        || (a == b'-' && b == b'=')
        || (a == b'*' && b == b'=')
        || (a == b'/' && b == b'=')
        || (a == b'%' && b == b'=')
        || (a == b'&' && b == b'=')
        || (a == b'|' && b == b'=')
        || (a == b'^' && b == b'=')
        || (a == b'=' && b == b'>')
        || (a == b'.' && b == b'.')
}

fn float_exp_ok(c1: Option<u8>, c2: Option<u8>) -> bool {
    if let Some(x) = c1 {
        if x == b'+' || x == b'-' {
            if let Some(y) = c2 {
                return y.is_ascii_digit();
            }
            return false;
        }
        return x.is_ascii_digit();
    }
    false
}

fn digit_val(c: u8, radix: u32) -> i32 {
    let mut v: i32 = -1;
    if c >= b'0' && c <= b'9' {
        v = (c - b'0') as i32;
    } else if c >= b'a' && c <= b'f' {
        v = (c - b'a') as i32 + 10;
    } else if c >= b'A' && c <= b'F' {
        v = (c - b'A') as i32 + 10;
    }
    if v >= 0 && (v as u32) < radix {
        v
    } else {
        -1
    }
}
