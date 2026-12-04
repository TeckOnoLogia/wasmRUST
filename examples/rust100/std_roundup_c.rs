#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s: String = String::from("a,b,c,d");
    let c1: i32 = s.splitn(2, ",").count() as i32;
    if c1 == 2 { r = r + bit; } bit = bit * 2;
    let c2: i32 = s.splitn(10, ",").count() as i32;
    if c2 == 4 { r = r + bit; } bit = bit * 2;
    let c3: i32 = s.splitn(10, ";").count() as i32;
    if c3 == 1 { r = r + bit; } bit = bit * 2;
    let c4: i32 = s.splitn(0, ",").count() as i32;
    if c4 == 0 { r = r + bit; } bit = bit * 2;
    let c5: i32 = s.rsplit(",").count() as i32;
    if c5 == 4 { r = r + bit; } bit = bit * 2;
    let h: String = String::from("hello");
    let mut f1: i32 = 0 - 1;
    if let Some(i) = h.rfind("l") { f1 = i as i32; }
    if f1 == 3 { r = r + bit; } bit = bit * 2;
    let mut f2: i32 = 0 - 1;
    if let Some(i) = h.rfind("") { f2 = i as i32; }
    if f2 == 5 { r = r + bit; } bit = bit * 2;
    let mut f3: i32 = 0 - 1;
    if let Some(i) = h.rfind("zz") { f3 = i as i32; }
    if f3 == 0 - 1 { r = r + bit; } bit = bit * 2;
    let mut f4: i32 = 0 - 1;
    if let Some(i) = h.rfind("hello") { f4 = i as i32; }
    if f4 == 0 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
