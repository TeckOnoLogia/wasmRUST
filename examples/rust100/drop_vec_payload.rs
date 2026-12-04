static mut SEQ: i32 = 0;
struct Inner { v: i32 }
impl Drop for Inner { fn drop(&mut self) { unsafe { SEQ = SEQ * 10 + self.v; } } }
enum E { B(Vec<Inner>, Inner), A }
struct H { e: E, other: i32 }

fn pv1() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    let e: E = E::B(v, Inner { v: 9 });
    match e { E::B(vv, _) => { let n: i32 = vv.len() as i32; let _ = n; } E::A => {} }
}
fn pv2() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    let e: E = E::B(v, Inner { v: 9 });
    match e { E::B(_, x) => { let z: i32 = x.v; let _ = z; } E::A => {} }
}
fn pv3() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    let e: E = E::B(v, Inner { v: 9 });
    match e { E::B(vv, x) => { let z: i32 = x.v + vv.len() as i32; let _ = z; } E::A => {} }
}
fn two_binds() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    let e: E = E::B(v, Inner { v: 9 });
    match e { E::B(a, b) => { let z: i32 = a.len() as i32 + b.v; let _ = z; } E::A => {} }
}
fn field_vec() {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 1 });
    v.push(Inner { v: 2 });
    let h: H = H { e: E::B(v, Inner { v: 9 }), other: 0 };
    match h.e { E::B(vv, _) => { let n: i32 = vv.len() as i32; let _ = n; } E::A => {} }
    let s: i32 = unsafe { SEQ };
    let _ = s;
}
fn early_vec(n: i32) {
    let mut v: Vec<Inner> = Vec::new();
    v.push(Inner { v: 3 });
    v.push(Inner { v: 4 });
    let e: E = E::B(v, Inner { v: 5 });
    match e { E::B(vv, _) => { if n > 0 { return; } let z: i32 = vv.len() as i32; let _ = z; } E::A => {} }
}


enum IE { A, B(Inner) }
enum EV { B(Vec<IE>, i32), A }
enum ES { B(Vec<String>, i32), A }
fn pv_enum_vec() {
    let mut v: Vec<IE> = Vec::new();
    v.push(IE::B(Inner { v: 1 }));
    v.push(IE::A);
    v.push(IE::B(Inner { v: 2 }));
    let e: EV = EV::B(v, 7);
    match e { EV::B(vv, _) => { let n: i32 = vv.len() as i32; let _ = n; } EV::A => {} }
}
fn pv_string() {
    let mut v: Vec<String> = Vec::new();
    v.push(String::from("ab"));
    let e: ES = ES::B(v, 7);
    match e { ES::B(vv, _) => { let n: i32 = vv.len() as i32; let _ = n; } ES::A => {} }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    unsafe { SEQ = 0; }
    pv1();
    let q1: i32 = unsafe { SEQ };
    if q1 == 129 { r += bit; }
    bit = bit * 2;
    unsafe { SEQ = 0; }
    pv2();
    let q2: i32 = unsafe { SEQ };
    if q2 == 912 { r += bit; }
    bit = bit * 2;
    unsafe { SEQ = 0; }
    pv3();
    let q3: i32 = unsafe { SEQ };
    if q3 == 912 { r += bit; }
    bit = bit * 2;
    unsafe { SEQ = 0; }
    two_binds();
    let q4: i32 = unsafe { SEQ };
    if q4 == 912 { r += bit; }
    bit = bit * 2;
    unsafe { SEQ = 0; }
    field_vec();
    let q5: i32 = unsafe { SEQ };
    if q5 == 129 { r += bit; }
    bit = bit * 2;
    unsafe { SEQ = 0; }
    early_vec(1);
    let q6: i32 = unsafe { SEQ };
    unsafe { SEQ = 0; }
    early_vec(0);
    let q7: i32 = unsafe { SEQ };
    if q6 == 345 { r += bit; }
    bit = bit * 2;
    if q7 == 345 { r += bit; }
    bit = bit * 2;
    unsafe { SEQ = 0; }
    pv_enum_vec();
    let q8: i32 = unsafe { SEQ };
    if q8 == 12 { r += bit; }
    bit = bit * 2;
    unsafe { SEQ = 0; }
    pv_string();
    let q9: i32 = unsafe { SEQ };
    if q9 == 0 { r += bit; }
    r + n * 0
}
