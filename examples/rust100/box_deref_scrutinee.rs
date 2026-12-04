enum K {
    X,
    Y(i32),
}

enum E {
    K(Box<K>),
    S(Box<String>),
}

fn mkk(n: i32) -> K {
    K::Y(n)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let k: K = mkk(n);
    let e: E = E::K(Box::new(k));
    match e {
        E::S(s) => {
            r = r + s.len() as i32;
        }
        E::K(b) => {
            match *b {
                K::X => {
                    r = r + 1;
                }
                K::Y(v) => {
                    r = r + v;
                }
            }
            let z: i32 = match *b {
                K::X => 7,
                K::Y(w) => w * 2,
            };
            r = r + z;
            if let K::Y(q) = *b {
                r = r + q * 10;
            }
        }
    }
    let s: String = format!("ab{}", n);
    let e2: E = E::S(Box::new(s));
    match e2 {
        E::K(_b2) => {
            r = r + 5;
        }
        E::S(t) => {
            r = r + t.len() as i32 * 1000;
        }
    }
    let k2: K = mkk(n + 1);
    let e3: E = E::K(Box::new(k2));
    match e3 {
        E::S(s3) => {
            r = r + s3.len() as i32 * 100;
        }
        E::K(b3) => {
            if let K::Y(v3) = *b3 {
                r = r + v3 * 10000;
            }
        }
    }
    r
}
