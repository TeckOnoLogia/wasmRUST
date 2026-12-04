
#[derive(Debug)]
struct P {
    x: i32,
    name: String,
    b: bool,
}

#[derive(Debug)]
enum E {
    A,
    B(i32, String),
    C { f: i32, s: String },
}

#[derive(Debug)]
struct Q {
    e: E,
    n: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: n, name: "hi \"x\"\n".to_string(), b: true };
    let s: String = format!("{:?}", p);
    let mut r: i32 = 0;
    if s == "P { x: 5, name: \"hi \\\"x\\\"\\n\", b: true }" {
        r = r + 1;
    }
    let e: E = E::B(n, "z".to_string());
    let t: String = format!("{:?}", e);
    if t == "B(5, \"z\")" {
        r = r + 2;
    }
    let e2: E = E::C { f: 7, s: "w".to_string() };
    let u: String = format!("{:?}", e2);
    if u == "C { f: 7, s: \"w\" }" {
        r = r + 4;
    }
    let e3: E = E::A;
    let v: String = format!("{:?}", e3);
    if v == "A" {
        r = r + 8;
    }
    let q: Q = Q { e, n: 9 };
    let w: String = format!("{:?}", q);
    if w == "Q { e: B(5, \"z\"), n: 9 }" {
        r = r + 16;
    }
    let d: String = format!("{:?}", 42);
    let d2: String = format!("{:?}", false);
    let d3: String = format!("{:?}", "q\"z");
    if d == "42" {
        r = r + 32;
    }
    if d2 == "false" {
        r = r + 64;
    }
    if d3 == "\"q\\\"z\"" {
        r = r + 128;
    }
    r + n * 0 + s.len() as i32 * 0
}
