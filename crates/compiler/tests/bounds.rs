// Kern-Bounds (v2.612 + Bounds-Patch): Nutzer-Indexoperationen trappen bei
// 0 <= i < len, interne Append-/Raw-Pointer-Pfade bleiben unberuehrt.
// Orakel-Referenz: oracle/cases/d1-core/vec_*_oob.rs, str_slice_*_oob.rs.

const SRC: &str = r#"
#[derive(Clone)]
struct P { k: i32, v: i32 }

#[no_mangle]
pub extern "C" fn st_scalar(n: i32) -> i32 {
    let mut v: Vec<i32> = vec![1, 2, 3];
    v[(n + 5) as usize] = 9;
    let mut r: i32 = 0;
    let mut i: usize = 0;
    while i < v.len() { r += v[i]; i += 1; }
    r
}

#[no_mangle]
pub extern "C" fn st_named(n: i32) -> i32 {
    let mut vp: Vec<P> = Vec::new();
    vp.push(P { k: 1, v: 2 });
    vp.push(P { k: 3, v: 4 });
    vp[(n + 2) as usize] = P { k: 9, v: 18 };
    let mut r: i32 = 0;
    let mut i: usize = 0;
    while i < vp.len() { r += vp[i].k; i += 1; }
    r
}

#[no_mangle]
pub extern "C" fn st_named_field(n: i32) -> i32 {
    let mut vp: Vec<P> = Vec::new();
    vp.push(P { k: 1, v: 2 });
    vp.push(P { k: 3, v: 4 });
    vp[(n + 2) as usize].k = 9;
    let mut r: i32 = 0;
    let mut i: usize = 0;
    while i < vp.len() { r += vp[i].k; i += 1; }
    r
}

#[no_mangle]
pub extern "C" fn st_byte(n: i32) -> i32 {
    let mut b: Vec<u8> = Vec::new();
    b.push(1u8); b.push(2u8); b.push(3u8);
    b[(n + 3) as usize] = 9u8;
    let mut r: i32 = 0;
    let mut i: usize = 0;
    while i < b.len() { r += b[i] as i32; i += 1; }
    r
}

#[no_mangle]
pub extern "C" fn st_vvec(n: i32) -> i32 {
    let mut vv: Vec<Vec<i32>> = Vec::new();
    vv.push(vec![1, 2]);
    vv.push(vec![3, 4]);
    vv[(n + 2) as usize][0] = 7;
    let mut r: i32 = 0;
    let mut i: usize = 0;
    while i < vv.len() {
        let mut j: usize = 0;
        while j < vv[i].len() { r += vv[i][j]; j += 1; }
        i += 1;
    }
    r
}

#[no_mangle]
pub extern "C" fn st_vvec_inner(n: i32) -> i32 {
    let mut vv: Vec<Vec<i32>> = Vec::new();
    vv.push(vec![1, 2]);
    vv.push(vec![3, 4]);
    vv[0][(n + 2) as usize] = 7;
    let mut r: i32 = 0;
    let mut i: usize = 0;
    while i < vv.len() {
        let mut j: usize = 0;
        while j < vv[i].len() { r += vv[i][j]; j += 1; }
        i += 1;
    }
    r
}

#[no_mangle]
pub extern "C" fn rd_named(n: i32) -> i32 {
    let mut vp: Vec<P> = Vec::new();
    vp.push(P { k: 1, v: 2 });
    vp.push(P { k: 3, v: 4 });
    let p: P = vp[(n + 2) as usize].clone();
    p.k * 10 + p.v
}

#[no_mangle]
pub extern "C" fn rd_named_field(n: i32) -> i32 {
    let mut vp: Vec<P> = Vec::new();
    vp.push(P { k: 1, v: 2 });
    vp.push(P { k: 3, v: 4 });
    vp[(n + 2) as usize].k
}

#[no_mangle]
pub extern "C" fn rd_vvec(n: i32) -> i32 {
    let mut vv: Vec<Vec<i32>> = Vec::new();
    vv.push(vec![1, 2]);
    vv.push(vec![3, 4]);
    let mut r: i32 = 0;
    let mut i: usize = 0;
    while i < vv.len() {
        r += vv[i][(n + 2) as usize];
        i += 1;
    }
    r
}

#[no_mangle]
pub extern "C" fn rd_vvec_outer(n: i32) -> i32 {
    let mut vv: Vec<Vec<i32>> = Vec::new();
    vv.push(vec![1, 2]);
    vv.push(vec![3, 4]);
    vv[(n + 2) as usize][0] + vv[0][1]
}

#[no_mangle]
pub extern "C" fn rd_bytes(n: i32) -> i32 {
    let s: String = String::from("abc");
    let b = s.as_bytes();
    b[(n + 3) as usize] as i32
}

#[no_mangle]
pub extern "C" fn sl_range(n: i32) -> i32 {
    let s: String = String::from("abc");
    let hi: i32 = n + 5;
    let t: String = s[0..hi as usize].to_string();
    t.len() as i32
}

#[no_mangle]
pub extern "C" fn sl_lower(n: i32) -> i32 {
    let s: String = String::from("abc");
    let lo: i32 = n + 5;
    let t: String = s[lo as usize..].to_string();
    t.len() as i32
}

#[no_mangle]
pub extern "C" fn len_str_elem(n: i32) -> i32 {
    let mut v: Vec<String> = Vec::new();
    v.push(String::from("abc"));
    v[(n + 1) as usize].len() as i32
}

#[no_mangle]
pub extern "C" fn len_vvec_elem(n: i32) -> i32 {
    let mut v: Vec<Vec<i32>> = Vec::new();
    v.push(vec![5, 6]);
    v[(n + 1) as usize].len() as i32
}

struct LB { names: Vec<String>, rows: Vec<Vec<i32>> }

#[no_mangle]
pub extern "C" fn len_field_elem(n: i32) -> i32 {
    let mut b: LB = LB { names: Vec::new(), rows: Vec::new() };
    b.names.push(String::from("abc"));
    b.rows.push(vec![5, 6]);
    b.names[(n + 1) as usize].len() as i32 + b.rows[(n + 1) as usize].len() as i32
}

#[no_mangle]
pub extern "C" fn cap_wrap_i32(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::with_capacity(1073741824);
    v.push(n);
    v[0]
}

#[no_mangle]
pub extern "C" fn cap_wrap_i64(n: i32) -> i32 {
    let mut v: Vec<i64> = Vec::with_capacity(536870912);
    v.push(n as i64);
    v[0] as i32
}

#[no_mangle]
pub extern "C" fn byte_at_oob(n: i32) -> i32 {
    let s: String = String::from("hello");
    s.byte_at(n) as i32
}

struct FP { xs: Vec<i32>, x: i32 }

#[no_mangle]
pub extern "C" fn field_push_oob(n: i32) -> i32 {
    let mut v: Vec<FP> = Vec::new();
    let mut xs0: Vec<i32> = Vec::new();
    xs0.push(5);
    v.push(FP { xs: xs0, x: 3 });
    let mut w: Vec<i32> = Vec::with_capacity(2);
    w.push(777);
    let before: i32 = w[0];
    v[n as usize].xs.push(9);
    let after: i32 = w[0];
    let mut bad: i32 = 0;
    if before != after { bad = 1; }
    bad
}

#[no_mangle]
pub extern "C" fn sl_inv(n: i32) -> i32 {
    let s: String = String::from("abc");
    let lo: i32 = n + 5;
    let hi: i32 = 3 - (n + 5);
    let t: String = s[lo as usize..hi as usize].to_string();
    t.len() as i32
}
"#;

fn run(case: &str) -> String {
    let wasm = compiler::compile(SRC).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_bounds_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join(format!("{case}.wasm"));
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join(format!("run_{case}.cjs"));
    let script = "const fs=require('fs');\n\
                  const b=fs.readFileSync(process.argv[2]);\n\
                  const name=process.argv[3];\n\
                  WebAssembly.instantiate(b,{}).then(r=>{\n\
                    const e=r.instance.exports;\n\
                    const xs=[-5,-4,-3,-2,-1,0,3];\n\
                    const out=[];\n\
                    for(const n of xs){\n\
                      try{out.push(n+':'+e[name](n));}catch(_){out.push(n+':trap');}\n\
                    }\n\
                    console.log(out.join(' '));\n\
                  });";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .arg(case)
        .output()
        .expect("node");
    assert!(
        out.status.success(),
        "node: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

#[test]
fn vec_store_bounds_skalar_byte_named_vvec() {
    assert_eq!(run("st_scalar"), "-5:14 -4:13 -3:12 -2:trap -1:trap 0:trap 3:trap");
    assert_eq!(run("st_named"), "-5:trap -4:trap -3:trap -2:12 -1:10 0:trap 3:trap");
    assert_eq!(run("st_named_field"), "-5:trap -4:trap -3:trap -2:12 -1:10 0:trap 3:trap");
    assert_eq!(run("st_byte"), "-5:trap -4:trap -3:14 -2:13 -1:12 0:trap 3:trap");
    assert_eq!(run("st_vvec"), "-5:trap -4:trap -3:trap -2:16 -1:14 0:trap 3:trap");
    assert_eq!(run("st_vvec_inner"), "-5:trap -4:trap -3:trap -2:16 -1:15 0:trap 3:trap");
}

#[test]
fn vec_read_bounds_named_vvec_bytes() {
    assert_eq!(run("rd_named"), "-5:trap -4:trap -3:trap -2:12 -1:34 0:trap 3:trap");
    assert_eq!(run("rd_named_field"), "-5:trap -4:trap -3:trap -2:1 -1:3 0:trap 3:trap");
    assert_eq!(run("rd_vvec"), "-5:trap -4:trap -3:trap -2:4 -1:6 0:trap 3:trap");
    assert_eq!(run("rd_vvec_outer"), "-5:trap -4:trap -3:trap -2:3 -1:5 0:trap 3:trap");
    assert_eq!(run("rd_bytes"), "-5:trap -4:trap -3:97 -2:98 -1:99 0:trap 3:trap");
}

#[test]
fn vec_elem_len_bounds() {
    assert_eq!(run("len_str_elem"), "-5:trap -4:trap -3:trap -2:trap -1:3 0:trap 3:trap");
    assert_eq!(run("len_vvec_elem"), "-5:trap -4:trap -3:trap -2:trap -1:2 0:trap 3:trap");
    assert_eq!(run("len_field_elem"), "-5:trap -4:trap -3:trap -2:trap -1:5 0:trap 3:trap");
    assert_eq!(run("byte_at_oob"), "-5:trap -4:trap -3:trap -2:trap -1:trap 0:104 3:108");
    assert_eq!(run("field_push_oob"), "-5:trap -4:trap -3:trap -2:trap -1:trap 0:0 3:trap");
}

#[test]
fn vec_capacity_overflow_traps() {
    assert_eq!(run("cap_wrap_i32"), "-5:trap -4:trap -3:trap -2:trap -1:trap 0:trap 3:trap");
    assert_eq!(run("cap_wrap_i64"), "-5:trap -4:trap -3:trap -2:trap -1:trap 0:trap 3:trap");
}

#[test]
fn str_slice_bounds() {
    assert_eq!(run("sl_range"), "-5:0 -4:1 -3:2 -2:3 -1:trap 0:trap 3:trap");
    assert_eq!(run("sl_lower"), "-5:3 -4:2 -3:1 -2:0 -1:trap 0:trap 3:trap");
    assert_eq!(run("sl_inv"), "-5:3 -4:1 -3:trap -2:trap -1:trap 0:trap 3:trap");
}
