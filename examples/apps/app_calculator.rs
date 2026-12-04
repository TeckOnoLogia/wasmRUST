// T2-App: Rechner mit Tokenizer und rekursivem Abstieg (Präzedenz, Klammern, unäres Minus).
struct Calc {
    cps: Vec<i32>,
    pos: i32,
    err: bool,
}

impl Calc {
    fn new(expr: &String) -> Calc {
        let mut cps: Vec<i32> = Vec::new();
        for ch in expr.chars() {
            cps.push(ch as i32);
        }
        Calc { cps: cps, pos: 0, err: false }
    }

    fn peek(&self) -> i32 {
        if self.pos < self.cps.len() as i32 {
            self.cps[self.pos as usize]
        } else {
            -1
        }
    }

    fn bump(&mut self) {
        self.pos += 1;
    }

    fn ws(&mut self) {
        while self.peek() == 32 || self.peek() == 9 {
            self.bump();
        }
    }

    fn expr(&mut self) -> i32 {
        let mut v: i32 = self.term();
        loop {
            self.ws();
            let c: i32 = self.peek();
            if c == 43 {
                self.bump();
                v += self.term();
            } else if c == 45 {
                self.bump();
                v -= self.term();
            } else {
                break;
            }
        }
        v
    }

    fn term(&mut self) -> i32 {
        let mut v: i32 = self.factor();
        loop {
            self.ws();
            let c: i32 = self.peek();
            if c == 42 {
                self.bump();
                v *= self.factor();
            } else if c == 47 {
                self.bump();
                let rhs: i32 = self.factor();
                if rhs == 0 {
                    self.err = true;
                    return 0;
                }
                v /= rhs;
            } else if c == 37 {
                self.bump();
                let rhs: i32 = self.factor();
                if rhs == 0 {
                    self.err = true;
                    return 0;
                }
                v %= rhs;
            } else {
                break;
            }
        }
        v
    }

    fn factor(&mut self) -> i32 {
        self.ws();
        let c: i32 = self.peek();
        if c == 40 {
            self.bump();
            let v: i32 = self.expr();
            self.ws();
            if self.peek() == 41 {
                self.bump();
            } else {
                self.err = true;
            }
            v
        } else if c == 45 {
            self.bump();
            -self.factor()
        } else {
            self.number()
        }
    }

    fn number(&mut self) -> i32 {
        self.ws();
        let mut v: i32 = 0;
        let mut digits: i32 = 0;
        while self.peek() >= 48 && self.peek() <= 57 {
            v = v * 10 + (self.peek() - 48);
            self.bump();
            digits += 1;
        }
        if digits == 0 {
            self.err = true;
        }
        v
    }
}

fn build_expr(n: i32) -> String {
    if n < 0 {
        String::from("1 + 2 * 3")
    } else if n < 3 {
        String::from("(1 + 2) * 3 - 4")
    } else if n < 10 {
        String::from("2 * (3 + 4) - 5")
    } else if n < 20 {
        String::from("100 - 2 - 3 - 4")
    } else {
        String::from("((2 + 3) * (4 - 1)) % 7")
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let expr: String = build_expr(n);
    let mut c: Calc = Calc::new(&expr);
    let v: i32 = c.expr();
    if c.err {
        return -777777 + n;
    }
    v * 1000 + c.pos * 10 + n
}
