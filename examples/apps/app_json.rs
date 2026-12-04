// T2-App: JSON-Teilmenge parsen (Objekte, Arrays, Strings, Zahlen, Bool, Null).
// Kein serde; handgeschriebener Parser mit Vec<i32>-Codepoints und Stats.
struct Stats {
    sum: i32,
    nums: i32,
    strs: i32,
    keys: i32,
    maxdepth: i32,
    bools: i32,
    nulls: i32,
    chars: i32,
    longest: i32,
}

struct Parser {
    cps: Vec<i32>,
    pos: i32,
    st: Stats,
    err: bool,
}

impl Parser {
    fn new(text: &String) -> Parser {
        let mut cps: Vec<i32> = Vec::new();
        for ch in text.chars() {
            cps.push(ch as i32);
        }
        let st: Stats = Stats {
            sum: 0,
            nums: 0,
            strs: 0,
            keys: 0,
            maxdepth: 0,
            bools: 0,
            nulls: 0,
            chars: 0,
            longest: 0,
        };
        Parser { cps: cps, pos: 0, st: st, err: false }
    }

    fn peek(&self) -> i32 {
        if self.pos < self.cps.len() as i32 {
            self.cps[self.pos as usize]
        } else {
            -1
        }
    }

    fn peek_at(&self, off: i32) -> i32 {
        let i: i32 = self.pos + off;
        if i >= 0 && i < self.cps.len() as i32 {
            self.cps[i as usize]
        } else {
            -1
        }
    }

    fn bump(&mut self) {
        self.pos += 1;
    }

    fn ws(&mut self) {
        while self.peek() == 32 || self.peek() == 9 || self.peek() == 10 || self.peek() == 13 {
            self.bump();
        }
    }

    fn skip_to(&mut self, end: i32) {
        while self.peek() >= 0 && self.peek() != end {
            self.bump();
        }
        if self.peek() == end {
            self.bump();
        }
    }

    fn parse(&mut self) {
        self.ws();
        self.value(0);
        self.ws();
        if self.peek() != -1 {
            self.err = true;
        }
    }

    fn value(&mut self, depth: i32) {
        self.ws();
        let c: i32 = self.peek();
        if c == 123 {
            self.object(depth + 1);
        } else if c == 91 {
            self.array(depth + 1);
        } else if c == 34 {
            let _s: String = self.string();
        } else if c == 116 {
            if self.peek_at(1) == 114 && self.peek_at(2) == 117 && self.peek_at(3) == 101 {
                self.pos += 4;
                self.st.bools += 1;
            } else {
                self.err = true;
            }
        } else if c == 102 {
            if self.peek_at(1) == 97 && self.peek_at(2) == 108 && self.peek_at(3) == 115 && self.peek_at(4) == 101 {
                self.pos += 5;
                self.st.bools += 1;
            } else {
                self.err = true;
            }
        } else if c == 110 {
            if self.peek_at(1) == 117 && self.peek_at(2) == 108 && self.peek_at(3) == 108 {
                self.pos += 4;
                self.st.nulls += 1;
            } else {
                self.err = true;
            }
        } else if c == 45 || (c >= 48 && c <= 57) {
            self.number();
        } else {
            self.err = true;
        }
    }

    fn object(&mut self, depth: i32) {
        if depth > self.st.maxdepth {
            self.st.maxdepth = depth;
        }
        self.bump();
        self.ws();
        if self.peek() == 125 {
            self.bump();
            return;
        }
        loop {
            self.ws();
            if self.peek() != 34 {
                self.err = true;
                break;
            }
            let _key: String = self.string();
            self.st.keys += 1;
            self.ws();
            if self.peek() == 58 {
                self.bump();
            } else {
                self.err = true;
                break;
            }
            self.value(depth);
            self.ws();
            if self.peek() == 44 {
                self.bump();
            } else if self.peek() == 125 {
                self.bump();
                break;
            } else {
                self.err = true;
                break;
            }
        }
        if self.err {
            self.skip_to(125);
        }
    }

    fn array(&mut self, depth: i32) {
        if depth > self.st.maxdepth {
            self.st.maxdepth = depth;
        }
        self.bump();
        self.ws();
        if self.peek() == 93 {
            self.bump();
            return;
        }
        loop {
            self.value(depth);
            self.ws();
            if self.peek() == 44 {
                self.bump();
            } else if self.peek() == 93 {
                self.bump();
                break;
            } else {
                self.err = true;
                break;
            }
        }
        if self.err {
            self.skip_to(93);
        }
    }

    fn string(&mut self) -> String {
        let mut out: String = String::new();
        if self.peek() == 34 {
            self.bump();
        }
        loop {
            let c: i32 = self.peek();
            if c < 0 {
                self.err = true;
                break;
            }
            if c == 34 {
                self.bump();
                break;
            }
            if c == 92 {
                self.bump();
                let e: i32 = self.peek();
                if e == 110 {
                    out.push('\n');
                    self.bump();
                } else if e == 116 {
                    out.push('\t');
                    self.bump();
                } else if e == 114 {
                    out.push('\r');
                    self.bump();
                } else if e == 34 {
                    out.push('"');
                    self.bump();
                } else if e == 92 {
                    out.push('\\');
                    self.bump();
                } else if e == 117 {
                    self.bump();
                    let mut k: i32 = 0;
                    while k < 4 {
                        if self.peek() >= 0 {
                            self.bump();
                        }
                        k += 1;
                    }
                    out.push('?');
                } else {
                    if e >= 0 {
                        out.push((e as u8) as char);
                        self.bump();
                    }
                }
            } else {
                out.push((c as u8) as char);
                self.bump();
                self.st.chars += 1;
            }
        }
        let l: i32 = out.len() as i32;
        if l > self.st.longest {
            self.st.longest = l;
        }
        self.st.strs += 1;
        out
    }

    fn number(&mut self) {
        let mut neg: bool = false;
        if self.peek() == 45 {
            neg = true;
            self.bump();
        }
        let mut v: i32 = 0;
        let mut digits: i32 = 0;
        while self.peek() >= 48 && self.peek() <= 57 {
            v = v * 10 + (self.peek() - 48);
            self.bump();
            digits += 1;
        }
        if digits == 0 {
            self.err = true;
            return;
        }
        if self.peek() == 46 {
            self.bump();
            while self.peek() >= 48 && self.peek() <= 57 {
                self.bump();
            }
        }
        if self.peek() == 101 || self.peek() == 69 {
            self.bump();
            if self.peek() == 43 || self.peek() == 45 {
                self.bump();
            }
            while self.peek() >= 48 && self.peek() <= 57 {
                self.bump();
            }
        }
        if neg {
            v = -v;
        }
        self.st.sum += v;
        self.st.nums += 1;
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
    let mut p: Parser = Parser::new(&text);
    p.parse();
    if p.err {
        return -900000 + n;
    }
    let st: Stats = p.st;
    st.sum * 1000
        + st.nums * 100
        + (st.strs + st.keys) * 10
        + st.maxdepth * 7
        + st.bools * 3
        + st.nulls * 5
        + st.chars
        + st.longest * 11
        + p.pos
        + n
}
