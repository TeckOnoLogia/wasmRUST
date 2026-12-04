struct Meta {
    name: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s: String = String::from("a,bb,ccc");
    let mut total: i32 = 0;
    let mut cnt: i32 = 0;
    for p in s.split(",") {
        total = total + p.len() as i32;
        cnt = cnt + 1;
    }
    if total == 6 { r = r + bit; } bit = bit * 2;
    if cnt == 3 { r = r + bit; } bit = bit * 2;

    let mut hits: i32 = 0;
    for p in s.split(",") {
        if p == "bb" { hits = hits + 1; }
    }
    if hits == 1 { r = r + bit; } bit = bit * 2;

    let empty: String = String::from("");
    let mut ce: i32 = 0;
    for p in empty.split(",") {
        if p.len() == 0 { ce = ce + 1; }
    }
    if ce == 1 { r = r + bit; } bit = bit * 2;

    let trail: String = String::from("a,");
    let mut ct: i32 = 0;
    let mut last_len: i32 = 0 - 1;
    for p in trail.split(",") {
        ct = ct + 1;
        last_len = p.len() as i32;
    }
    if ct == 2 && last_len == 0 { r = r + bit; } bit = bit * 2;

    let lead: String = String::from(",a");
    let mut cl: i32 = 0;
    let mut first_len: i32 = 0 - 1;
    for p in lead.split(",") {
        if cl == 0 { first_len = p.len() as i32; }
        cl = cl + 1;
    }
    if cl == 2 && first_len == 0 { r = r + bit; } bit = bit * 2;

    let multi: String = String::from("a--b--c");
    let mut cm: i32 = 0;
    for p in multi.split("--") {
        cm = cm + 1;
    }
    if cm == 3 { r = r + bit; } bit = bit * 2;

    let nosep: String = String::from("xyz");
    let mut cn: i32 = 0;
    for p in nosep.split(",") {
        cn = cn + 1;
    }
    if cn == 1 { r = r + bit; } bit = bit * 2;

    let whole: String = String::from("q");
    let mut cw: i32 = 0;
    for p in whole.split("q") {
        if p.len() == 0 { cw = cw + 1; }
    }
    if cw == 2 { r = r + bit; } bit = bit * 2;

    let mut cu: i32 = 0;
    for _ in s.split(",") {
        cu = cu + 1;
    }
    if cu == 3 { r = r + bit; } bit = bit * 2;

    let mut cb: i32 = 0;
    for p in s.split(",") {
        if p == "bb" {
            break;
        }
        cb = cb + 1;
    }
    if cb == 1 { r = r + bit; } bit = bit * 2;

    let mut nested: i32 = 0;
    for p in s.split(",") {
        for q in p.split("b") {
            nested = nested + q.len() as i32;
        }
    }
    if nested == 4 { r = r + bit; } bit = bit * 2;

    let m: Meta = Meta { name: String::from("x,y,z") };
    let mut cf: i32 = 0;
    for p in m.name.split(",") {
        cf = cf + p.len() as i32;
    }
    if cf == 3 { r = r + bit; } bit = bit * 2;

    let mut ck: i32 = 0;
    for p in format!("{}{}", "1", ",2").split(",") {
        ck = ck + p.len() as i32;
    }
    if ck == 2 { r = r + bit; } bit = bit * 2;

    r + n * 0
}
