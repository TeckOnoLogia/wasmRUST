use std::collections::BTreeMap;

struct DP {
    x: i32,
    y: i32,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = String::from("abcdef");
    let mut r: i32 = 0;
    s.replace_range(2..4, "XY");
    if s == "abXYef" {
        r += 1;
    }
    s.replace_range(..1, "Z");
    if s == "ZbXYef" {
        r += 2;
    }
    s.replace_range(4.., "!");
    if s == "ZbXY!" {
        r += 4;
    }
    s.replace_range(2..2, "Q");
    if s == "ZbQXY!" {
        r += 8;
    }
    let mut m: BTreeMap<String, i32> = BTreeMap::new();
    m.insert(String::from("a"), 1);
    m.insert(String::from("b"), 2);
    m.insert(String::from("c"), 3);
    m.insert(String::from("d"), 4);
    let mut sum: i32 = 0;
    for (k, v) in m.range(String::from("b")..String::from("d")) {
        if k.len() == 1 {
            sum += v;
        }
    }
    if sum == 5 {
        r += 16;
    }
    let mut sum2: i32 = 0;
    for (k, v) in m.range(String::from("b")..=String::from("c")) {
        if k.len() == 1 {
            sum2 += v;
        }
    }
    if sum2 == 5 {
        r += 32;
    }
    let mut ks: i32 = 0;
    for k in m.into_keys() {
        ks += k.len() as i32;
    }
    if ks == 4 {
        r += 64;
    }
    let mut m2: BTreeMap<String, i32> = BTreeMap::new();
    m2.insert(String::from("x"), 7);
    m2.insert(String::from("y"), 9);
    let mut vs: i32 = 0;
    for v in m2.into_values() {
        vs += v;
    }
    if vs == 16 {
        r += 128;
    }
    let s2: String = String::from("a=b=c");
    if let Some((l, rest)) = s2.split_once("=") {
        if l == "a" && rest == "b=c" {
            r += 256;
        }
    }
    let s3: String = String::from("abc");
    if let Some((l2, rest2)) = s3.split_once("=") {
        r += 512;
    } else {
        r += 512;
    }
    let mut vd: Vec<i32> = Vec::new();
    vd.push(10);
    vd.push(20);
    vd.push(30);
    vd.push(40);
    vd.push(50);
    let mut ds: i32 = 0;
    for x in vd.drain(1..4) {
        ds += x;
    }
    if ds == 90 {
        r += 1024;
    }
    if vd.len() == 2 && vd[0] == 10 && vd[1] == 50 {
        r += 2048;
    }
    let mut vb: Vec<i32> = Vec::new();
    vb.push(7);
    vb.push(8);
    vb.push(9);
    vb.push(10);
    let mut bs: i32 = 0;
    for x in vb.drain(1..4) {
        if x == 9 {
            break;
        }
        bs += x;
    }
    if bs == 8 && vb.len() == 1 && vb[0] == 7 {
        r += 4096;
    }
    let mut vs: Vec<String> = Vec::new();
    vs.push(String::from("aa"));
    vs.push(String::from("bb"));
    vs.push(String::from("cc"));
    let mut sl: i32 = 0;
    for q in vs.drain(0..2) {
        sl += q.len() as i32;
    }
    if sl == 4 && vs.len() == 1 && vs[0] == "cc" {
        r += 8192;
    }
    let mut vm: Vec<i32> = Vec::new();
    vm.push(1);
    vm.push(2);
    vm.push(3);
    if let Some(x) = vm.get_mut(1) {
        *x += 10;
    }
    if vm[1] == 12 {
        r += 16384;
    }
    if let Some(x) = vm.get_mut(7) {
        *x = 0;
    } else {
        r += 32768;
    }
    let mut ws: Vec<String> = Vec::new();
    ws.push(String::from("aa"));
    if let Some(x) = ws.get_mut(0) {
        *x = String::from("bb");
    }
    if ws[0] == "bb" {
        r += 65536;
    }
    let mut m3: BTreeMap<String, i32> = BTreeMap::new();
    m3.insert(String::from("a"), 1);
    m3.insert(String::from("b"), 2);
    if m3.keys().count() == 2 {
        r += 131072;
    }
    let vsum: i32 = m3.values().sum();
    if vsum == 3 {
        r += 262144;
    }
    if m3.into_keys().count() == 2 {
        r += 524288;
    }
    let mut m4: BTreeMap<String, i32> = BTreeMap::new();
    m4.insert(String::from("x"), 4);
    m4.insert(String::from("y"), 5);
    let ivsum: i32 = m4.into_values().sum();
    if ivsum == 9 {
        r += 1048576;
    }
    let mut vp: Vec<DP> = Vec::new();
    vp.push(DP { x: 1, y: 2 });
    vp.push(DP { x: 4, y: 5 });
    let mut ps: i32 = 0;
    for p in vp.drain(0..1) {
        ps += p.x + p.y;
    }
    if ps == 3 && vp.len() == 1 && vp[0].x == 4 {
        r += 2097152;
    }
    let mut m5: BTreeMap<String, i32> = BTreeMap::new();
    m5.insert(String::from("a"), 1);
    m5.insert(String::from("b"), 2);
    m5.insert(String::from("c"), 3);
    let msum: i32 = m5.values().map(|v| v * 2).sum();
    if msum == 12 {
        r += 4194304;
    }
    let ksum2: i32 = m5.keys().map(|k| k.len() as i32).sum();
    if ksum2 == 3 {
        r += 8388608;
    }
    r + n * 0
}
