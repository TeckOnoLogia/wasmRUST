#[test]
fn iflet_call_pending_and_continue_lowering() {
    let src = r#"
fn p2(name: &str) -> Option<usize> {
    if name.len() > 0 {
        return Some(3);
    }
    None
}

fn opt(v: i32) -> Option<i32> {
    if v >= 0 {
        Some(v)
    } else {
        None
    }
}

#[no_mangle]
pub extern "C" fn iflet_lit() -> i32 {
    let mut r: i32 = -1;
    if let Some(x) = p2("abc") {
        r = x as i32;
    }
    r
}

#[no_mangle]
pub extern "C" fn iflet_callarg() -> i32 {
    let mut r: i32 = -1;
    if let Some(x) = p2(String::from("abc")) {
        r = x as i32;
    }
    r
}

#[no_mangle]
pub extern "C" fn cont_iflet() -> i32 {
    let mut s: i32 = 0;
    let mut guard: i32 = 0;
    for i in 0..3 {
        guard += 1;
        if guard > 100 {
            break;
        }
        if let Some(v) = opt(i) {
            if v == 0 {
                continue;
            }
            s += 1;
        }
        s += 10;
    }
    s
}

#[no_mangle]
pub extern "C" fn cont_match() -> i32 {
    let mut s: i32 = 0;
    let mut guard: i32 = 0;
    for i in 0..4 {
        guard += 1;
        if guard > 100 {
            break;
        }
        let k: i32 = match i {
            0 => {
                continue;
            }
            _ => i,
        };
        s += k;
    }
    s
}

#[no_mangle]
pub extern "C" fn cont_letif() -> i32 {
    let mut s: i32 = 0;
    let mut guard: i32 = 0;
    for i in 0..4 {
        guard += 1;
        if guard > 100 {
            break;
        }
        let x: i32 = if i == 0 {
            continue;
        } else {
            i
        };
        s += x;
    }
    s
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("regressions.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.iflet_lit(),e.iflet_callarg(),e.cont_iflet(),e.cont_match(),e.cont_letif()].join(','));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(
        stdout,
        "3,3,22,6,6",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn alloc_grows_memory() {
    let src = r#"
#[no_mangle]
pub extern "C" fn big() -> i32 {
    let mut v: Vec<i32> = Vec<i32>::with_cap(20000000);
    v.push(7);
    let x: i32 = v[0];
    x
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("grow.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("grow.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{console.log(String(r.instance.exports.big()));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(
        stdout,
        "7",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn match_guards_with_pending_literals() {
    let src = r#"
enum E {
    A,
    B,
}

fn g(s: &str) -> bool {
    s == "x"
}

#[no_mangle]
pub extern "C" fn guard_expr() -> i32 {
    let e: E = E::A;
    match e {
        E::A if g("x") => 1,
        _ => 2,
    }
}

#[no_mangle]
pub extern "C" fn guard_stmt() -> i32 {
    let e: E = E::A;
    let mut r: i32 = 0;
    match e {
        E::A if g("x") => {
            r = 1;
        }
        _ => {
            r = 2;
        }
    }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("guards.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("guards.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.guard_expr()+','+e.guard_stmt());});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(
        stdout,
        "1,1",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn wildcard_guards_and_result_if_tail() {
    let src = r#"
enum K {
    A,
    B,
}

enum P {
    A,
    B,
}

struct PE {
    msg: String,
    line: usize,
    col: usize,
}

struct E {
    slots: Vec<i32>,
    name: String,
}

fn pick_expr(k: K, x: i32) -> i32 {
    match k {
        K::A => 1,
        _ if x == 1 => 2,
        _ => 3,
    }
}

fn pick_stmt(k: K, x: i32) -> i32 {
    let mut r: i32 = 0;
    match k {
        K::A => {
            r = 1;
        }
        _ if x == 1 => {
            r = 2;
        }
        _ => {
            r = 3;
        }
    }
    r
}

fn pick_field(e: &E, k: K) -> i32 {
    match k {
        K::A => 1,
        _ if e.slots.len() == 1 => 2,
        _ => 3,
    }
}

struct Q {
    k: i32,
}

impl Q {
    fn is_p(&self, p: P) -> bool {
        match p {
            P::A => self.k == 6,
            P::B => self.k == 7,
        }
    }
    fn m(&mut self) -> Result<(), PE> {
        if self.is_p(P::A) {
            Ok(())
        } else if self.is_p(P::B) {
            Ok(())
        } else {
            Err(PE { msg: String::from("x"), line: 0, col: 0 })
        }
    }
}

fn f_tail(k: K) -> Result<i32, PE> {
    match k {
        K::A => Ok(1),
        _ if true => Ok(2),
        _ => Err(PE { msg: String::from("x"), line: 0, col: 0 }),
    }
}

#[no_mangle]
pub extern "C" fn pick_e() -> i32 {
    pick_expr(K::B, 1)
}

#[no_mangle]
pub extern "C" fn pick_s() -> i32 {
    pick_stmt(K::B, 1)
}

#[no_mangle]
pub extern "C" fn pick_f() -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(9);
    let e: E = E { slots: v, name: String::from("x") };
    pick_field(&e, K::B)
}

#[no_mangle]
pub extern "C" fn res_if() -> Result<(), PE> {
    let mut q: Q = Q { k: 7 };
    q.m()?;
    Ok(())
}

#[no_mangle]
pub extern "C" fn res_tail() -> Result<i32, PE> {
    f_tail(K::B)
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("wildguards.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("wildguards.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  const ri=e.res_if();const rt=e.res_tail();\
                  console.log([e.pick_e(),e.pick_s(),e.pick_f(),ri[0],rt[0],rt[1]].join(','));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(
        stdout,
        "2,2,2,1,1,2",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn mut_self_option_tail_call() {
    let src = r#"
fn named2(name: &str) -> Option<i32> {
    if name == "S" {
        return Some(3);
    }
    None
}

struct Cx {
    k: i32,
}

impl Cx {
    fn named(&self, name: &str) -> Option<i32> {
        if name == "S" {
            return Some(4);
        }
        None
    }
    fn em(&mut self, name: &str) -> Option<i32> {
        if name == "S" {
            return Some(5);
        }
        None
    }
    fn e4(&mut self, name: &str) -> Option<i32> {
        named2(name)
    }
    fn e5(&self, name: &str) -> Option<i32> {
        self.named(name)
    }
    fn e6(&mut self, name: &str) -> Option<i32> {
        self.em(name)
    }
    fn call4(&mut self, name: &str) -> i32 {
        let mut r: i32 = -1;
        if let Some(v) = self.e4(name) {
            r = v;
        }
        r
    }
    fn call5(&mut self, name: &str) -> i32 {
        let mut r: i32 = -1;
        if let Some(v) = self.e5(name) {
            r = v;
        }
        r
    }
    fn call6(&mut self, name: &str) -> i32 {
        let mut r: i32 = -1;
        if let Some(v) = self.e6(name) {
            r = v;
        }
        r
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut cx: Cx = Cx { k: 0 };
    let a: i32 = cx.call4("S");
    let b: i32 = cx.call5("S");
    let c: i32 = cx.call6("S");
    a * 10000 + b * 100 + c + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mutselfopt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("mutselfopt.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{console.log(r.instance.exports.run(1));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(
        stdout,
        "30406",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_struct_multi_field_args_and_matche_guards() {
    let src = r#"
#[derive(Clone)]
pub enum S {
    M { a: i32, b: Option<String> },
    N { s: String, o: Option<String> },
    K,
}

fn mk(a: i32, b: Option<String>) -> S {
    S::M { a: a, b: b }
}

fn mk2(s: String, o: Option<String>) -> S {
    S::N { s: s, o: o }
}

fn pick(e: &S) -> i32 {
    match e {
        S::M { a, b } if a == 7 => {
            let mut r: i32 = 100;
            if b.is_some() {
                r += 1;
            }
            r
        }
        S::M { a, b } => *a,
        S::N { s, o } if s.len() == 2 && o.is_some() => 200,
        S::N { s, o } => s.len() as i32,
        S::K => 300,
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: S = mk(7, Some(String::from("q")));
    let b: S = mk(3, None);
    let c: S = mk2(String::from("xy"), Some(String::from("z")));
    let d: S = mk2(String::from("w"), None);
    let mut r: i32 = 0;
    r += pick(&a) * 1000;
    r += pick(&b) * 100;
    r += pick(&c) * 10;
    r += pick(&d);
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("enumstructmulti.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("enumstructmulti.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{console.log(r.instance.exports.run(1));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(
        stdout,
        "103302",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn never_type_diverging_match_arm() {
    let src = r#"
enum K {
    A,
    B,
    C,
}

fn tag(k: K) -> i32 {
    match k {
        K::A => 1,
        K::B => 2,
        _ => unreachable!(),
    }
}

fn pick(c: i32) -> i32 {
    let x: i32 = if c > 0 { 10 } else { return -1; };
    x + c
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut k: K = K::A;
    if n > 5 {
        k = K::B;
    }
    tag(k) * 100 + pick(n)
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("nevertypearm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("nevertypearm.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(3)+','+e.run(7)+','+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(
        stdout,
        "113,217,99",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn bool_toggle_method() {
    let src = r#"
fn parity(n: i32) -> i32 {
    let mut b: bool = false;
    let mut i: i32 = 0;
    while i < n {
        b.toggle();
        i += 1;
    }
    if b { 1 } else { 0 }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    parity(n) * 10 + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("booltoggle.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("booltoggle.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(3)+','+e.run(4)+','+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(
        stdout,
        "13,4,0",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_cast_saturates_like_rust() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = 3000000000.0 as i32;
    let b: i32 = (0.0 - 3000000000.0) as i32;
    let c: i32 = (0.0 / 0.0) as i32;
    a + b + c + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("floatcast.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("floatcast.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+','+e.run(0)+','+e.run(-7));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(
        stdout,
        "4,-1,-8",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_with_capacity_konstruktor() {
    let src = r#"
#[no_mangle]
pub extern "C" fn cap_len(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::with_capacity(8);
    v.push(n);
    v.push(n + 1);
    let l: i32 = v.len() as i32;
    l * 10 + v[1]
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vec_capacity.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("vec_capacity.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{console.log(r.instance.exports.cap_len(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "26",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn mem_take_vec_move() {
    let src = r#"
#[no_mangle]
pub extern "C" fn take_len(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    let w: Vec<i32> = mem::take(&mut v);
    let lw: i32 = w.len() as i32;
    let lv: i32 = v.len() as i32;
    v.push(9);
    lw * 10 + lv * 100 + w[1] + v[0]
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mem_take.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("mem_take.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{console.log(r.instance.exports.take_len(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "35",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}


#[test]
fn boxed_param_slotrange_abi() {
    let mut fields = String::new();
    let mut inits = String::new();
    let mut sum = String::new();
    let mut i: i32 = 0;
    while i < 70 {
        fields.push_str(&format!("    f{i}: i32,\n"));
        inits.push_str(&format!("        f{i}: {i} + n,\n"));
        sum.push_str(&format!("        r = r + self.f{i};\n"));
        i += 1;
    }
    let src = format!(
        r#"
struct Big {{
{fields}}}

impl Big {{
    fn total(&self) -> i32 {{
        let mut r: i32 = 0;
{sum}        r
    }}

    fn bump(&mut self, k: i32) -> i32 {{
        let before: i32 = self.total();
        self.f0 = self.f0 + k;
        self.f69 = self.f69 + 1000;
        self.total() - before
    }}
}}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {{
    let mut b: Big = Big {{
{inits}    }};
    let mut r: i32 = 0;
    r = r + b.total();
    r = r + b.bump(n + 2);
    r = r + b.total();
    r
}}
"#
    );
    let wasm = compiler::compile(&src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("boxed_param.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("boxed_param.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6834 7544",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}


#[test]
fn string_push_str_append() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = String::from("ab");
    s.push_str("cd");
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if s == "abcd" { r = r + bit; } bit = bit * 2;
    if s.len() == 4 { r = r + bit; } bit = bit * 2;
    s.push_str("");
    if s == "abcd" { r = r + bit; } bit = bit * 2;
    let mut t: String = String::new();
    t.push_str("x");
    t.push_str(&s);
    if t == "xabcd" { r = r + bit; } bit = bit * 2;
    if t.len() == 5 { r = r + bit; } bit = bit * 2;
    let mut u: String = String::from("k");
    u.push('!');
    u.push_str(&format!("{}{}", n, "z"));
    if u == "k!5z" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("pushstr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("pushstr.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}


#[test]
fn string_growth_amortized() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = String::new();
    let mut i: i32 = 0;
    while i < n {
        s.push('a');
        i += 1;
    }
    let mut r: i32 = 0;
    if s.len() == n { r = r + 1; }
    if s.contains("aaa") { r = r + 2; }
    if s.byte_at(n - 1) == 97 { r = r + 4; }
    if s.is_empty() { r = r + 8; }
    r
}

#[no_mangle]
pub extern "C" fn grow(n: i32) -> i32 {
    let mut s: String = String::new();
    let mut i: i32 = 0;
    while i < n {
        s.push_str("ab");
        s.push('c');
        i += 1;
    }
    let mut r: i32 = 0;
    if s.len() == n * 3 { r = r + 1; }
    if s.starts_with("ab") { r = r + 2; }
    if s.ends_with("c") { r = r + 4; }
    if s.byte_at(2) == 99 { r = r + 8; }
    r
}

#[no_mangle]
pub extern "C" fn trunc(n: i32) -> i32 {
    let mut s: String = String::new();
    let mut i: i32 = 0;
    while i < n {
        s.push('x');
        i += 1;
    }
    s.truncate(3);
    s.push('y');
    let mut r: i32 = 0;
    if s.len() == 4 { r = r + 1; }
    if s.byte_at(3) == 121 { r = r + 2; }
    if s.contains("xxxy") { r = r + 4; }
    r
}

fn fill(mut s: String, n: i32) -> i32 {
    let mut i: i32 = 0;
    while i < n {
        s.push('a');
        s.push_str("bc");
        i += 1;
    }
    s.len()
}

#[no_mangle]
pub extern "C" fn param(n: i32) -> i32 {
    let s: String = String::new();
    fill(s, n)
}

#[no_mangle]
pub extern "C" fn param2(n: i32) -> i32 {
    let s: String = String::from("xy");
    fill(s, n)
}

#[no_mangle]
pub extern "C" fn alias() -> i32 {
    let mut a: String = String::from("x");
    let b: String = a.clone();
    a.push('1');
    let mut c: String = b;
    c.push('2');
    let mut r: i32 = 0;
    if a == "x1" { r = r + 1; }
    if c == "x2" { r = r + 2; }
    r
}

#[no_mangle]
pub extern "C" fn selfapp() -> i32 {
    let mut s: String = String::from("ab");
    s.push_str(&s);
    let mut r: i32 = 0;
    if s == "abab" { r = 4; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strgrowth.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strgrowth.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(1)+' '+e.run(2)+' '+e.run(3)+' '+e.run(100000));\
                  console.log(e.grow(1)+' '+e.grow(7)+' '+e.grow(100000));\
                  console.log(e.trunc(100000));\
                  console.log(e.param(1)+' '+e.param(7)+' '+e.param(100000));\
                  console.log(e.param2(2));\
                  console.log(e.alias()+' '+e.selfapp());});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "5 5 7 7\n15 15 15\n7\n3 21 300000\n8\n3 4",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}


#[test]
fn string_ends_with_contains() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("hello");
    let p: String = format!("{}{}", "l", "lo");
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if s.starts_with("he") { r = r + bit; } bit = bit * 2;
    if s.ends_with("llo") { r = r + bit; } bit = bit * 2;
    if !s.ends_with("hell") { r = r + bit; } bit = bit * 2;
    if s.ends_with("") { r = r + bit; } bit = bit * 2;
    if !s.ends_with("helloo") { r = r + bit; } bit = bit * 2;
    if s.ends_with(&p) { r = r + bit; } bit = bit * 2;
    if s.contains("ell") { r = r + bit; } bit = bit * 2;
    if !s.contains("xyz") { r = r + bit; } bit = bit * 2;
    if s.contains("") { r = r + bit; } bit = bit * 2;
    if s.contains("hello") { r = r + bit; } bit = bit * 2;
    if !s.contains("hello!") { r = r + bit; } bit = bit * 2;
    if s.contains(&p) { r = r + bit; } bit = bit * 2;
    let t: String = String::from("");
    if t.contains("") { r = r + bit; } bit = bit * 2;
    let u: String = String::from("abcabc");
    if u.contains("cab") { r = r + bit; } bit = bit * 2;
    if u.ends_with("abc") { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strchk.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strchk.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32767 32767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}


#[test]
fn string_trim_ascii_ws() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("  hi \n\t");
    let t: &str = s.trim();
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if t == "hi" { r = r + bit; } bit = bit * 2;
    if t.len() == 2 { r = r + bit; } bit = bit * 2;
    if s.trim() == "hi" { r = r + bit; } bit = bit * 2;
    let e: String = String::from("   ");
    if e.trim() == "" { r = r + bit; } bit = bit * 2;
    let x: String = String::from("abc");
    if x.trim() == "abc" { r = r + bit; } bit = bit * 2;
    let p: String = format!("{}
", "zz");
    if p.trim() == "zz" { r = r + bit; } bit = bit * 2;
    let mut q: String = String::from("\t ab ");
    q.push_str("cd ");
    if q.trim() == "ab cd" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("trimstr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("trimstr.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}


#[test]
fn string_case_and_chains() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("aBc1");
    let u: String = s.to_uppercase();
    let l: String = u.to_lowercase();
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if u == "ABC1" { r = r + bit; } bit = bit * 2;
    if l == "abc1" { r = r + bit; } bit = bit * 2;
    if u.len() == 4 { r = r + bit; } bit = bit * 2;
    if s == "aBc1" { r = r + bit; } bit = bit * 2;
    let e: String = String::from("").to_uppercase();
    if e.len() == 0 { r = r + bit; } bit = bit * 2;
    if s.to_uppercase() == "ABC1" { r = r + bit; } bit = bit * 2;
    let p: String = format!("{}!", s.to_lowercase());
    if p == "abc1!" { r = r + bit; } bit = bit * 2;
    let t: String = String::from(" Hi ").trim().to_uppercase();
    if t == "HI" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strcase.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strcase.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}


#[test]
fn string_replace_all() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("a-b-a");
    let t: String = s.replace("a", "xy");
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if t == "xy-b-xy" { r = r + bit; } bit = bit * 2;
    if t.len() == 7 { r = r + bit; } bit = bit * 2;
    if s == "a-b-a" { r = r + bit; } bit = bit * 2;
    let u: String = s.replace("-", "");
    if u == "aba" { r = r + bit; } bit = bit * 2;
    let v: String = s.replace("zz", "Q");
    if v == "a-b-a" { r = r + bit; } bit = bit * 2;
    let w: String = String::from("abc").replace("abc", "abcabc");
    if w == "abcabc" { r = r + bit; } bit = bit * 2;
    let p: String = format!("{}{}", "l", "-b-");
    let q: String = s.replace(&p, "!");
    if q == "a!" { r = r + bit; } bit = bit * 2;
    let y: String = String::from(" x ").trim().replace("x", "y");
    if y == "y" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strrepl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strrepl.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "191 191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_insert_char() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = String::from("ac");
    s.insert(1, 'b');
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if s == "abc" { r = r + bit; } bit = bit * 2;
    s.insert(0, 'z');
    if s == "zabc" { r = r + bit; } bit = bit * 2;
    s.insert(s.len(), '!');
    if s == "zabc!" { r = r + bit; } bit = bit * 2;
    if s.len() == 5 { r = r + bit; } bit = bit * 2;
    let mut t: String = String::new();
    t.insert(0, 'q');
    if t == "q" { r = r + bit; } bit = bit * 2;
    let mut u: String = String::from("ab");
    let i: usize = 1;
    u.insert(i, 'X');
    if u == "aXb" { r = r + bit; } bit = bit * 2;
    let mut w: String = String::from("ab");
    w.insert(1, '-');
    if w == "a-b" { r = r + bit; } bit = bit * 2;
    let mut v: String = String::from("hello");
    v.insert(2, 'L');
    v.insert(3, 'L');
    if v == "heLLllo" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strins.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strins.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}


#[test]
fn string_truncate_remove() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.swap(0, 2);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if v[0] == 3 && v[1] == 2 && v[2] == 1 { r = r + bit; } bit = bit * 2;
    v.swap(1, 1);
    if v[0] == 3 && v[1] == 2 && v[2] == 1 { r = r + bit; } bit = bit * 2;
    let mut s: Vec<String> = Vec::new();
    s.push("a".to_string());
    s.push("b".to_string());
    s.swap(0, 1);
    if s[0] == "b" && s[1] == "a" { r = r + bit; } bit = bit * 2;
    let mut t: String = String::from("abcdef");
    t.truncate(3);
    if t == "abc" { r = r + bit; } bit = bit * 2;
    t.truncate(0);
    if t.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut u: String = String::from("xy");
    u.truncate(2);
    if u == "xy" { r = r + bit; } bit = bit * 2;
    let mut w: String = format!("{}{}", "ab", "cd");
    w.truncate(1);
    if w == "a" { r = r + bit; } bit = bit * 2;
    let mut q: String = String::from("a-b-c");
    let c1: char = q.remove(1);
    if c1 == '-' && q == "ab-c" { r = r + bit; } bit = bit * 2;
    let c2: char = q.remove(2);
    if c2 == '-' && q == "abc" { r = r + bit; } bit = bit * 2;
    let c3: char = q.remove(0);
    if c3 == 'a' && q == "bc" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strtrunc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strtrunc.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn write_writeln_makros() {
    let src = r#"use std::fmt::Write;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: String = String::new();
    write!(&mut s, "a{}c", n);
    writeln!(&mut s, "x{}", 7);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if s == "a5cx7\n" { r = r + bit; } bit = bit * 2;
    let mut t: String = String::from("[");
    write!(&mut t, "{:3}{:>4}", 5, "ab");
    if t == "[  5  ab" { r = r + bit; } bit = bit * 2;
    let mut u: String = String::new();
    writeln!(&mut u, "z");
    if u.len() == 2 && u == "z\n" { r = r + bit; } bit = bit * 2;
    let mut v: String = String::from("q");
    write!(&mut v, "{}", format!("{}!", "w"));
    if v == "qw!" { r = r + bit; } bit = bit * 2;
    assert!(n >= 0, "n muss >= 0 sein");
    assert_eq!(s.len(), 6, "länge");
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("writemac.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("writemac.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "15 14",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_chars_split_count() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s: String = String::from("abc");
    if s.chars().count() as i32 == 3 { r = r + bit; } bit = bit * 2;
    let e: String = String::from("");
    if e.chars().count() as i32 == 0 { r = r + bit; } bit = bit * 2;
    let a: String = String::from("a,b,c");
    if a.split(",").count() as i32 == 3 { r = r + bit; } bit = bit * 2;
    if e.split(",").count() as i32 == 1 { r = r + bit; } bit = bit * 2;
    let t: String = String::from("a,");
    if t.split(",").count() as i32 == 2 { r = r + bit; } bit = bit * 2;
    if s.split("").count() as i32 == 4 { r = r + bit; } bit = bit * 2;
    let m: String = String::from("x--y--z");
    if m.split("--").count() as i32 == 3 { r = r + bit; } bit = bit * 2;
    let p: String = format!("{}{}", ",", "q");
    if a.split(&p).count() as i32 == 1 { r = r + bit; } bit = bit * 2;
    let u: String = String::from("aaaa");
    if u.split("aa").count() as i32 == 3 { r = r + bit; } bit = bit * 2;
    if String::from("hello world").chars().count() as i32 == 11 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strcount.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strcount.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "991 991",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn cfg_item_filtering() {
    let src = r#"#[cfg(test)]
fn only_test() -> i32 {
    let x: i32 = "nope";
    x
}

#[cfg(unix)]
fn only_unix() -> i32 {
    77
}

#[cfg(not(target_arch = "wasm32"))]
fn not_wasm() -> i32 {
    88
}

#[cfg(feature = "extra")]
fn only_feature() -> i32 {
    99
}

#[cfg(target_arch = "wasm32")]
fn on_wasm() -> i32 {
    5
}

#[cfg(not(unix))]
fn not_unix() -> i32 {
    2
}

fn kept() -> i32 {
    3
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = kept() + on_wasm() + not_unix();
    if cfg!(target_arch = "wasm32") {
        r = r + 4;
    }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cfgitems.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("cfgitems.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "14 14",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn print_stdout_buffer() {
    let src = r#"#[no_mangle]
pub extern "C" fn get_len() -> i32 {
    out_len()
}

#[no_mangle]
pub extern "C" fn get_ptr() -> i32 {
    out_ptr()
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    print!("a{}", n);
    print!("-");
    println!("b");
    let mut r: i32 = 0;
    if out_len() == 5 {
        r = 1;
    }
    print!("x{}-{}", r, "z");
    println!("");
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("printbuf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("printbuf.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  const v=e.run(5);const p=e.get_ptr();const l=e.get_len();\
                  const s=Buffer.from(e.memory.buffer,p,l).toString('latin1');\
                  console.log(v+'|'+s.replace(/\\n/g,'\\\\n'));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1|a5-b\\nx1-z\\n",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_field_retain() {
    let src = r#"struct Bucket {
    xs: Vec<i32>,
    name: String,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut b: Bucket = Bucket { xs: Vec::new(), name: String::from("b") };
    let mut i: i32 = 0;
    while i < 6 {
        b.xs.push(i);
        i = i + 1;
    }
    b.xs.retain(|x| *x % 2 == 0);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if b.xs.len() == 3 { r = r + bit; } bit = bit * 2;
    if b.xs[0] == 0 && b.xs[2] == 4 { r = r + bit; } bit = bit * 2;
    let mut names: Vec<String> = Vec::new();
    names.push("aa".to_string());
    names.push("b".to_string());
    names.push("cc".to_string());
    let mut c: Bucket2 = Bucket2 { ys: Vec::new() };
    c.ys.push("aa".to_string());
    c.ys.push("b".to_string());
    c.ys.push("cc".to_string());
    c.ys.retain(|x| x.len() > 1);
    if c.ys.len() == 2 { r = r + bit; } bit = bit * 2;
    r + n * 0
}

struct Bucket2 {
    ys: Vec<String>,
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fret.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("fret.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7 7",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vfs_write_read_exists() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    fs::write("a.txt", "hello");
    let s: String = fs::read_to_string("a.txt");
    let mut r: i32 = 0;
    if s == "hello" { r = r + 1; }
    if fs::exists("a.txt") { r = r + 2; }
    if !fs::exists("b.txt") { r = r + 4; }
    fs::write("a.txt", "hi");
    let t: String = fs::read_to_string("a.txt");
    if t == "hi" { r = r + 8; }
    let e: String = fs::read_to_string("missing.txt");
    if e.len() == 0 { r = r + 16; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vfs.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("vfs.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vfs_mount_und_flush() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let inp: String = fs::read_to_string("input.txt");
    let mut r: i32 = 0;
    if inp == "abc" { r = r + 1; }
    let d: String = fs::read_to_string("sub/deep.txt");
    if d == "deep" { r = r + 8; }
    let o: String = format!("x{}", inp);
    fs::write("out.txt", o);
    if fs::exists("input.txt") { r = r + 2; }
    fs::remove_file("input.txt");
    if !fs::exists("input.txt") { r = r + 4; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vfsmount_{}", std::process::id()));
    let mnt = dir.join("mnt");
    let outd = dir.join("out");
    std::fs::create_dir_all(mnt.join("sub")).expect("mnt");
    std::fs::create_dir_all(&outd).expect("out");
    std::fs::write(mnt.join("input.txt"), b"abc").expect("input");
    std::fs::write(mnt.join("sub").join("deep.txt"), b"deep").expect("deep");
    let wp = dir.join("vfsm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("scripts")
        .join("wasm_vfs.mjs");
    let out = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .arg("--mount")
        .arg(mnt.to_str().unwrap())
        .arg("--out")
        .arg(outd.to_str().unwrap())
        .arg("--arg")
        .arg("5")
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("RESULT 15"),
        "stdout: {} / stderr: {}",
        stdout,
        String::from_utf8_lossy(&out.stderr)
    );
    let written = std::fs::read_to_string(outd.join("out.txt")).expect("out.txt");
    assert_eq!(written, "xabc");
    assert!(outd.join("sub").join("deep.txt").exists(), "unterordner fehlt");
    assert!(!outd.join("input.txt").exists(), "input.txt haette entfernt sein muessen");
}

#[test]
fn std_roundup_b() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s: String = String::from("  a b  ");
    let t: String = s.trim_start().to_string();
    if t == "a b  " { r = r + bit; } bit = bit * 2;
    let u: String = s.trim_end().to_string();
    if u == "  a b" { r = r + bit; } bit = bit * 2;
    let v: String = s.trim().to_string();
    if v == "a b" { r = r + bit; } bit = bit * 2;

    let h: String = String::from("hello");
    let mut f1: i32 = 0 - 1;
    if let Some(i) = h.find("ll") { f1 = i as i32; }
    if f1 == 2 { r = r + bit; } bit = bit * 2;
    let mut f2: i32 = 0 - 1;
    if let Some(i) = h.find("zz") { f2 = i as i32; }
    if f2 == 0 - 1 { r = r + bit; } bit = bit * 2;
    let mut f3: i32 = 0 - 1;
    if let Some(i) = h.find("") { f3 = i as i32; }
    if f3 == 0 { r = r + bit; } bit = bit * 2;
    let mut f4: i32 = 0 - 1;
    if let Some(i) = h.find("o") { f4 = i as i32; }
    if f4 == 4 { r = r + bit; } bit = bit * 2;
    let mut f6: i32 = 0 - 1;
    if let Some(i) = h.find("hello") { f6 = i as i32; }
    if f6 == 0 { r = r + bit; } bit = bit * 2;
    let h2: String = String::from("abcabc");
    let mut f5: i32 = 0 - 1;
    if let Some(i) = h2.find("bc") { f5 = i as i32; }
    if f5 == 1 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("roundupb.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("roundupb.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vfs_read_dir_listing() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let v: Vec<String> = fs::read_dir(".");
    if v.len() == 3 { r = r + bit; } bit = bit * 2;
    let w: Vec<String> = fs::read_dir("sub");
    if w.len() == 1 { r = r + bit; } bit = bit * 2;
    let e: Vec<String> = fs::read_dir("missing");
    if e.len() == 0 { r = r + bit; } bit = bit * 2;
    let mut has: i32 = 0;
    let mut i: i32 = 0;
    while i < v.len() {
        let s: String = v[i];
        if s == "a.txt" { has = has + 1; }
        if s == "sub" { has = has + 2; }
        if s == "b.txt" { has = has + 4; }
        i = i + 1;
    }
    if has == 7 { r = r + bit; } bit = bit * 2;
    let mut i2: i32 = 0;
    let mut seg: i32 = 0;
    while i2 < w.len() {
        let s2: String = w[i2];
        if s2 == "deep.txt" { seg = seg + 1; }
        i2 = i2 + 1;
    }
    if seg == 1 { r = r + bit; } bit = bit * 2;
    let n1: Vec<String> = fs::read_dir("./sub");
    if n1.len() == 1 { r = r + bit; } bit = bit * 2;
    let n2: Vec<String> = fs::read_dir("sub/");
    if n2.len() == 1 { r = r + bit; } bit = bit * 2;
    let n3: Vec<String> = fs::read_dir("sub/../sub");
    if n3.len() == 1 { r = r + bit; } bit = bit * 2;
    let n4: Vec<String> = fs::read_dir("././");
    if n4.len() == 3 { r = r + bit; } bit = bit * 2;
    let n5: Vec<String> = fs::read_dir("sub/.");
    if n5.len() == 1 { r = r + bit; } bit = bit * 2;
    let mut nm_ok: i32 = 0;
    if n1.len() == 1 {
        let nm: String = n1[0];
        if nm == "deep.txt" { nm_ok = 1; }
    }
    if nm_ok == 1 { r = r + bit; } bit = bit * 2;
    let n7: Vec<String> = fs::read_dir("./sub/");
    if n7.len() == 1 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vfsrd_{}", std::process::id()));
    let mnt = dir.join("mnt");
    std::fs::create_dir_all(mnt.join("sub")).expect("mnt");
    std::fs::write(mnt.join("a.txt"), b"A").expect("a");
    std::fs::write(mnt.join("b.txt"), b"B").expect("b");
    std::fs::write(mnt.join("sub").join("deep.txt"), b"D").expect("deep");
    let wp = dir.join("vfsrd.wasm");
    std::fs::write(&wp, &wasm).expect("wasm");
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("scripts")
        .join("wasm_vfs.mjs");
    let out = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .arg("--mount")
        .arg(mnt.to_str().unwrap())
        .arg("--arg")
        .arg("5")
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("RESULT 4095"),
        "stdout: {} / stderr: {}",
        stdout,
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn std_roundup_c() {
    let src = r#"#[no_mangle]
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
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_roundupc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("roundupc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("roundupc.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn std_roundup_d() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    let s: String = String::from("hello world");
    let mut a: i32 = 0;
    if let Some(t) = s.strip_prefix("hello ") {
        if t == "world" { a = a + 1; }
        if t.len() == 5 { a = a + 2; }
    }
    if a == 3 { r = r + bit; } bit = bit * 2;
    let mut b: i32 = 0;
    if let Some(t) = s.strip_prefix("world") { b = 1; }
    if b == 0 { r = r + bit; } bit = bit * 2;
    let mut c: i32 = 0;
    if let Some(t) = s.strip_prefix("") {
        if t == "hello world" { c = 1; }
    }
    if c == 1 { r = r + bit; } bit = bit * 2;
    let mut d: i32 = 0;
    if let Some(t) = s.strip_suffix("world") {
        if t == "hello " { d = 1; }
    }
    if d == 1 { r = r + bit; } bit = bit * 2;
    let mut e: i32 = 0;
    if let Some(t) = s.strip_suffix("hello") { e = 1; }
    if e == 0 { r = r + bit; } bit = bit * 2;
    let g: String = String::from("abcdef");
    let mut g1: i32 = 0;
    if let Some(t) = g.get(1..3) {
        if t == "bc" { g1 = 1; }
    }
    if g1 == 1 { r = r + bit; } bit = bit * 2;
    let mut g2: i32 = 0;
    if let Some(t) = g.get(2..) {
        if t == "cdef" { g2 = 1; }
    }
    if g2 == 1 { r = r + bit; } bit = bit * 2;
    let mut g3: i32 = 0;
    if let Some(t) = g.get(0..=2) {
        if t == "abc" { g3 = 1; }
    }
    if g3 == 1 { r = r + bit; } bit = bit * 2;
    let mut g4: i32 = 0;
    if let Some(t) = g.get(4..9) { g4 = 1; }
    if g4 == 0 { r = r + bit; } bit = bit * 2;
    let mut g5: i32 = 0;
    if let Some(t) = g.get(3..1) { g5 = 1; }
    if g5 == 0 { r = r + bit; } bit = bit * 2;
    let lo: i32 = 2;
    let hi: i32 = 4;
    let mut g6: i32 = 0;
    if let Some(t) = g.get((lo as usize)..(hi as usize)) {
        if t == "cd" { g6 = 1; }
    }
    if g6 == 1 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_roundupd_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("roundupd.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("roundupd.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vfs_metadata() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if fs::file_size("a.txt") == 5 { r = r + bit; } bit = bit * 2;
    if fs::file_size("sub/deep.txt") == 4 { r = r + bit; } bit = bit * 2;
    if fs::file_size("missing") == 0 - 1 { r = r + bit; } bit = bit * 2;
    if fs::is_dir("sub") { r = r + bit; } bit = bit * 2;
    if !fs::is_dir("a.txt") { r = r + bit; } bit = bit * 2;
    if fs::is_dir(".") { r = r + bit; } bit = bit * 2;
    if fs::is_file("a.txt") { r = r + bit; } bit = bit * 2;
    if !fs::is_file("sub") { r = r + bit; } bit = bit * 2;
    if !fs::is_file("missing") { r = r + bit; } bit = bit * 2;
    fs::write("new.txt", "abc");
    if fs::file_size("new.txt") == 3 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vfsmd_{}", std::process::id()));
    let mnt = dir.join("mnt");
    std::fs::create_dir_all(mnt.join("sub")).expect("mnt");
    std::fs::write(mnt.join("a.txt"), b"hello").expect("a");
    std::fs::write(mnt.join("sub").join("deep.txt"), b"deep").expect("deep");
    let wp = dir.join("vfsmd.wasm");
    std::fs::write(&wp, &wasm).expect("wasm");
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("scripts")
        .join("wasm_vfs.mjs");
    let out = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .arg("--mount")
        .arg(mnt.to_str().unwrap())
        .arg("--arg")
        .arg("5")
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("RESULT 1023"),
        "stdout: {} / stderr: {}",
        stdout,
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vfs_rename_copy() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    fs::rename("a.txt", "b.txt");
    if !fs::exists("a.txt") { r = r + bit; } bit = bit * 2;
    if fs::exists("b.txt") { r = r + bit; } bit = bit * 2;
    if fs::file_size("b.txt") == 5 { r = r + bit; } bit = bit * 2;
    let s: String = fs::read_to_string("b.txt");
    if s == "hello" { r = r + bit; } bit = bit * 2;
    fs::write("c.txt", "xy");
    fs::rename("b.txt", "c.txt");
    if !fs::exists("b.txt") { r = r + bit; } bit = bit * 2;
    if fs::file_size("c.txt") == 5 { r = r + bit; } bit = bit * 2;
    let t: String = fs::read_to_string("c.txt");
    if t == "hello" { r = r + bit; } bit = bit * 2;
    fs::rename("missing.txt", "q.txt");
    if !fs::exists("q.txt") { r = r + bit; } bit = bit * 2;
    fs::copy("c.txt", "d.txt");
    if fs::exists("d.txt") { r = r + bit; } bit = bit * 2;
    if fs::file_size("d.txt") == 5 { r = r + bit; } bit = bit * 2;
    let u: String = fs::read_to_string("d.txt");
    if u == "hello" { r = r + bit; } bit = bit * 2;
    if fs::exists("c.txt") { r = r + bit; } bit = bit * 2;
    fs::write("c.txt", "0123456789");
    fs::copy("d.txt", "c.txt");
    if fs::file_size("c.txt") == 5 { r = r + bit; } bit = bit * 2;
    let v: String = fs::read_to_string("c.txt");
    if v == "hello" { r = r + bit; } bit = bit * 2;
    fs::copy("missing.txt", "e.txt");
    if !fs::exists("e.txt") { r = r + bit; } bit = bit * 2;
    let w: String = fs::read_to_string("sub/deep.txt");
    if w == "deep" { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vfsrn_{}", std::process::id()));
    let mnt = dir.join("mnt");
    std::fs::create_dir_all(mnt.join("sub")).expect("mnt");
    std::fs::write(mnt.join("a.txt"), b"hello").expect("a");
    std::fs::write(mnt.join("sub").join("deep.txt"), b"deep").expect("deep");
    let wp = dir.join("vfsrn.wasm");
    std::fs::write(&wp, &wasm).expect("wasm");
    let script = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("scripts")
        .join("wasm_vfs.mjs");
    let out = std::process::Command::new("node")
        .arg(script.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .arg("--mount")
        .arg(mnt.to_str().unwrap())
        .arg("--arg")
        .arg("5")
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("RESULT 65535"),
        "stdout: {} / stderr: {}",
        stdout,
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_await_ready_futures() {
    let src = r#"async fn double(x: i32) -> i32 {
    x * 2
}

async fn add(a: i32, b: i32) -> i32 {
    let x: i32 = double(a).await;
    let y: i32 = double(b).await;
    x + y
}

async fn chain(n: i32) -> i32 {
    let a: i32 = add(n, 3).await;
    let b: i32 = double(a).await;
    a + b
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: i32 = block_on(chain(n));
    v + 1
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_async_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("async.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "49 19",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_blocks_eager() {
    let src = r#"async fn inc(x: i32) -> i32 {
    x + 1
}

async fn twice(x: i32) -> i32 {
    x * 2
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = block_on(async { n * 2 });
    let b: i32 = block_on(async move { inc(n).await + 1 });
    let c: i32 = block_on(async { inc(n).await + 3 });
    let d: i32 = block_on(async { twice(n).await + inc(n).await });
    let e: i32 = block_on(async {
        let x: i32 = inc(n).await;
        let y: i32 = x * 2;
        y + x
    });
    let f: i32 = block_on(async move {
        let mut s: i32 = 0;
        let mut i: i32 = 0;
        while i < n {
            s = s + i;
            i = i + 1;
        }
        s
    });
    block_on(async {});
    block_on(async move {});
    a + b + c + d + e + f
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_asyncblk_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("asyncblk.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "70 10",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn map_keys_values_iteration() {
    let src = r#"use std::collections::{BTreeMap, HashMap};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert(String::from("a"), n);
    m.insert(String::from("bb"), n + 1);
    m.insert(String::from("ccc"), n + 2);
    let mut klen: i32 = 0;
    let mut nk: i32 = 0;
    for k in m.keys() {
        klen = klen + k.len() as i32;
        nk = nk + 1;
    }
    let mut vsum: i32 = 0;
    let mut nv: i32 = 0;
    for v in m.values() {
        vsum = vsum + v;
        nv = nv + 1;
    }
    let mut bt: BTreeMap<String, i32> = BTreeMap::new();
    bt.insert(String::from("b"), 2);
    bt.insert(String::from("a"), 1);
    bt.insert(String::from("c"), 3);
    let mut order: i32 = 0;
    let mut pos: i32 = 0;
    for k in bt.keys() {
        if pos == 0 && k == "a" { order = order + 1; }
        if pos == 1 && k == "b" { order = order + 2; }
        if pos == 2 && k == "c" { order = order + 4; }
        pos = pos + 1;
    }
    let mut ssum: i32 = 0;
    for v in bt.values() {
        ssum = ssum + v;
    }
    let mut sm: HashMap<String, String> = HashMap::new();
    sm.insert(String::from("x"), String::from("aa"));
    sm.insert(String::from("y"), String::from("bb"));
    let mut hits: i32 = 0;
    for v in sm.values() {
        if v == "aa" { hits = hits + 1; }
        if v == "bb" { hits = hits + 1; }
    }
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if nk == 3 { r = r + bit; } bit = bit * 2;
    if klen == 6 { r = r + bit; } bit = bit * 2;
    if nv == 3 { r = r + bit; } bit = bit * 2;
    if vsum == n * 3 + 3 { r = r + bit; } bit = bit * 2;
    if order == 7 { r = r + bit; } bit = bit * 2;
    if ssum == 6 { r = r + bit; } bit = bit * 2;
    if hits == 2 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mkv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mkv.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn static_items_inline() {
    let src = r#"static BONUS: i32 = 5;
static SCALE: i32 = 3;
pub static LIMIT: i64 = 40;

const OFF: i32 = 2;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = n * SCALE + BONUS;
    if r > 10 {
        r = r + OFF;
    }
    if (LIMIT as i32) > 30 { r = r + 1; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_static_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("static.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0)+' '+e.run(2));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "23 6 14",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn map_count_sum() {
    let src = r#"use std::collections::{BTreeMap, HashMap};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert(String::from("a"), n);
    m.insert(String::from("bb"), n + 1);
    let ck: i32 = m.keys().count() as i32;
    let cv: i32 = m.values().count() as i32;
    let ci: i32 = m.iter().count() as i32;
    let sv: i32 = m.values().sum();
    let mut bt: BTreeMap<String, i64> = BTreeMap::new();
    bt.insert(String::from("x"), 10);
    bt.insert(String::from("y"), 20);
    bt.insert(String::from("z"), 30);
    let sb: i64 = bt.values().sum();
    let cb: i32 = bt.keys().count() as i32;
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if ck == 2 { r = r + bit; } bit = bit * 2;
    if cv == 2 { r = r + bit; } bit = bit * 2;
    if ci == 2 { r = r + bit; } bit = bit * 2;
    if sv == n * 2 + 1 { r = r + bit; } bit = bit * 2;
    if sb == 60 { r = r + bit; } bit = bit * 2;
    if cb == 3 { r = r + bit; } bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mcs_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mcs.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 63 63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_roundup_b() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("abc");
    let mut sum: i32 = 0;
    let mut hits: i32 = 0;
    for ch in s.chars() {
        let cv: i32 = ch as i32;
        sum = sum + cv;
        if cv == 98 { hits = hits + 1; }
    }
    let mut names: Vec<String> = Vec::new();
    names.push(String::from("aa"));
    names.push(String::from("bb"));
    let mut q: i32 = 0;
    let mut nums: Vec<i32> = Vec::new();
    if let Some(x) = nums.first() { q = 1; } else { q = 2; }
    nums.push(n + 7);
    nums.push(n + 9);
    let mut r: i32 = 0;
    let mut bit: i32 = 1;
    if sum == 294 { r = r + bit; } bit = bit * 2;
    if hits == 1 { r = r + bit; } bit = bit * 2;
    if let Some(f) = names.first() {
        if f.as_str() == "aa" { r = r + bit; }
    }
    bit = bit * 2;
    if let Some(l) = names.last() {
        if l.as_str() == "bb" { r = r + bit; }
    }
    bit = bit * 2;
    if q == 2 { r = r + bit; } bit = bit * 2;
    if let Some(x) = nums.first() {
        if *x == n + 7 { r = r + bit; }
    }
    bit = bit * 2;
    if let Some(y) = nums.last() {
        if *y == n + 9 { r = r + bit; }
    }
    bit = bit * 2;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_irb_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("irb.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn try_from_try_into() {
    let src = r#"struct Small {
    v: i32,
}

impl TryFrom<i32> for Small {
    type Error = String;
    fn try_from(x: i32) -> Result<Small, String> {
        if x < 0 {
            return Err(String::from("neg"));
        }
        Ok(Small { v: x })
    }
}

fn score(n: i32) -> Result<i32, String> {
    let s: Small = n.try_into()?;
    Ok(s.v * 2)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: i32 = score(n).unwrap_or(0 - 1);
    let ok: bool = score(n).is_ok();
    let mut r: i32 = v;
    if ok { r = r + 1; }
    if score(n).is_err() { r = r + 100; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_tf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("tf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(-3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "11 99",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn error_from_in_question_chain() {
    let src = r#"struct MyErr {
    msg: String,
}

impl From<i32> for MyErr {
    fn from(code: i32) -> MyErr {
        MyErr { msg: format!("fehler {}", code) }
    }
}

fn inner(x: i32) -> Result<i32, i32> {
    if x < 0 {
        return Err(0 - x);
    }
    Ok(x * 2)
}

fn outer(x: i32) -> Result<i32, MyErr> {
    let v: i32 = inner(x)?;
    Ok(v + 1)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Ok(v) = outer(n) {
        r = v;
    }
    if let Err(e) = outer(n) {
        r = 0 - e.msg.len() as i32;
    }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ef_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ef.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(-3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "11 -8",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn macros_rules_subset() {
    let src = r#"macro_rules! square {
    ($x:expr) => {
        ($x) * ($x)
    };
}

macro_rules! five {
    () => {
        5
    };
}

macro_rules! addmul {
    ($a:expr, $b:expr) => {
        $a * $b + $a
    };
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = square!(n + 1);
    let b: i32 = five!();
    let c: i32 = addmul!(n, 3);
    a + b + c
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mac_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mac.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "61 6 33",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_join_state_machine() {
    let src = r#"async fn two(id: i32) -> i32 {
    let mut a: i32 = id;
    yield_now().await;
    a = a + 10;
    yield_now().await;
    a = a + 100;
    a
}

async fn one(id: i32) -> i32 {
    let mut a: i32 = id;
    yield_now().await;
    a = a + 1000;
    a
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b, r) = join!(spawn(two(n)), one(n));
    a + b * 10 + r * 100000
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_aj_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("aj.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "410110 410165",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_generics_fixed_array() {
    let src = r#"struct Fixed<const N: usize> {
    data: [i32; N],
    count: i32,
}

impl Fixed<4> {
    fn total(&self) -> i32 {
        let mut s: i32 = 0;
        for x in self.data.iter() {
            s = s + *x;
        }
        s + self.count
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut f: Fixed<4> = Fixed {
        data: [n, n + 1, n + 2, n + 3],
        count: 4,
    };
    let t: i32 = f.total();
    f.data[0] = n * 10;
    t + f.data[0] + f.data.len() as i32
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cg_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cg.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "84 14 56",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_yield_in_while_loop() {
    let src = r#"async fn counter(n: i32) -> i32 {
    let mut i: i32 = 0;
    let mut acc: i32 = 0;
    while i < n {
        acc = acc + i * i;
        yield_now().await;
        i = i + 1;
    }
    acc
}

async fn fixed() -> i32 {
    let mut a: i32 = 7;
    yield_now().await;
    a = a * 3;
    a
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(counter(n)), fixed());
    a * 100 + b
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_awl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("awl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "21 521 3021",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_yield_in_for_loop() {
    let src = r#"async fn total(n: i32) -> i32 {
    let mut acc: i32 = 0;
    for i in 0..n {
        acc = acc + i;
        yield_now().await;
    }
    acc
}

async fn tick() -> i32 {
    let mut a: i32 = 5;
    yield_now().await;
    a = a + 1;
    a
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(total(n)), tick());
    a * 10 + b
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_afl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("afl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6 36 106",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_yield_in_nested_if() {
    let src = r#"async fn pick(n: i32) -> i32 {
    let mut i: i32 = 0;
    let mut s: i32 = 0;
    while i < n {
        if i < 2 {
            s = s + 1;
            yield_now().await;
        } else {
            s = s + 100;
            yield_now().await;
            s = s + 100;
        }
        i = i + 1;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(pick(n), pick(1));
    a * 1000 + b
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_aif_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("aif.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(1)+' '+e.run(2)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1 1001 2001 202001",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_yield_in_iflet_option() {
    let src = r#"fn maybe(n: i32) -> Option<i32> {
    if n > 0 { Some(n * 2) } else { None }
}

async fn opt(n: i32) -> i32 {
    let mut s: i32 = 0;
    if let Some(x) = maybe(n) {
        s = x;
        yield_now().await;
        s = s + 1;
    } else {
        s = 7;
        yield_now().await;
        s = s + 2;
    }
    s
}

async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(opt(n)), tick());
    a * 100 + b
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ailo_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ailo.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "904 904 1104",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_yield_in_iflet_result() {
    let src = r#"fn res(n: i32) -> Result<i32, i32> {
    if n > 0 { Ok(n * 2) } else { Err(0 - n) }
}

async fn rr(n: i32) -> i32 {
    let mut s: i32 = 0;
    if let Ok(x) = res(n) {
        s = x;
        yield_now().await;
        s = s + 1;
    } else {
        s = 5;
        yield_now().await;
        s = s + 2;
    }
    s
}

async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(rr(n)), tick());
    a * 100 + b
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ailr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ailr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "704 704 1104",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_yield_loop_with_break_and_continue() {
    let src = r#"async fn skip(n: i32) -> i32 {
    let mut i: i32 = 0;
    let mut s: i32 = 0;
    while i < n {
        i = i + 1;
        if i == 2 { continue; }
        s = s + i;
        yield_now().await;
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(skip(n))
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_alc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("alc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "0 4 13",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_yield_in_whilelet() {
    let src = r#"fn next_val(n: i32, k: i32) -> Option<i32> {
    if k < n { Some(k + 1) } else { None }
}

async fn drain(n: i32) -> i32 {
    let mut k: i32 = 0;
    let mut s: i32 = 0;
    while let Some(x) = next_val(n, k) {
        yield_now().await;
        s = s + x;
        k = k + 1;
    }
    s
}

async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(drain(n)), tick());
    a * 100 + b
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_awl2_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("awl2.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4 604 1504",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_yield_in_nested_loops() {
    let src = r#"async fn tri(n: i32) -> i32 {
    let mut s: i32 = 0;
    for i in 0..n {
        for j in 0..i {
            s = s + 1;
            yield_now().await;
        }
    }
    s
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(tri(n))
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_anl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("anl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(2)+' '+e.run(4));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "0 1 6",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_block_as_join_task() {
    let src = r#"async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(
        async {
            let mut i: i32 = 0;
            let mut s: i32 = 0;
            while i < 3 {
                s = s + i;
                yield_now().await;
                i = i + 1;
            }
            s
        },
        tick()
    );
    a * 100 + b + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_abt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("abt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "304 304",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_block_task_with_captures() {
    let src = r#"async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let base: i32 = n * 3;
    let k: i32 = n + 1;
    let (a, b) = join!(
        async {
            let mut s: i32 = base + k;
            yield_now().await;
            s = s + 10;
            s
        },
        tick()
    );
    a * 100 + b + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_abc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("abc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1104 3104",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_yield_in_iflet_string() {
    let src = r#"fn maybe_s(n: i32) -> Option<String> {
    if n > 0 { Some(String::from("abcd")) } else { None }
}

async fn f(n: i32) -> i32 {
    let mut acc: i32 = 0;
    if let Some(s) = maybe_s(n) {
        yield_now().await;
        acc = s.len() as i32;
    } else {
        acc = 99;
    }
    acc
}

async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(f(n)), tick());
    a * 100 + b
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ails_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ails.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "9904 404",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_yield_in_iflet_enum_payload() {
    let src = r#"enum K {
    Zero,
    One(i32),
}

fn maybe_k(n: i32) -> Option<K> {
    if n > 0 { Some(K::One(n)) } else { None }
}

async fn f(n: i32) -> i32 {
    let mut acc: i32 = 0;
    let mut seen: i32 = 0;
    if let Some(k) = maybe_k(n) {
        yield_now().await;
        match k {
            K::Zero => { acc = 11; }
            K::One(v) => { acc = v; }
        }
        seen = 1;
        yield_now().await;
    } else {
        acc = 90;
    }
    acc + seen * 1000
}

async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(f(n)), tick());
    a * 100 + b
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_aie_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("aie.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "9004 100504",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_return_in_loops() {
    let src = r#"async fn g(n: i32) -> i32 {
    let mut i: i32 = 0;
    while i < 100 {
        i = i + 1;
        yield_now().await;
        if i == n { return i * 10; }
    }
    -1
}

async fn h(n: i32) -> i32 {
    yield_now().await;
    let mut j: i32 = 0;
    loop {
        j = j + 1;
        if j >= n { return j * 2; }
    }
    j
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = block_on(g(n));
    let b: i32 = block_on(h(n));
    a * 1000 + b
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_art_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("art.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(2)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-998 20004 50010",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_enum_cmp_on_capture() {
    let src = r#"#[derive(PartialEq)]
enum E {
    A,
    B,
}

fn maybe_e(n: i32) -> Option<E> {
    if n > 0 { Some(E::B) } else { None }
}

async fn f(n: i32) -> i32 {
    let mut acc: i32 = 0;
    if let Some(k) = maybe_e(n) {
        yield_now().await;
        if k == E::B { acc = 2; } else { acc = 3; }
    } else {
        acc = 7;
    }
    acc
}

async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(f(n)), tick());
    a * 100 + b
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_aec_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("aec.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "704 204",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_yield_in_iflet_struct_payload() {
    let src = r#"struct T {
    name: String,
    v: i32,
}

fn maybe_t(n: i32) -> Option<T> {
    if n > 0 { Some(T { name: String::from("ab"), v: n }) } else { None }
}

async fn h(n: i32) -> i32 {
    let mut acc: i32 = 0;
    if let Some(t) = maybe_t(n) {
        yield_now().await;
        acc = t.name.len() as i32 * 10 + t.v;
    } else {
        acc = 5;
    }
    acc
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    block_on(h(n))
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ais_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ais.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "5 23 25",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_if_branch_prefix_statements() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = if n > 0 {
        let mut w: Vec<i32> = Vec::new();
        w.push(n + 1);
        w.push(n + 2);
        w
    } else {
        vec![0]
    };
    let vs: Vec<String> = if n > 0 {
        let s: String = format!("v{}", n);
        let mut ws: Vec<String> = Vec::new();
        ws.push(s);
        ws
    } else {
        vec![String::from("z")]
    };
    v.len() as i32 + v[0] + vs.len() as i32 + vs[0].len() as i32
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vecif_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vecif.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3 11",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn array_als_param_und_rueckgabe() {
    let src = r#"fn sum4(a: [i32; 4]) -> i32 {
    let mut s: i32 = 0;
    let mut i: i32 = 0;
    while i < 4 {
        s = s + a[i];
        i = i + 1;
    }
    s
}

fn first3(n: i32) -> [i32; 3] {
    [n, n + 1, n + 2]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 4] = [n, n + 1, n + 2, n + 3];
    let b: [i32; 3] = first3(n);
    sum4(a) + b[0] + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_arr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("arr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_generics_mehrere_instanzen() {
    let src = r#"struct Fixed<const N: usize> {
    data: [i32; N],
    count: i32,
}

impl Fixed<4> {
    fn total(&self) -> i32 {
        let mut s: i32 = 0;
        for x in self.data.iter() {
            s = s + *x;
        }
        s + self.count
    }
}

impl Fixed<8> {
    fn total(&self) -> i32 {
        let mut s: i32 = 0;
        for x in self.data.iter() {
            s = s + *x;
        }
        s * 2 + self.count
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: Fixed<4> = Fixed {
        data: [n, 1, 2, 3],
        count: 4,
    };
    let b: Fixed<8> = Fixed {
        data: [n, 1, 2, 3, 4, 5, 6, 7],
        count: 8,
    };
    a.total() + b.total() * 1000
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cgm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cgm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "64010 74015",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_generics_enum_instanzen() {
    let src = r#"enum Buf<const N: usize> {
    Empty,
    Data([i32; N]),
}

impl Buf<4> {
    fn tag(&self) -> i32 {
        4
    }
}

impl Buf<8> {
    fn tag(&self) -> i32 {
        8
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 4] = [n, 1, 2, 3];
    let b: Buf<4> = Buf::Data(a);
    let c: [i32; 8] = [n, 1, 2, 3, 4, 5, 6, 7];
    let d: Buf<8> = Buf::Data(c);
    let mut r: i32 = 0;
    match b {
        Buf::Empty => { r = 0; }
        Buf::Data(v) => { r = r + v[0] + v[1] + v[2] + v[3]; }
    }
    match d {
        Buf::Empty => { r = r + 100; }
        Buf::Data(w) => { r = r + w[0] + w[1] + w[2] + w[3] + w[4] + w[5] + w[6] + w[7]; }
    }
    r + b.tag() * 1000 + d.tag() * 100000
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cge_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cge.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "804034 804044",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_yield_in_iflet_struct_mit_enum_feld() {
    let src = r#"#[derive(PartialEq)]
enum Kind {
    A,
    B,
}

struct S {
    k: Kind,
    v: i32,
}

fn maybe_s(n: i32) -> Option<S> {
    if n > 0 { Some(S { k: Kind::B, v: n }) } else { None }
}

async fn f(n: i32) -> i32 {
    let mut acc: i32 = 0;
    if let Some(s) = maybe_s(n) {
        yield_now().await;
        if s.k == Kind::B {
            acc = s.v;
        } else {
            acc = 50;
        }
        yield_now().await;
        acc = acc + 1;
    } else {
        acc = 99;
    }
    acc
}

async fn tick() -> i32 {
    let mut b: i32 = 3;
    yield_now().await;
    b + 1
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let (a, b) = join!(spawn(f(n)), tick());
    a * 100 + b
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ase_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ase.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "9904 604",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn array_laenge_null() {
    let src = r#"struct Empty {
    data: [i32; 0],
    v: i32,
}

fn zero() -> [i32; 0] {
    []
}

fn count(a: [i32; 0]) -> i32 {
    a.len() as i32
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 0] = [];
    let b: [i32; 0] = zero();
    let e: Empty = Empty { data: [], v: n };
    count(a) + count(b) + e.data.len() as i32 + e.v
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_azl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("azl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "0 5",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_generics_freie_fn_turbofish() {
    let src = r#"fn take<const N: usize>(a: [i32; N]) -> i32 {
    a.len() as i32 + a[0]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a2: [i32; 2] = [n, 1];
    let a5: [i32; 5] = [n, 1, 2, 3, 4];
    take::<2>(a2) * 100 + take::<5>(a5)
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cff_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cff.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "205 710",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn array_const_ausdruck_laenge() {
    let src = r#"const K: usize = 2;

fn total(a: [i32; K + 1]) -> i32 {
    a.len() as i32 + a[0] + a[K]
}

fn wrap(n: i32) -> [i32; K * 2] {
    [n, n + 1, n + 2, n + 3]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; K + 1] = [n, 1, 2];
    let b: [i32; K * 2] = wrap(n);
    total(a) * 100 + b[0] + b[3]
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_acl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("acl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "503 1013",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_fn_wert_ausdruck() {
    let src = r#"fn addn<const N: usize>(x: i32) -> i32 {
    x + N as i32
}

fn scaled<const N: usize>(a: [i32; N]) -> i32 {
    a.len() as i32 * N as i32
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    addn::<3>(n) + scaled::<2>([n, 1]) * 100
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cfv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cfv.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "403 408",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn array_len_auswertung_const_ausdruck() {
    let src = r#"const K: usize = 2;

fn sum6(a: [i32; (K + 1) * 2]) -> i32 {
    a.len() as i32 + a[0]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; (K + 1) * 2] = [n, 1, 2, 3, 4, 5];
    sum6(a)
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ale_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ale.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6 11",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_param_laenge_geprueft() {
    let src = r#"fn build<const N: usize>(x: i32) -> i32 {
    let a: [i32; N] = [x, 1, 2];
    a.len() as i32 + a[0]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    build::<3>(n)
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cpl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cpl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3 8",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn array_param_und_rueckgabe_laengen_geprueft() {
    let src = r#"fn take3(a: [i32; 3]) -> i32 {
    a[0] + a[1] + a[2]
}

fn make3(n: i32) -> [i32; 3] {
    [n, 1, 2]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 3] = make3(n);
    take3([n, 1, 2]) + take3(a)
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_apl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("apl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6 16",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_element_i64_feld_direktzugriff() {
    let src = r#"struct D {
    a: i32,
    b: i64,
    c: i32,
}

struct F {
    x: i32,
    y: f64,
    z: i32,
}

fn mk(a: i32, b: i64, c: i32) -> D {
    D { a: a, b: b, c: c }
}

fn mf(x: i32, y: f64, z: i32) -> F {
    F { x: x, y: y, z: z }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<D> = Vec::new();
    let d0: D = mk(n, 100 + n as i64, 7);
    let d1: D = mk(n + 1, 200 + n as i64, 8);
    v.push(d0);
    v.push(d1);
    v[1].c = v[1].c + 40;
    let mut w: Vec<F> = Vec::new();
    let f0: F = mf(n, 1.5, 3);
    let f1: F = mf(n + 2, 2.5, 4);
    w.push(f0);
    w.push(f1);
    let fs: f64 = w[1].y;
    v[1].a * 1000 + (v[1].b as i32) * 10 + v[1].c + v[0].c + (fs * 100.0) as i32
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vei_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vei.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3305 8355",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn array_len_arithmetik_und_variablen_check() {
    let src = r#"const K: usize = 6;
const M: usize = 2;

fn make3(n: i32) -> [i32; K / 2] {
    [n, 1, 2]
}

fn sum3(a: [i32; K / 2]) -> i32 {
    a.len() as i32 + a[0] + a[2]
}

fn pass3(a: [i32; 3]) -> i32 {
    let b: [i32; 3] = a;
    b[1] + b[2]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; K * M - 4] = [n, 1, 2, 3, 4, 5, 6, 7];
    let b: [i32; (K + M) / 2] = [n, 1, 2, 3];
    let c: [i32; K / 2] = make3(n);
    let d: [i32; 3] = c;
    a[7] + b[3] + sum3(c) + pass3(d)
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ala_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ala.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "18 23",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_vec_sprachfeature() {
    let src = r#"fn make_v(n: i32) -> Vec<i32> {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    v.push(n + 1);
    v
}

fn make_s(n: i32) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    v.push(format!("a{}", n));
    v
}

fn maybe_v(n: i32) -> Option<Vec<i32>> {
    if n > 0 {
        Some(make_v(n))
    } else {
        None
    }
}

fn maybe_s(n: i32) -> Option<Vec<String>> {
    if n > 0 {
        Some(make_s(n))
    } else {
        None
    }
}

fn take_ov(o: Option<Vec<i32>>) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = o {
        r = v.len() as i32;
    }
    r
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = maybe_v(n) {
        r = v.len() as i32 * 10 + v[0] + v[1];
    } else {
        r = 99;
    }
    let mut q: i32 = 0;
    if let Some(s) = maybe_s(n) {
        let f: String = s[0].clone();
        q = s.len() as i32 * 100 + f.len() as i32;
    }
    let none_v: Option<Vec<i32>> = None;
    let mut p: i32 = 0;
    if let Some(w) = none_v {
        p = 1000;
    } else {
        p = 7;
    }
    r + q + p + take_ov(Some(make_v(n)))
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_opv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("opv.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "108 142",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_branch_locals_materialisiert() {
    let src = r#"fn maybe_v(n: i32) -> Option<Vec<i32>> {
    if n > 0 {
        let mut v: Vec<i32> = Vec::new();
        v.push(n);
        v.push(n + 1);
        Some(v)
    } else {
        None
    }
}

fn maybe_sum(n: i32) -> Option<i32> {
    if n > 0 {
        let mut s: i32 = 0;
        let mut i: i32 = 0;
        while i < n {
            s = s + i;
            i = i + 1;
        }
        s = s * 10;
        Some(s)
    } else {
        None
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = maybe_v(n) {
        r = v.len() as i32 * 10 + v[0] + v[1];
    } else {
        r = 99;
    }
    let mut s: i32 = 0;
    if let Some(a) = maybe_sum(n) {
        s = a;
    }
    r + s
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_obl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("obl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "99 131",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_vec_named_element_sprachfeature() {
    let src = r#"struct P {
    x: i32,
    y: i32,
}

enum E {
    A,
    B,
}

fn make_p(n: i32) -> Vec<P> {
    let mut v: Vec<P> = Vec::new();
    v.push(P { x: n, y: n + 1 });
    v.push(P { x: n + 2, y: n + 3 });
    v
}

fn maybe_p(n: i32) -> Option<Vec<P>> {
    if n > 0 {
        Some(make_p(n))
    } else {
        None
    }
}

fn take_op(o: Option<Vec<P>>) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = o {
        let p: P = v[0];
        r = v.len() as i32 * 10 + p.x;
    }
    r
}

fn make_e(n: i32) -> Vec<E> {
    let mut v: Vec<E> = Vec::new();
    v.push(E::A);
    v.push(E::B);
    let mut i: i32 = 0;
    while i < n % 2 {
        v.push(E::A);
        i += 1;
    }
    v
}

fn maybe_e(n: i32) -> Option<Vec<E>> {
    if n > 0 {
        Some(make_e(n))
    } else {
        None
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = maybe_p(n) {
        let p: P = v[1];
        r = v.len() as i32 * 100 + p.x + p.y;
    } else {
        r = 1;
    }
    let none_p: Option<Vec<P>> = None;
    let mut q: i32 = 0;
    if let Some(w) = none_p {
        q = 999 + w.len() as i32;
    } else {
        q = 7;
    }
    let mut e: i32 = 0;
    let ov: Option<Vec<E>> = maybe_e(n);
    match ov {
        Some(u) => {
            let u0: E = u[0];
            let u1: E = u[1];
            if u0 == E::A {
                e = 10;
            }
            if u1 == E::B {
                e = e + 5;
            }
        }
        None => {
            e = 3;
        }
    }
    r + q + e + take_op(Some(make_p(n)))
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_opvn_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("opvn.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 262",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_if_elseif_mit_format_then() {
    let src = r#"fn sel(n: i32) -> String {
    if n > 0 {
        format!("ab")
    } else if n > -100 {
        format!("cd")
    } else {
        format!("ef")
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let enc: String = if n > 0 {
        format!("enum:{}", n)
    } else if n > -100 {
        format!("cd")
    } else {
        format!("ef")
    };
    let s: String = sel(n);
    let mut r: i32 = 0;
    if enc == "enum:5" {
        r = 1;
    }
    r + enc.len() as i32 * 10 + s.len() as i32 * 100
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sie_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sie.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(-50)+' '+e.run(-500));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "261 220 220",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_vec_als_struct_feld_sprachfeature() {
    let src = r#"struct P {
    x: i32,
}

enum E {
    A,
    B,
}

struct Bag {
    xs: Option<Vec<P>>,
    tag: i32,
}

struct BagE {
    es: Option<Vec<E>>,
    tag: i32,
}

fn make_p(n: i32) -> Vec<P> {
    let mut v: Vec<P> = Vec::new();
    v.push(P { x: n });
    v.push(P { x: n + 1 });
    v
}

fn make_e(n: i32) -> Vec<E> {
    let mut v: Vec<E> = Vec::new();
    v.push(E::A);
    if n > 0 {
        v.push(E::B);
    }
    v
}

fn take_ov(o: Option<Vec<P>>) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = o {
        let p: P = v[0];
        r = v.len() as i32 * 100 + p.x;
    } else {
        r = -1;
    }
    r
}

fn take_bag(b: Bag) -> i32 {
    let mut r: i32 = 0;
    if let Some(v) = b.xs {
        r = v.len() as i32 + 1000;
    }
    r + b.tag
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: Bag = Bag { xs: Some(make_p(n)), tag: 2 };
    let mut r: i32 = 0;
    if let Some(v) = b.xs {
        let p: P = v[1];
        r = v.len() as i32 * 10 + p.x + b.tag;
    }
    let be: BagE = BagE { es: Some(make_e(n)), tag: 4 };
    let mut e: i32 = 0;
    if let Some(u) = be.es {
        let u0: E = u[0];
        if u0 == E::A {
            e = 15;
        }
        e = e + u.len() as i32 + be.tag;
    }
    let b2: Bag = Bag { xs: Some(make_p(n)), tag: 0 };
    let t: i32 = take_ov(b2.xs);
    let mut b3: Bag = Bag { xs: None, tag: 7 };
    let mut u: i32 = 0;
    if b3.xs.is_some() {
        u = 9;
    }
    if b3.xs.is_none() {
        u = u + 3;
    }
    let copy: Option<Vec<P>> = b3.xs;
    let mut cp: i32 = 0;
    if let Some(w) = copy {
        cp = 500 + w.len() as i32;
    }
    b3.xs = Some(make_p(n));
    let mut asg: i32 = 0;
    if let Some(w2) = b3.xs {
        asg = 600 + w2.len() as i32;
    }
    r + e + t + take_ov(b3.xs) + take_bag(b) + u + cp + asg
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_opvf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("opvf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2068 2052",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_struct_vec_option_felder_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_struct_vec_option.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_esvo_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("esvo.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "62 71 55",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn return_in_iterator_schleifen_sprachfeature() {
    let src = include_str!("../../../examples/rust100/return_in_loops.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ril_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ril.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4 24 446",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn array_if_match_rueckgabe_und_zwei_const_parameter() {
    let src = include_str!("../../../examples/rust100/array_if_return.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_air_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("air.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3432 3437 3844",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let src2 = r#"const K: usize = 1;

fn fill<const N: usize, const M: usize>(x: i32) -> [i32; N * M + K] {
    [x, x + 1, x + 2, x + 3, x + 4, x + 5, x + 6]
}

fn total<const N: usize, const M: usize>(a: [i32; N * M + K]) -> i32 {
    a.len() as i32 + a[0] + a[6]
}

fn combine<const N: usize, const M: usize>(a: [i32; N * M], b: [i32; N + M]) -> i32 {
    a.len() as i32 * 10 + b.len() as i32 + a[0] + b[0] + a[N * M - 1]
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: [i32; 7] = fill::<2, 3>(n);
    let a6: [i32; 6] = [n, 1, 2, 3, 4, 5];
    let b: [i32; 5] = [n, 1, 2, 3, 4];
    total::<3, 2>(a) * 1000 + combine::<2, 3>(a6, b)
}
"#;
    let wasm2 = compiler::compile(src2).expect("compilen2");
    let wp2 = dir.join("c2i.wasm");
    std::fs::write(&wp2, &wasm2).expect("write wasm2");
    let out2 = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp2.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out2.stdout).trim(),
        "3060 13070 23080",
        "stderr: {}",
        String::from_utf8_lossy(&out2.stderr)
    );
}

#[test]
fn return_in_adapter_closures_sprachfeature() {
    let src = include_str!("../../../examples/rust100/clos_return.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(2)+' '+e.run(-5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "213 313 313",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn future_trait_objekte_sprachfeature() {
    let src = r#"async fn make(n: i32) -> i32 {
    n + 1
}

fn boxit(n: i32) -> Box<dyn Future<Output = i32>> {
    Box::new(make(n))
}

fn take(f: &mut dyn Future<Output = i32>) -> i32 {
    f.await
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let f: Box<dyn Future<Output = i32>> = boxit(n);
    let g: Box<dyn Future<Output = i32>> = Box::new(make(n * 2));
    let a: i32 = block_on(f);
    let b: i32 = block_on(g);
    let c: i32 = make(n + 10).await;
    let mut h: i32 = 0;
    h = make(n + 20);
    let d: i32 = take(&mut h);
    let e: i32 = h.await;
    a * 100000 + b * 1000 + c * 10 + d + e
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_futobj_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("futobj.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(5)+' '+e.run(0)+' '+e.run(2));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "611212 101152 305176",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn return_in_wert_closures_sprachfeature() {
    let src = include_str!("../../../examples/rust100/value_clos_return.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vcr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vcr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "301901325 201900525 109900830",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn for_ueber_adaptierte_iteratoren_sprachfeature() {
    let src = include_str!("../../../examples/rust100/for_adapters.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fora_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fora.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "68091236 172136191 269196246",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_map_closures_mit_return_sprachfeature() {
    let src = include_str!("../../../examples/rust100/string_map_return.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_smr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("smr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "34201 24201 22202",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn eigener_iterator_for_sprachfeature() {
    let src = include_str!("../../../examples/rust100/custom_iterator.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cit_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cit.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "600 600 15130600",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn macro_rules_repetitionen_sprachfeature() {
    let src = include_str!("../../../examples/rust100/macro_repetition.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mrep_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mrep.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2780 8330 13880",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn dyn_dispatch_und_namens_generics_sprachfeature() {
    let src = include_str!("../../../examples/rust100/dyn_dispatch.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dyn_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dyn.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-10585010 20000 10625010",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn dyn_mut_copyback_und_unit_generics_sprachfeature() {
    let src = include_str!("../../../examples/rust100/dyn_mut.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dynmut_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dynmut.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7960 13060 18160",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn for_chain_named_string_adapter_sprachfeature() {
    let src = include_str!("../../../examples/rust100/for_chain.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_forch_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("forch.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "585141220 636641320 688141425",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chain_terminals_count_sum_collect_sprachfeature() {
    let src = include_str!("../../../examples/rust100/chain_terminals.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cterm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cterm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "55798688 56303603 56808618",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chain_map_terminals_sprachfeature() {
    let src = include_str!("../../../examples/rust100/chain_map_terminals.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cmterm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cmterm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6178252 6284756 6391261",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn macro_hygiene_und_fragmente_sprachfeature() {
    let src = include_str!("../../../examples/rust100/macro_hygiene.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_hyg_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("hyg.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63838 5063943 10064048",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn named_tparam_bounds_validate_sprachfeature() {
    let src = include_str!("../../../examples/rust100/named_bound_validate.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_nbt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("nbt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-10002 13 10028",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chain_rev_sprachfeature() {
    let src = include_str!("../../../examples/rust100/chain_rev.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_crev_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("crev.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2851285 3355290 3860295",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chain_filter_count_sprachfeature() {
    let src = include_str!("../../../examples/rust100/chain_filter_count.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cfc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cfc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3431 3441 3331",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chain_enumerate_sprachfeature() {
    let src = include_str!("../../../examples/rust100/chain_enumerate.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cen_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cen.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "23365891 23766391 24266891",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chain_rev_terminals_sprachfeature() {
    let src = include_str!("../../../examples/rust100/chain_rev_terminals.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_crt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("crt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "5079048 5084053 5089069",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn macro_closure_parameter_hygiene_sprachfeature() {
    let src = include_str!("../../../examples/rust100/macro_closure_hygiene.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mch_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mch.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "21061045 36071075 51081105",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn macro_pattern_binding_hygiene_sprachfeature() {
    let src = include_str!("../../../examples/rust100/macro_pattern_hygiene.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mph_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mph.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1020030 6070840 11121350",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chain_rev_enumerate_sprachfeature() {
    let src = include_str!("../../../examples/rust100/chain_rev_enumerate.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cre_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cre.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "234210280 234210330 234210380",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chain_rev_filter_count_sprachfeature() {
    let src = include_str!("../../../examples/rust100/chain_rev_filter_count.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rfc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("rfc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "34131 34141 33231",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn filter_collect_und_rev_filter_collect_sprachfeature() {
    let src = include_str!("../../../examples/rust100/filter_collect.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fcl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fcl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "378239625 378277625 1083371629",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn bound_depth_check_und_named_generics_sprachfeature() {
    let src = include_str!("../../../examples/rust100/bound_depth.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_bd_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("bd.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-463786 31213 536213",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_eq_bound_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_eq_bound.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_veqb_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("veqb.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1 1 1",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_named_option_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_named_option_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vno_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vno.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "101 101 101",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn block_expr_init_sprachfeature() {
    let src = include_str!("../../../examples/rust100/block_expr.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_bex_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("bex.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-4330273 1230226 6790816",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn macro_semicolon_und_leere_statements_sprachfeature() {
    let src = include_str!("../../../examples/rust100/macro_semicolon.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_msemi_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("msemi.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-19293 30707 80706",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_enum_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_enum_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vee_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vee.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1 1 1",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_enum_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/option_enum_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_oee_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("oee.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "10001 10001 10001",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_string_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_string_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ese_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ese.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "100101 100101 100101",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_struct_containers_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_struct_containers_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vscc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vscc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1 1 1",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_struct_named_enum_fields_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_struct_named_enum_fields_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vsne_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vsne.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "100001 100001 100001",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_option_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_option_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_eop_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("eop.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "100101 100101 100101",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_option_str_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_option_str_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_eosp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("eosp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1010010102 1010010102 1010010102",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_vec_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_vec_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_evp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("evp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1100101001 1100101001 1100101001",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_option_enum_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_option_enum_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_oepe_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("oepe.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "101102 101102 101102",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_option_vec_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_option_vec_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ovpe_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ovpe.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "10101012 10101012 10101012",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_vec_named_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_vec_named_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_evnp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("evnp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "111 111 111",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_vec_enum_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_vec_enum_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_evep_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("evep.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "11111 11111 11111",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_vec_vec_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_vec_vec_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_evv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("evv.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "100100011 100100011 100100011",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_vec_tuple_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_vec_tuple_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_evt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("evt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "10100011 10100011 10100011",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn at_bind_wild_sprachfeature() {
    let src = include_str!("../../../examples/rust100/at_bind_wild.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_abw_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("abw.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-2795 205 5205",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_payload_lit_cmp_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_payload_lit_cmp.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_eplc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("eplc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1110001 1110001 1110001",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_next_last_sprachfeature() {
    let src = include_str!("../../../examples/rust100/iter_next_last.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_inl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("inl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7467 7370 7375",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_struct_field_layout_sprachfeature() {
    let src = include_str!("../../../examples/rust100/option_struct_field_layout.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_osfl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("osfl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7113 10113 15113",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_struct_field_binds_sprachfeature() {
    let src = include_str!("../../../examples/rust100/option_struct_field_binds.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_osfb_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("osfb.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-2007646 -3444 5007061",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_struct_field_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/option_struct_field_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_osfe_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("osfe.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-5)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "100100101 100100101 100100101",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_option_struct_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_option_struct_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_eospst_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("eosp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "10100000 10100000 10100000",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_struct_payload_vec_option_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_struct_payload_vec_option_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_espv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("espv.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "13634001 15140001 17650001",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn struct_in_struct_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/struct_in_struct_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sise_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sise.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1101001 1101004 1101009",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn macro_hygiene_rest_sprachfeature() {
    let src = include_str!("../../../examples/rust100/macro_hygiene_rest.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mhr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mhr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 34 39",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_payload_lit_lit_cmp_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_payload_lit_lit_cmp.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_epll_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("epll.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1101011001 1101011001 1101011001",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn struct_lit_in_condition_sprachfeature() {
    let src = include_str!("../../../examples/rust100/struct_lit_in_condition.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_slic_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("slic.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "101 10101 12101",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn call_pair_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/call_pair_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cpe_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cpe.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "11110001 11110001 11110001",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_box_payloads_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_box_payloads.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ebp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ebp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1101599748 1101602041 1101607546",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn box_deref_scrutinee_sprachfeature() {
    let src = include_str!("../../../examples/rust100/box_deref_scrutinee.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_bds_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("bds.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-16039 13000 63065",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_vec_box_payloads_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_vec_box_payloads.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_evb_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("evb.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "10142267 10132273 10132283",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn ref_patterns_sprachfeature() {
    let src = include_str!("../../../examples/rust100/ref_patterns.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rfp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("rfp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32833 22025 121522633",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn struct_field_init_call_sprachfeature() {
    let src = include_str!("../../../examples/rust100/struct_field_init_call.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sfic_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sfic.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1318656 1220542 1230562",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn slice_patterns_sprachfeature() {
    let src = include_str!("../../../examples/rust100/slice_patterns.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_slp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("slp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "397979186 320221336 375826961",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn nested_field_chains_sprachfeature() {
    let src = include_str!("../../../examples/rust100/nested_field_chains.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_nfc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("nfc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32986501 22205649 22756269",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn slice_match_arms_sprachfeature() {
    let src = include_str!("../../../examples/rust100/slice_match_arms.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sma_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sma.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8397995 10320223 15375793",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_elem_field_chains_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_elem_field_chains.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vefc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vefc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-7396021 -2973579 8082540",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn field_vec_elem_chains_sprachfeature() {
    let src = include_str!("../../../examples/rust100/field_vec_elem_chains.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fvec_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fvec.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "24129999 66352221 171907776",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn elem_string_vec_subfields_sprachfeature() {
    let src = include_str!("../../../examples/rust100/elem_string_vec_subfields.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_esv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("esv.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "369243813 311233016 416233526",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn slice_rest_bindings_sprachfeature() {
    let src = include_str!("../../../examples/rust100/slice_rest_bindings.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_srb_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("srb.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-1277707378 -1053685132 -493629517",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chain_writes_sprachfeature() {
    let src = include_str!("../../../examples/rust100/chain_writes.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cwr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cwr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "230487347 430509361 930564421",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn field_vec_element_writes_sprachfeature() {
    let src = include_str!("../../../examples/rust100/field_vec_element_writes.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fvew_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fvew.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "5321346 7321538 12322043",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn box_vec_payloads_sprachfeature() {
    let src = include_str!("../../../examples/rust100/box_vec_payloads.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_bvp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("bvp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32141949 22132309 22132909",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn box_vec_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/box_vec_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_bvq_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("bvq.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1111111111 1111111111 1111111111",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn box_nested_payloads_sprachfeature() {
    let src = include_str!("../../../examples/rust100/box_nested_payloads.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_bnp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("bnp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1148823456 1171022378 1226522433",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn cow_slice_sprachfeature() {
    let src = include_str!("../../../examples/rust100/cow_slice.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cws_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cws.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-29706813 32313406 187363956",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn assoc_consts_sprachfeature() {
    let src = include_str!("../../../examples/rust100/assoc_consts.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_acs_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("acs.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "131071 131071 131071",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_fn_sprachfeature() {
    let src = include_str!("../../../examples/rust100/const_fn.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cfn_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cfn.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "906010 3130010 8690510",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_eval_calls_sprachfeature() {
    let src = include_str!("../../../examples/rust100/const_eval_calls.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cec_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cec.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1547 1549 1554",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_eval_control_sprachfeature() {
    let src = include_str!("../../../examples/rust100/const_eval_control.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cectl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cectl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2025 2027 2032",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_eval_loops_sprachfeature() {
    let src = include_str!("../../../examples/rust100/const_eval_loops.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cel_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cel.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1082458 1082460 1082465",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_eval_loop_ctl_sprachfeature() {
    let src = include_str!("../../../examples/rust100/const_eval_loop_ctl.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_celc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("celc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "850998 851000 851005",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_eval_match_sprachfeature() {
    let src = include_str!("../../../examples/rust100/const_eval_match.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cem_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cem.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1230132 1230134 1230139",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_eval_guards_sprachfeature() {
    let src = include_str!("../../../examples/rust100/const_eval_guards.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ceg_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ceg.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "133100789 133100791 133100796",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn format_int_base_alt_sprachfeature() {
    let src = include_str!("../../../examples/rust100/format_int_base_alt.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fba_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fba.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "703 703 703",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn cfg_fields_stmts_sprachfeature() {
    let src = include_str!("../../../examples/rust100/cfg_fields_stmts.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cfs_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cfs.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-17 16 71",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn cfg_all_any_methods_sprachfeature() {
    let src = include_str!("../../../examples/rust100/cfg_all_any_methods.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cam_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cam.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "10 15 26",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_eval_enums_sprachfeature() {
    let src = include_str!("../../../examples/rust100/const_eval_enums.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cee_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cee.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2111333 2111335 2111340",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn numeric_methods_sprachfeature() {
    let src = include_str!("../../../examples/rust100/numeric_methods.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_num_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("num.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-7)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "638392 3013 537821",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn macro_fragments_sprachfeature() {
    let src = include_str!("../../../examples/rust100/macro_fragments.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-2)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "18 24 39",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_math_sprachfeature() {
    let src = include_str!("../../../examples/rust100/float_math.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-7)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32566 32767 32870",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn from_char_sort_sprachfeature() {
    let src = include_str!("../../../examples/rust100/from_char_sort.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fcs_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fcs.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-7)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "5377 3655 175",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn map_get_mut_sprachfeature() {
    let src = include_str!("../../../examples/rust100/map_get_mut.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mgm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mgm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "120510 120422 120442",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn cfg_match_arms_sprachfeature() {
    let src = include_str!("../../../examples/rust100/cfg_match_arms.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cma_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cma.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_take_string_pop_sprachfeature() {
    let src = include_str!("../../../examples/rust100/option_take_string_pop.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ots_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ots.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "103683709 -381019288 -331014283",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn try_from_sprachfeature() {
    let src = include_str!("../../../examples/rust100/try_from.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_tf2_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("tf2.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run2.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-33288331 10000 55511749",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn macro_repetition_plus_sprachfeature() {
    let src = include_str!("../../../examples/rust100/macro_repetition_plus.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mrp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mrp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-954 2076 7126",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn cow_params_sprachfeature() {
    let src = include_str!("../../../examples/rust100/cow_params.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cwp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cwp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "370505 300828 351383",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn concat_stringify_sprachfeature() {
    let src = include_str!("../../../examples/rust100/concat_stringify.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cs_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cs.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "131071 131071 131071",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn macro_item_position_sprachfeature() {
    let src = include_str!("../../../examples/rust100/macro_item_position.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mip_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mip.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-41133 21867 126867",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_signum_clamp_sprachfeature() {
    let src = include_str!("../../../examples/rust100/float_signum_clamp.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fsc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fsc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-50850 -19850 -26640",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn include_macros_sprachfeature() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("rust100");
    let txt = std::fs::read(root.join("data/inc_text.txt")).expect("inc_text");
    let bin = std::fs::read(root.join("data/inc_bin.bin")).expect("inc_bin");
    let mut datas: Vec<u8> = Vec::new();
    let mut offs: Vec<u32> = Vec::new();
    let mut lens: Vec<u32> = Vec::new();
    offs.push(datas.len() as u32);
    lens.push(txt.len() as u32);
    for b in txt.iter() {
        datas.push(*b);
    }
    offs.push(datas.len() as u32);
    lens.push(bin.len() as u32);
    for b in bin.iter() {
        datas.push(*b);
    }
    let incs = compiler::IncFiles {
        names: vec![
            String::from("data/inc_text.txt"),
            String::from("data/inc_bin.bin"),
        ],
        datas,
        offs,
        lens,
    };
    let src0 = include_str!("../../../examples/rust100/include_macros.rs");
    let src = compiler::expand_includes(src0, "", &incs, "reg").expect("include");
    let wasm = compiler::compile(&src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_inc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("inc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6031 6031 6031",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn include_code_sprachfeature() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("rust100");
    let code = std::fs::read(root.join("data/inc_code.rs")).expect("inc_code");
    let expr = std::fs::read(root.join("data/inc_expr.rs")).expect("inc_expr");
    let mut names: Vec<String> = Vec::new();
    let mut datas: Vec<u8> = Vec::new();
    let mut offs: Vec<u32> = Vec::new();
    let mut lens: Vec<u32> = Vec::new();
    for (nm, bytes) in [
        (String::from("data/inc_code.rs"), code),
        (String::from("data/inc_expr.rs"), expr),
    ] {
        names.push(nm);
        offs.push(datas.len() as u32);
        lens.push(bytes.len() as u32);
        for b in bytes.iter() {
            datas.push(*b);
        }
    }
    let incs = compiler::IncFiles {
        names,
        datas,
        offs,
        lens,
    };
    let src0 = include_str!("../../../examples/rust100/include_code.rs");
    let src = compiler::expand_includes(src0, "", &incs, "reg").expect("include");
    let wasm = compiler::compile(&src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_incc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("incc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-44 271 796",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn const_eval_match_outer_sprachfeature() {
    let src = include_str!("../../../examples/rust100/const_eval_match_outer.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ceo_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ceo.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "520276879 520276879 520276879",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn static_mut_sprachfeature() {
    let src = include_str!("../../../examples/rust100/static_mut.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5)+' '+e.run(-3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "11157 16157 8157",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn include_concat_path_sprachfeature() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("examples")
        .join("rust100");
    let files = [
        ("data/inc_code.rs", "data/inc_code.rs"),
        ("data/inc_text.txt", "data/inc_text.txt"),
        ("data/inc_bin.bin", "data/inc_bin.bin"),
    ];
    let mut names: Vec<String> = Vec::new();
    let mut datas: Vec<u8> = Vec::new();
    let mut offs: Vec<u32> = Vec::new();
    let mut lens: Vec<u32> = Vec::new();
    for (nm, rel) in files.iter() {
        let bytes = std::fs::read(root.join(rel)).expect("fixture");
        names.push(String::from(*nm));
        offs.push(datas.len() as u32);
        lens.push(bytes.len() as u32);
        for b in bytes.iter() {
            datas.push(*b);
        }
    }
    let incs = compiler::IncFiles {
        names,
        datas,
        offs,
        lens,
    };
    let src0 = include_str!("../../../examples/rust100/include_concat_path.rs");
    let src = compiler::expand_includes(src0, "", &incs, "reg").expect("include");
    let wasm = compiler::compile(&src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_icp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("icp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "701105 704105 709105",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_edges_sprachfeature() {
    let src = include_str!("../../../examples/rust100/float_edges.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fe_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fe.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 63 63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_clamp_nan_grenzen_trappt() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let nan: f64 = 0.0 / 0.0;
    let v: f64 = (n as f64).clamp(nan, 1.0);
    v as i32
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fcnt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fcnt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{try{r.instance.exports.run(2);\
                  console.log('NO-TRAP');}catch(e){console.log('TRAP');}});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "TRAP",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn powf_sprachfeature() {
    let src = include_str!("../../../examples/rust100/powf.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_powf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("powf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn powf_grenzen_trappen() {
    let cases: [(&str, &str); 2] = [
        (
            "halb",
            r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let two: f64 = 2.0;
    let v: f64 = two.powf(0.5);
    v as i32 + n
}
"#,
        ),
        (
            "gross",
            r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let two: f64 = 2.0;
    let v: f64 = two.powf(65.0);
    v as i32 + n
}
"#,
        ),
    ];
    for (label, src) in cases.iter() {
        let wasm = compiler::compile(src).expect("compilen");
        let dir = std::env::temp_dir().join(format!(
            "wasmrustwasm_powfg_{}_{}",
            label,
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("tmp");
        let wp = dir.join("p.wasm");
        std::fs::write(&wp, &wasm).expect("write wasm");
        let js = dir.join("run.cjs");
        let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                      WebAssembly.instantiate(b,{}).then(r=>{try{r.instance.exports.run(1);\
                      console.log('NO-TRAP');}catch(e){console.log('TRAP');}});";
        std::fs::write(&js, script).expect("write js");
        let out = std::process::Command::new("node")
            .arg(js.to_str().unwrap())
            .arg(wp.to_str().unwrap())
            .output()
            .expect("node");
        assert_eq!(
            String::from_utf8_lossy(&out.stdout).trim(),
            "TRAP",
            "fall {label}, stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
}

#[test]
fn string_consts_sprachfeature() {
    let src = include_str!("../../../examples/rust100/string_consts.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn inline_modules_sprachfeature() {
    let src = include_str!("../../../examples/rust100/inline_modules.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_im_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("im.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "19 25 35",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn inline_mod_cfg_test_gedroppt() {
    let src = r#"#[cfg(test)]
mod tests_util {
    pub fn hidden() -> i32 {
        99
    }
}

#[cfg(not(test))]
mod live {
    pub fn f(x: i32) -> i32 {
        x + 1
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    live::f(n) + 2
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_imcfg_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("imcfg.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "0 3 8",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn cbrt_sprachfeature() {
    let src = include_str!("../../../examples/rust100/cbrt.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cb_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cb.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "26383 26383 26383",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn cbrt_nicht_roundtrip_trappt() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let tiny: f64 = 1.0e-6;
    let v: f64 = tiny.cbrt();
    v as i32 + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cbt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cbt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{try{r.instance.exports.run(0);\
                  console.log('NO-TRAP');}catch(e){console.log('TRAP');}});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "TRAP",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_move_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_move.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2 4 9",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn formatter_pad_sprachfeature() {
    let src = include_str!("../../../examples/rust100/formatter_pad.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fpad_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fpad.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "124 127 132",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn mem_swap_sprachfeature() {
    let src = include_str!("../../../examples/rust100/mem_swap.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_msw_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("msw.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "510997 511000 511005",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn mem_take_sprachfeature() {
    let src = include_str!("../../../examples/rust100/mem_take.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mtk_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mtk.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "126997 127000 127005",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn maybe_uninit_sprachfeature() {
    let src = include_str!("../../../examples/rust100/maybe_uninit.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mu_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mu.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1 16 141",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_bits_sprachfeature() {
    let src = include_str!("../../../examples/rust100/float_bits.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fbits_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fbits.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn mul_add_sprachfeature() {
    let src = include_str!("../../../examples/rust100/mul_add.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_madd_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("madd.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 63 63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn inner_attributes_sprachfeature() {
    let src = include_str!("../../../examples/rust100/inner_attributes.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_iattr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("iattr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2 5 10",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn inner_attribute_no_std_ignoriert() {
    let src = "#![no_std]\n\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    n + 2\n}
";
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_inostd_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("inostd.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);WebAssembly.instantiate(b,{}).then(r=>{console.log(r.instance.exports.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn extern_crate_sprachfeature() {
    let src = include_str!("../../../examples/rust100/extern_crate.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ec_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ec.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "0 3 8",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn display_precision_sprachfeature() {
    let src = include_str!("../../../examples/rust100/display_precision.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dprec_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dprec.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8191 8191 8191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn integer_bits_sprachfeature() {
    let src = include_str!("../../../examples/rust100/integer_bits.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ibits_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ibits.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn rotate_bits_sprachfeature() {
    let src = include_str!("../../../examples/rust100/rotate_bits.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rotb_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("rotb.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn saturating_sprachfeature() {
    let src = include_str!("../../../examples/rust100/saturating.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sat_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sat.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "67108863 67108863 67108863",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn unsigned_abs_min_trappt() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let min: i32 = -2147483647 - 1;
    let a: u32 = min.unsigned_abs();
    a as i32 + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_uabs_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("uabs.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{try{r.instance.exports.run(0);\
                  console.log('NO-TRAP');}catch(e){console.log('TRAP');}});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "TRAP",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn checked_add_sub_sprachfeature() {
    let src = include_str!("../../../examples/rust100/checked.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_chk_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("chk.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(-3)+' '+e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1073740770 1073740770 1073740770",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn collections_range_roundup_sprachfeature() {
    let src = include_str!("../../../examples/rust100/collections_range_roundup.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rng_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("rng.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "16777215 16777215",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn btreemap_range_nur_btree() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    m.insert(String::from("a"), n);
    let mut s: i32 = 0;
    for (k, v) in m.range(String::from("a")..String::from("z")) {
        s += v;
    }
    s
}
"#;
    let e = compiler::compile(src).expect_err("range auf HashMap muss abgelehnt werden");
    assert!(
        e.msg.contains("range ist nur für BTreeMap"),
        "meldung: {}",
        e.msg
    );
}

#[test]
fn assoc_impl_consts_sprachfeature() {
    let src = include_str!("../../../examples/rust100/impl_assoc_consts.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ac_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ac.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "12 12",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iterator_next_sprachfeature() {
    let src = include_str!("../../../examples/rust100/iterator_next.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_iter_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("iter.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "61 61",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn impl_trait_ret_sprachfeature() {
    let src = include_str!("../../../examples/rust100/impl_trait_ret.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_itp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("itp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3 3",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn derefmut_operator_sprachfeature() {
    let src = include_str!("../../../examples/rust100/derefmut_operator.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_drm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("drm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "24 24",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn deref_operator_sprachfeature() {
    let src = include_str!("../../../examples/rust100/deref_operator.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_drf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("drf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "19 19",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn indexmut_operator_sprachfeature() {
    let src = include_str!("../../../examples/rust100/indexmut_operator.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_idxm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("idxm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "45 45",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn index_operator_sprachfeature() {
    let src = include_str!("../../../examples/rust100/index_operator.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_idx_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("idx.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "70 70",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn indexmut_ohne_mut_lehnt_ab() {
    let src = r#"use std::ops::IndexMut;

struct G {
    data: Vec<i32>,
}

impl IndexMut<usize> for G {
    fn index_mut(&mut self, i: usize) -> &mut i32 {
        &mut self.data[i]
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let g = G { data: Vec::new() };
    g[0] = n;
    0
}
"#;
    let e = compiler::compile(src).expect_err("indexmut ohne mut muss abgelehnt werden");
    assert!(
        e.msg.contains("nicht mutable"),
        "meldung: {}",
        e.msg
    );
}

#[test]
fn error_source_chain_sprachfeature() {
    let src = include_str!("../../../examples/rust100/error_source_chain.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_err_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("err.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3 3",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn getmut_kontrollfluss_erlaubt() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(n);
    if let Some(x) = v.get_mut(0) {
        if *x > 0 {
            *x = 1;
        }
    }
    v[0]
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_gmc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("gmc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(5)+' '+e.run(0)+' '+e.run(-3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1 0 -3",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vfs_recursive_dir_ops() {
    let src = include_str!("../../../examples/t3/vfs_recursive.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vfsrec_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vfsrec.wasm");
    std::fs::write(&wp, &wasm).expect("wasm schreiben");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0));});";
    std::fs::write(&js, script).expect("js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "15",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn format_precision_roundup_sprachfeature() {
    let src = include_str!("../../../examples/rust100/format_precision_roundup.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fp15_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fp15.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vfs_normalize_dir() {
    let src = include_str!("../../../examples/t3/vfs_normalize.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vfsnorm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vfsnorm.wasm");
    std::fs::write(&wp, &wasm).expect("wasm schreiben");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0));});";
    std::fs::write(&js, script).expect("js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn format_exp_precision_roundup_sprachfeature() {
    let src = include_str!("../../../examples/rust100/format_exp_precision_roundup.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fexp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fexp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn format_exp_large_magnitude_sprachfeature() {
    let src = include_str!("../../../examples/rust100/format_exp_large_magnitude.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fbig_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fbig.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "16383 16383",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn format_large_shortest_sprachfeature() {
    let src = include_str!("../../../examples/rust100/format_large_shortest.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fsh_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fsh.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn format_decimal_large_magnitude_sprachfeature() {
    let src = include_str!("../../../examples/rust100/format_decimal_large_magnitude.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fdl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fdl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_lines_iter_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_lines_iter.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_lines_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("lines.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "383 383",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_lines_count_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_lines_count.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_lcnt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("lcnt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_lines_collect_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_lines_collect.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_lcol_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("lcol.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_lines_adapters_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_lines_adapters.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_lad_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("lad.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_lines_filter_count_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_lines_filter_count.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_lfc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("lfc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_lines_filter_collect_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_lines_filter_collect.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_lfc2_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("lfc2.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn mem_size_align_sprachfeature() {
    let src = include_str!("../../../examples/rust100/mem_size_align.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_msa_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("msa.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_lines_filter_anyall_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_lines_filter_anyall.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_lfa_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("lfa.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_windows_chunks_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_windows_chunks.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_wc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("wc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_windows_chunks_terminals_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_windows_chunks_terminals.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_wct_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("wct.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_resize_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_resize.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_split_terminator_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_split_terminator.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_st_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("st.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_split_terminator_count_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_split_terminator_count.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_stc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("stc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_split_collect_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_split_collect.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_scl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("scl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_lines_position_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_lines_position.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_lpos_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("lpos.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4095 4095",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_lines_map_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_lines_map.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_lmap_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("lmap.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4095 4095",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_split_map_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_split_map.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_smap_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("smap.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8191 8191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn filter_map_sum_collect_sprachfeature() {
    let src = include_str!("../../../examples/rust100/filter_map_sum_collect.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fmsc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fmsc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8191 8191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_filter_map_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_filter_map.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sfmap_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sfmap.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32767 32767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_from_utf8_sprachfeature() {
    let src = include_str!("../../../examples/rust100/string_from_utf8.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_utf8_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("utf8.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_from_utf8_lossy_sprachfeature() {
    let src = include_str!("../../../examples/rust100/string_from_utf8_lossy.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_lossy_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("lossy.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8191 8191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_from_utf8_error_sprachfeature() {
    let src = include_str!("../../../examples/rust100/string_from_utf8_error.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_u8e_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("u8e.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8191 8191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_trait_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_trait.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_drop_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("drop.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4095 4095",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn mem_forget_manuallydrop_sprachfeature() {
    let src = include_str!("../../../examples/rust100/mem_forget_manuallydrop.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mfm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mfm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn move_tracking_sprachfeature() {
    let src = include_str!("../../../examples/rust100/move_tracking.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mvt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mvt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn move_tracking_use_after_move_lehnt_ab() {
    let src = "struct R { v: i32 }
#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let a: R = R { v: 1 };\n    let b: R = a;\n    let c: R = a;\n    b.v + c.v + n * 0\n}
";
    let e = compiler::compile(src).expect_err("struct-reuse muss abgelehnt werden");
    assert!(
        e.msg.contains("verwendung nach move"),
        "msg: {}",
        e.msg
    );
    let src2 = "static mut N: i32 = 0;\nenum K { A, B }
impl Drop for K {\n    fn drop(&mut self) {\n        unsafe { N = N + 1; }
    }
}
#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let e1: K = K::A;\n    let e2: K = e1;\n    let e3: K = e1;\n    drop(e2);\n    drop(e3);\n    n\n}
";
    let e2 = compiler::compile(src2).expect_err("Drop-enum-reuse muss abgelehnt werden");
    assert!(
        e2.msg.contains("verwendung nach move"),
        "msg: {}",
        e2.msg
    );
    let src3 = "enum E { S(String), N }
#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    let e1: E = E::S(String::from(\"x\"));\n    let e2: E = e1;\n    let e3: E = e1;\n    let mut r: i32 = 0;\n    match e2 { E::S(t) => { r += t.len() as i32; } E::N => {} }
    match e3 { E::S(_) => {} E::N => {} }
    r + n * 0\n}
";
    let e3 = compiler::compile(src3).expect_err("String-enum-reuse muss abgelehnt werden");
    assert!(
        e3.msg.contains("verwendung nach move"),
        "msg: {}",
        e3.msg
    );
}

#[test]
fn auto_drop_scope_sprachfeature() {
    let src = include_str!("../../../examples/rust100/auto_drop_scope.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ads_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ads.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c10_callee_arg_drops_reverse_sprachfeature() {
    let src = "static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D {\n    fn drop(&mut self) {\n        unsafe { ORDER = ORDER * 10 + self.id; }
    }
}
fn consume(_a: D, _b: D, _c: D) {}
#[no_mangle]\npub extern \"C\" fn order() -> i32 { unsafe { ORDER } }
#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    unsafe { ORDER = 0; }\n    consume(D { id: 1 }, D { id: 2 }, D { id: 3 });\n    let r: i32 = unsafe { ORDER };\n    r + n * 0\n}
";
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cad_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cad.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.order());});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "321 321",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c10_tail_value_before_drop_sprachfeature() {
    let src = "static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D {\n    fn drop(&mut self) {\n        unsafe { ORDER = ORDER * 10 + self.id; }
    }
}
#[no_mangle]\npub extern \"C\" fn order() -> i32 { unsafe { ORDER } }
#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    unsafe { ORDER = 0; }\n    let _d = D { id: 1 };\n    unsafe { ORDER }
}
";
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ctv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ctv.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.order());});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "0 1",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c10_move_vec_in_callee_drop_sprachfeature() {
    let src = "static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D {\n    fn drop(&mut self) {\n        unsafe { ORDER = ORDER * 10 + self.id; }
    }
}
fn consume(v: Vec<D>) -> i32 { v.len() as i32 }
#[no_mangle]\npub extern \"C\" fn order() -> i32 { unsafe { ORDER } }
#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    unsafe { ORDER = 0; }\n    let v: Vec<D> = vec![D { id: 1 }, D { id: 2 }, D { id: 3 }];\n    let k = consume(v);\n    let r: i32 = unsafe { ORDER };\n    k + r + n * 0\n}
";
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cmv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cmv.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.order());});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "126 123",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c10_param_move_chain_sprachfeature() {
    let src = "static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D {\n    fn drop(&mut self) {\n        unsafe { ORDER = ORDER * 10 + self.id; }
    }
}
fn pass(d: D) -> D { d }
fn sink(_d: D) -> i32 { 7 }
fn chain(d: D) -> i32 { sink(d) }
#[no_mangle]\npub extern \"C\" fn order() -> i32 { unsafe { ORDER } }
#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    unsafe { ORDER = 0; }\n    let x = pass(D { id: 1 });\n    let a: i32 = unsafe { ORDER };\n    let k = chain(D { id: 2 });\n    let b: i32 = unsafe { ORDER };\n    x.id + a + b + k + n * 0\n}
";
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cpc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cpc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.order());});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "10 21",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn auto_drop_early_return_wert_sprachfeature() {
    let src = "static mut N: i32 = 0;\nstruct R { v: i32 }
impl Drop for R {\n    fn drop(&mut self) {\n        unsafe { N = N + self.v; }
    }
}
fn side() -> i32 {\n    let z: i32 = 7;\n    z\n}
#[no_mangle]\npub extern \"C\" fn bad(n: i32) -> i32 {\n    let a: R = R { v: 1 };\n    if n > 0 { return a.v; }
    0\n}
#[no_mangle]\npub extern \"C\" fn bad2(n: i32) -> i32 {\n    let a: R = R { v: 1 };\n    if n > 0 { return side(); }
    0\n}
#[no_mangle]\npub extern \"C\" fn order() -> i32 { unsafe { N } }
";
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ader_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ader.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.bad(0)+' '+e.bad(5)+' '+e.bad2(0)+' '+e.bad2(5)+' '+e.order());});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "0 1 0 7 4",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn utf8_valid_up_to_sprachfeature() {
    let src = include_str!("../../../examples/rust100/utf8_valid_up_to.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vup_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vup.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn utf8_error_len_sprachfeature() {
    let src = include_str!("../../../examples/rust100/utf8_error_len.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_elen_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("elen.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3071 3071",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn auto_drop_tail_sprachfeature() {
    let src = include_str!("../../../examples/rust100/auto_drop_tail.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_adt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("adt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn auto_drop_tail_wert_sprachfeature() {
    let src = "static mut N: i32 = 0;\nstruct R { v: i32 }
impl Drop for R {\n    fn drop(&mut self) {\n        unsafe { N = N + self.v; }
    }
}
fn side() -> i32 {\n    let z: i32 = 4;\n    z\n}
#[no_mangle]\npub extern \"C\" fn bad(n: i32) -> i32 {\n    let a: R = R { v: 3 };\n    a.v + n * 0\n}
#[no_mangle]\npub extern \"C\" fn bad2(n: i32) -> i32 {\n    let a: R = R { v: 3 };\n    side() + n * 0\n}
#[no_mangle]\npub extern \"C\" fn order() -> i32 { unsafe { N } }
";
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_adtw_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("adtw.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.bad(0)+' '+e.bad(5)+' '+e.bad2(0)+' '+e.bad2(5)+' '+e.order());});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3 3 4 4 12",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_flags_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_flags.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dfl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dfl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "16383 16383",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn auto_drop_early_sprachfeature() {
    let src = include_str!("../../../examples/rust100/auto_drop_early.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ade_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ade.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "16383 16383",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_field_glue_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_field_glue.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dfg_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dfg.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_enum_payload_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_enum_payload.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dep_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dep.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_vec_elements_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_vec_elements.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dve_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dve.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_vec_mutations_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_vec_mutations.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dvm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dvm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_bind_option_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_bind_option.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbo_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dbo.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_bind_option_rueckgabe_sprachfeature() {
    let src = "struct Inner { v: i32 }
impl Drop for Inner {\n    fn drop(&mut self) {}
}
fn mk() -> Option<Inner> { Some(Inner { v: 3 }) }
#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    if let Some(x) = mk() { return x.v; }
    n\n}
";
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbor_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dbor.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3 3",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_bind_match_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_bind_match.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dbm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_bind_value_match_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_bind_value_match.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbvm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dbvm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_bind_value_match_rueckgabe_sprachfeature() {
    let src = "struct Inner { v: i32 }
impl Drop for Inner {\n    fn drop(&mut self) {}
}
fn vm() -> i32 {\n    let o: Option<Inner> = Some(Inner { v: 3 });\n    match o { Some(x) => x.v, None => 0 }
}
#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 {\n    vm() + n * 0\n}
";
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbvr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dbvr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3 3",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_bind_partial_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_bind_partial.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dbp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dbp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_field_match_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_field_match.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dfm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dfm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "262143 262143",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_vec_payload_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_vec_payload.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dvp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dvp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_move_diag_ok_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_move_diag_ok.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dmdok_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dmdok.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_pop_remove_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_pop_remove.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dpr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dpr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_pop_discard_sprachfeature() {
    let src = include_str!("../../../examples/rust100/drop_pop_discard.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dpd_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dpd.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_insert_retain_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_insert_retain.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sir_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sir.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "16383 16383",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_split_off_trim_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_split_off_trim.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sot_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sot.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_split_whitespace_collect_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_split_whitespace_collect.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_swc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("swc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_split_whitespace_iter_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_split_whitespace_iter.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_swi_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("swi.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_split_whitespace_filter_count_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_split_whitespace_filter_count.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_swf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("swf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "131071 131071",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_split_whitespace_filter_collect_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_split_whitespace_filter_collect.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_swfc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("swfc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "262143 262143",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_rsplitn_filter_anyall_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_rsplitn_filter_anyall.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_srfa_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("srfa.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "131071 131071",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_split_whitespace_map_sum_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_split_whitespace_map_sum.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_swms_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("swms.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32767 32767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_split_whitespace_filter_map_sum_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_split_whitespace_filter_map_sum.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_swfms_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("swfms.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32767 32767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_split_off_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_split_off.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vso_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vso.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_split_off_named_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_split_off_named.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vson_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vson.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "16383 16383",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn map_iter_next_last_sprachfeature() {
    let src = include_str!("../../../examples/rust100/map_iter_next_last.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_minl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("minl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "131071 131071",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn set_iter_next_last_sprachfeature() {
    let src = include_str!("../../../examples/rust100/set_iter_next_last.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sinl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sinl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn map_keys_values_next_last_sprachfeature() {
    let src = include_str!("../../../examples/rust100/map_keys_values_next_last.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mkvn_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mkvn.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_rsplit_once_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_rsplit_once.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rso_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("rso.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_rsplitn_collect_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_rsplitn_collect.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rnc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("rnc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_rsplitn_iter_sprachfeature() {
    let src = include_str!("../../../examples/rust100/strings_rsplitn_iter.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rni_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("rni.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "229375 229375",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn cfg_predicates_sprachfeature() {
    let src = include_str!("../../../examples/rust100/cfg_predicates.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cfgp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cfgp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn cfg_profile_sprachfeature() {
    let src = include_str!("../../../examples/rust100/cfg_profile.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cfgprof_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cfgprof.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7 7",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn format_float_mid_range_sprachfeature() {
    let src = include_str!("../../../examples/rust100/format_float_mid_range.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ffmr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ffmr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_named_first_last_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_named_first_last.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vnfl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vnfl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8191 8191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_named_get_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_named_get.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vng_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vng.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_named_get_map_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_named_get_map.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vngm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vngm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_named_find_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_named_find.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vnf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vnf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn matches_payload_lit_sprachfeature() {
    let src = include_str!("../../../examples/rust100/matches_payload_lit.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mpl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mpl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_scalar_find_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_scalar_find.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vsf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vsf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_named_get_mut_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_named_get_mut.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vngmut_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vngmut.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_scalar_get_mut_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_scalar_get_mut.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vsgm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vsgm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_field_get_mut_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_field_get_mut.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vfgm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vfgm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_literal_long_decimals_sprachfeature() {
    let src = include_str!("../../../examples/rust100/float_literal_long_decimals.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_flld_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("flld.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "16383 16383",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn lint_attributes_sprachfeature() {
    let src = include_str!("../../../examples/rust100/lint_attributes.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_lintattr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("lintattr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn macro_rules_literal_patterns_sprachfeature() {
    let src = include_str!("../../../examples/rust100/macro_rules_literal_patterns.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mrlp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mrlp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8191 8191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_nested_payload_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_nested_payload_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_eneq_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("eneq.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "65535 65535",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_nested_payload_var_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/enum_nested_payload_var_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_enev_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("enev.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "16383 16383",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_named_eq_nested_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_named_eq_nested.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vneq_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vneq.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "131071 131071",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_struct_enum_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_struct_enum_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vsee_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vsee.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_vec_eq_nested_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_vec_eq_nested.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vven_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vven.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "16383 16383",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_struct_in_struct_eq_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_struct_in_struct_eq.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vsise_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vsise.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\n                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\n                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32767 32767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_while_count_sprachfeature() {
    let src = include_str!("../../../examples/rust100/iter_while_count.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_iwc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("iwc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3232767 3232767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn cfg_attr_params_variants_sprachfeature() {
    let src = include_str!("../../../examples/rust100/cfg_attr_params_variants.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_capv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("capv.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "55 55",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_count_adapters_sprachfeature() {
    let src = include_str!("../../../examples/rust100/iter_count_adapters.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ica_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ica.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "361071 361071",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn struct_box_fields_sprachfeature() {
    let src = include_str!("../../../examples/rust100/struct_box_fields.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sbf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sbf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4095 4095",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn char_patterns_sprachfeature() {
    let src = include_str!("../../../examples/rust100/char_patterns.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cpat_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("cpat.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32767 32767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_rposition_sprachfeature() {
    let src = include_str!("../../../examples/rust100/iter_rposition.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_irp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("irp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32767 32767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn macro_rules_literal_repetition_sprachfeature() {
    let src = include_str!("../../../examples/rust100/macro_rules_literal_repetition.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mrlr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mrlr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn matches_nested_wildcard_sprachfeature() {
    let src = include_str!("../../../examples/rust100/matches_nested_wildcard.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_mnw_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mnw.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_filter_minmax_sprachfeature() {
    let src = include_str!("../../../examples/rust100/iter_filter_minmax.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ifm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ifm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_filter_sprachfeature() {
    let src = include_str!("../../../examples/rust100/option_filter.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_of_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("of.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_push_veclit_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_push_veclit.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vpv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vpv.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "15 15",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
#[test]
fn index_len_isempty_sprachfeature() {
    let src = include_str!("../../../examples/rust100/index_len.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_il_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("il.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1534537 1534537",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_index2_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_index2.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vi2_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vi2.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "324079197 324079197",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_store2_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_store2.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vs2_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vs2.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "324239931 324239931",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_filter_position_sprachfeature() {
    let src = include_str!("../../../examples/rust100/iter_filter_position.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ifp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ifp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8063 8063",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_index_len_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_index_len.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vil_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vil.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3131327 3131327",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn lines_filter_position_sprachfeature() {
    let src = include_str!("../../../examples/rust100/lines_filter_position.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_lfp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("lfp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_filter_anyall_sprachfeature() {
    let src = include_str!("../../../examples/rust100/iter_filter_anyall.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ifa_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ifa.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32759 32759",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_filter_find_sprachfeature() {
    let src = include_str!("../../../examples/rust100/iter_filter_find.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_iff_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("iff.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1492023 1492023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_filter_last_sum_sprachfeature() {
    let src = include_str!("../../../examples/rust100/iter_filter_last_sum.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ifls_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ifls.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2018473170 2018473170",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn write_append_sprachfeature() {
    let src = include_str!("../../../examples/rust100/write_append.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_wapp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("wapp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "314121 314121",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn set_remove_bool_sprachfeature() {
    let src = include_str!("../../../examples/rust100/set_remove_bool.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_srbbool_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("srb.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn int_mod_trap_trappt() {
    let src = include_str!("../../../examples/rust100/int_mod_trap.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_imod_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("imod.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  const one=(x)=>{try{return String(e.run(x));}catch(err){return 'TRAP';}};\
                  console.log(one(7)+' '+one(8)+' '+one(9)+' '+one(42));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "TRAP TRAP TRAP 21",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn question_option_var_sprachfeature() {
    let src = include_str!("../../../examples/rust100/question_option_var.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_qov_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("qov.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "10466 10475",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn refcell_writeback_sprachfeature() {
    let src = include_str!("../../../examples/rust100/refcell_writeback.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rfwb_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("rfwb.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32 32",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_param_nested_sprachfeature() {
    let src = include_str!("../../../examples/rust100/vec_param_nested.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vpn_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vpn.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(3));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "22009 28009",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn result_local_methods_sprachfeature() {
    let src = include_str!("../../../examples/rust100/result_local_methods.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rlm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("rlm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  const xs=[0,3,7,42,-4];const out=[];\
                  for(const n of xs){try{out.push(e.run(n));}catch(_){out.push('trap');}}\
                  console.log(out.join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6 18 35 174 0",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn result_annotation_match_sprachfeature() {
    let src = include_str!("../../../examples/rust100/result_annotation_match.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ram_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ram.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  const xs=[0,3,7,42,-4];const out=[];\
                  for(const n of xs){try{out.push(e.run(n));}catch(_){out.push('trap');}}\
                  console.log(out.join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "11 29 53 180 32",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn result_payloads_sprachfeature() {
    let src = include_str!("../../../examples/rust100/result_payloads.rs");
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rpl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("rpl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  const xs=[0,3,7,42,-4];const out=[];\
                  for(const n of xs){try{out.push(e.run(n));}catch(_){out.push('trap');}}\
                  console.log(out.join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1 13 115 185 -8",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn result_unit_ok_sprachfeature() {
    let src = r#"
fn check(n: i32) -> Result<(), i32> {
    if n < 0 { return Err(-n); }
    Ok(())
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let res: Result<(), i32> = check(n);
    let mut r: i32 = 0;
    if res.is_ok() { r += 1; }
    if let Err(e) = res { r -= e; }
    if let Ok(()) = check(n) { r += 10; }
    match check(n) {
        Ok(()) => { r += 100; }
        Err(e) => { r -= e; }
    }
    let v: i32 = match check(n) {
        Ok(()) => 1000,
        Err(e) => -e,
    };
    r + v
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_ruo_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("ruo.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  const xs=[-5,0,3];const out=[];\
                  for(const n of xs){try{out.push(e.run(n));}catch(_){out.push('trap');}}\
                  console.log(out.join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-15 1111 1111",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn app_findings_enum_init_call_and_chained_len() {
    let src = r#"
#[derive(Clone, Copy)]
enum S { A, B }
fn next(s: S) -> S { match s { S::A => S::B, S::B => S::A } }
struct T { st: S }
fn name(n: i32) -> String { let s: String = String::from("abcd"); s }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut t: T = T { st: S::A };
    t.st = next(t.st);
    let s: S = if n > 0 { S::A } else { S::B };
    let l: i32 = name(n).len() as i32;
    let mut r: i32 = l;
    match t.st { S::A => { r += 1; } S::B => { r += 2; } }
    match s { S::A => { r += 10; } S::B => { r += 20; } }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_appf3_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("appf3.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(1),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "16 26",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_struct_sort_by_comparator() {
    let src = r#"
#[derive(Clone)]
struct P { price: i32, k: i64 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<P> = Vec::new();
    v.push(P { price: 3, k: 30 });
    v.push(P { price: 1, k: 10 });
    v.push(P { price: 2, k: 20 });
    v.push(P { price: 5, k: 50 });
    v.push(P { price: 4, k: 40 });
    v.sort_by(|a, b| a.price.cmp(&b.price));
    let first: i32 = v[0].price * 100 + v[4].price;
    let mut w: Vec<P> = Vec::new();
    w.push(P { price: 3, k: 30 });
    w.push(P { price: 1, k: 10 });
    w.push(P { price: 2, k: 20 });
    w.push(P { price: 5, k: 50 });
    w.push(P { price: 4, k: 40 });
    w.sort_by(|a, b| b.k.cmp(&a.k));
    let second: i32 = w[0].k as i32 * 100 + w[4].k as i32;
    first + second + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_vss_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vss.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "5115 5115",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn duration_api_sprachfeature() {
    let src = r#"
use std::time::Duration;
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a = Duration::from_millis(1500);
    let b = Duration::from_secs_f64(2.5);
    let c = Duration::new(1, 500_000_000);
    let f = Duration::from_secs_f32(1.25);
    let mut r: i32 = a.as_millis() as i32;
    r += b.subsec_millis() as i32;
    r += c.as_secs() as i32;
    r += f.subsec_nanos() as i32 / 1000000;
    if let Some(d) = a.checked_sub(Duration::from_millis(500)) { r += d.as_millis() as i32; }
    if a.checked_sub(Duration::from_millis(2000)).is_none() { r += 100; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_dur_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dur.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3351 3351",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn env_wasm_static_sprachfeature() {
    let src = r#"
use std::env;
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if env::var("WASMRUSTWASM_X").is_err() { r += 1; }
    if env::var_os("WASMRUSTWASM_X").is_none() { r += 2; }
    if env::args().count() == 0 { r += 4; }
    let rest: usize = env::args().skip(1).count();
    if rest == 0 { r += 8; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_env_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("env.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "15 15",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_impl_trait_named_returns() {
    let src = r#"trait TP { fn tp(&self) -> i32; }
trait TE { fn te(&self) -> i32; }
struct P { x: i32 }
enum E { A, B(i32) }
impl TP for P { fn tp(&self) -> i32 { self.x } }
impl TE for E { fn te(&self) -> i32 { 7 } }
fn mkp(n: i32) -> impl TP { P { x: n } }
fn mke(n: i32) -> impl TE { E::B(n) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = mkp(n);
    let e = mke(n);
    p.tp() + e.te()
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3it_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3it.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(6)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "12 13",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_impl_trait_vec_option_returns() {
    let src = r#"trait Tr {}
#[derive(Clone, PartialEq)]
struct P { x: i32 }
#[derive(Clone, PartialEq)]
enum E { A, B(i32) }
fn mkv(n: i32) -> impl Tr { vec![n, 2] }
fn mkvs(n: i32) -> impl Tr { vec![P { x: n }] }
fn mko(n: i32) -> impl Tr { Some(n) }
fn mkpo(n: i32) -> impl Tr { Some(P { x: n }) }
fn mkeo(n: i32) -> impl Tr { Some(E::B(n)) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v = mkv(n);
    let vs = mkvs(n);
    let o = mko(n);
    let op: Option<P> = mkpo(n);
    let oe: Option<E> = mkeo(n);
    let mut r: i32 = v.len() as i32 + v[0] + vs[0].x + o.unwrap_or(0);
    if let Some(q) = op { r += q.x; }
    if let Some(e) = oe { match e { E::A => {}, E::B(x) => { r += x; } } }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3vo_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3vo.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(6)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "27 32",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_impl_trait_call_returns() {
    let src = r#"trait TP { fn tp(&self) -> i32; }
trait TE { fn te(&self) -> i32; }
trait Tr {}
struct P { x: i32 }
enum E { A, B(i32) }
impl TP for P { fn tp(&self) -> i32 { self.x } }
impl TE for E { fn te(&self) -> i32 { match self { E::A => 0, E::B(x) => *x } } }
fn bp(n: i32) -> P { P { x: n } }
fn be(n: i32) -> E { E::B(n) }
fn mkb(n: i32) -> impl TP { bp(n) }
fn mkc(n: i32) -> impl TP { mkb(n) }
fn bv(n: i32) -> Vec<i32> { vec![n, 2] }
fn bvs(n: i32) -> Vec<P> { vec![P { x: n }] }
fn bo(n: i32) -> Option<i32> { Some(n) }
fn bpo(n: i32) -> Option<P> { Some(P { x: n }) }
fn mke(n: i32) -> impl TE { be(n) }
fn mkv(n: i32) -> impl Tr { bv(n) }
fn mkvs(n: i32) -> impl Tr { bvs(n) }
fn mko(n: i32) -> impl Tr { bo(n) }
fn mkpo(n: i32) -> impl Tr { bpo(n) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = mkb(n);
    let e = mke(n);
    let c = mkc(n);
    let v = mkv(n);
    let vs = mkvs(n);
    let o = mko(n);
    let op: Option<P> = mkpo(n);
    let mut r: i32 = p.tp() + e.te() + c.tp();
    r += v.len() as i32 + v[0] + vs[0].x + o.unwrap_or(0);
    if let Some(q) = op { r += q.x; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3call_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3call.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(6)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "37 44",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_option_payload_enum_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct P { a: i32, s: String }
#[derive(PartialEq, PartialOrd)]
enum E { A, B(Option<i32>), C(Option<String>), D(Option<P>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: E = E::A;
    let b0: E = E::B(None);
    let b1: E = E::B(Some(1));
    let b2: E = E::B(Some(2));
    let c0: E = E::C(None);
    let c1: E = E::C(Some(String::from("a")));
    let c2: E = E::C(Some(String::from("b")));
    let d0: E = E::D(None);
    let d1: E = E::D(Some(P { a: 1, s: String::from("a") }));
    let d2: E = E::D(Some(P { a: 1, s: String::from("b") }));
    let d3: E = E::D(Some(P { a: 2, s: String::from("a") }));
    let mut r: i32 = 0;
    if a < b0 { r += 1; }
    if b0 < b1 { r += 2; }
    if b1 < b2 { r += 4; }
    if b2 > b1 { r += 8; }
    if b2 < c0 { r += 16; }
    if c0 < c1 { r += 32; }
    if c1 < c2 { r += 64; }
    if c2 > c1 { r += 128; }
    if c2 < d0 { r += 256; }
    if d0 < d1 { r += 512; }
    if d1 < d2 { r += 1024; }
    if d2 < d3 { r += 2048; }
    if d3 > d2 { r += 4096; }
    if b2 < b1 { r += 8192; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordop_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordop.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8196 8191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c11_ok_or_else_closure_lazy_rustc_parity() {
    let src = r#"static mut H: i32 = 0;
fn hit() -> i32 {
    unsafe { H = H + 1; }
    7
}
fn g(n: i32) -> Option<usize> {
    if n > 0 {
        return Some(4);
    }
    None
}
fn mk(n: i32) -> Result<usize, i32> {
    let v = g(n).ok_or_else(|| hit())?;
    Ok(v)
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut out: i32 = 0;
    if let Ok(v) = mk(n) {
        out = v as i32;
    }
    if let Err(e) = mk(n) {
        out = e + 500;
    }
    out + unsafe { H } * 1000
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c11oe_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c11oe.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4 2507",
        "rustc-paritaet: 4 2507; stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c11_map_err_closure_lazy_rustc_parity() {
    let src = r#"static mut H: i32 = 0;
fn hit(e: i32) -> i32 {
    unsafe { H = H + 1; }
    e + 1
}
fn g(n: i32) -> Result<i32, i32> {
    if n > 0 {
        return Ok(4);
    }
    Err(9)
}
fn mk(n: i32) -> Result<i32, i32> {
    let v = g(n).map_err(|e| hit(e))?;
    Ok(v)
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut out: i32 = 0;
    if let Ok(v) = mk(n) {
        out = v;
    }
    if let Err(e) = mk(n) {
        out = e + 500;
    }
    out + unsafe { H } * 1000
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c11me_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c11me.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4 2510",
        "rustc-paritaet: 4 2510; stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn d5_abort_unreachable_fmt_trap_parity() {
    let src = r#"#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    if n == 9 {
        unreachable!("x={}", n);
    }
    if n == 5 {
        std::process::abort();
    }
    if n == 7 {
        panic!("boom {}", n);
    }
    n * 2
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_d5abort_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("d5abort.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  const out=[];for(const n of [3,0,-3]){out.push(String(e.run(n)));}\
                  for(const n of [9,5,7]){try{e.run(n);out.push('NO_TRAP');}catch(err){out.push('TRAP');}}\
                  console.log(out.join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6 0 -6 TRAP TRAP TRAP",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_elem_field_string_rustc_parity() {
    let src = r#"struct P { v: i32, name: String, tag: String }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<P> = Vec::new();
    v.push(P { v: 0, name: String::from("aa"), tag: String::from("x") });
    v.push(P { v: 1, name: String::from("bb"), tag: String::from("y") });
    v.push(P { v: 2, name: String::from("cc"), tag: String::from("z") });
    let mut r: i32 = 0;
    if v[1].name == "bb" { r += 1; }
    if v[0].name != "bb" { r += 2; }
    if v[2].name.len() == 2 { r += 4; }
    if v[1].name.is_empty() { r += 8; }
    let t: String = v[1].name.clone();
    if t == "bb" { r += 16; }
    if format!("{}", v[0].name) == "aa" { r += 32; }
    if v[1].tag == "y" { r += 64; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3efs_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3efs.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "124 119 116",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_vecvec_element_clone_rustc_parity() {
    let src = r#"struct S { vs: Vec<Vec<i32>> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: S = S { vs: Vec::new() };
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    a.push(n + 1);
    s.vs.push(a);
    let r: Vec<i32> = s.vs[0].clone();
    r[0] + r[1]
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3vvecl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3vvecl.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "11 1 -5",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_dyn_mut_ref_struct_field_rustc_parity() {
    let src = r#"trait Shape {
    fn area(&self) -> i32;
    fn bump(&mut self, d: i32);
}
struct Sq { s: i32 }
impl Shape for Sq {
    fn area(&self) -> i32 { self.s * self.s }
    fn bump(&mut self, d: i32) { self.s += d; }
}
struct Holder<'a> { sh: &'a mut dyn Shape, z: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut sq: Sq = Sq { s: n };
    let mut h: Holder = Holder { sh: &mut sq, z: 7 };
    h.sh.bump(3);
    h.sh.area() + h.z
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3dynmrf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3dynmrf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "71 16 7",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_slice_deref_mut_vecvec_subslice_rustc_parity() {
    let src = r#"struct S { vs: Vec<Vec<i32>> }
impl std::ops::Deref for S {
    type Target = [Vec<i32>];
    fn deref(&self) -> &[Vec<i32>] { &self.vs }
}
impl std::ops::DerefMut for S {
    fn deref_mut(&mut self) -> &mut [Vec<i32>] { &mut self.vs[1..3] }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: S = S { vs: Vec::new() };
    let mut a: Vec<i32> = Vec::new();
    a.push(n);
    s.vs.push(a);
    let mut b: Vec<i32> = Vec::new();
    b.push(n + 1);
    s.vs.push(b);
    let mut c: Vec<i32> = Vec::new();
    c.push(n + 2);
    s.vs.push(c);
    let mut z: Vec<i32> = Vec::new();
    z.push(70);
    z.push(71);
    (*s)[0] = z;
    let mut r: i32 = 0;
    r += s.vs[1].len() as i32;
    r += s.vs[1][0];
    r += s.vs[1][1];
    r += s.vs[0][0];
    r += s.vs[2][0];
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3sdvv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3sdvv.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "155 145 139",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_slice_deref_mut_named_subslice_rustc_parity() {
    let src = r#"struct P { v: i32, w: i32 }
struct S { ps: Vec<P> }
impl std::ops::Deref for S {
    type Target = [P];
    fn deref(&self) -> &[P] { &self.ps }
}
impl std::ops::DerefMut for S {
    fn deref_mut(&mut self) -> &mut [P] { &mut self.ps[1..3] }
}
struct O { os: Vec<P> }
impl std::ops::Deref for O {
    type Target = [P];
    fn deref(&self) -> &[P] { &self.os }
}
impl std::ops::DerefMut for O {
    fn deref_mut(&mut self) -> &mut [P] { &mut self.os[1..] }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: S = S { ps: Vec::new() };
    s.ps.push(P { v: 0, w: 0 });
    s.ps.push(P { v: 1, w: 10 });
    s.ps.push(P { v: 2, w: 20 });
    s.ps.push(P { v: 3, w: 30 });
    (*s)[0] = P { v: 50, w: 500 };
    (*s)[1] = P { v: 55, w: 550 };
    let mut r: i32 = 0;
    r += s.ps[1].v;
    r += s.ps[1].w;
    r += s.ps[2].v;
    r += s.ps[2].w;
    if s.ps[0].v == 0 { r += 1; }
    if s.ps[3].v == 3 { r += 2; }
    let mut o: O = O { os: Vec::new() };
    o.os.push(P { v: 0, w: 0 });
    o.os.push(P { v: 1, w: 10 });
    (*o)[0] = P { v: 70, w: 700 };
    r += o.os[1].v;
    r += o.os[1].w;
    if o.os[0].v == 0 { r += 4; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3sdnsub_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3sdnsub.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1937 1932 1929",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_slice_deref_mut_string_subslice_rustc_parity() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct S { ss: Vec<String> }
impl Deref for S {
    type Target = [String];
    fn deref(&self) -> &[String] { &self.ss }
}
impl DerefMut for S {
    fn deref_mut(&mut self) -> &mut [String] { &mut self.ss[1..3] }
}
struct O { os: Vec<String> }
impl Deref for O {
    type Target = [String];
    fn deref(&self) -> &[String] { &self.os }
}
impl DerefMut for O {
    fn deref_mut(&mut self) -> &mut [String] { &mut self.os[1..] }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: S = S { ss: Vec::new() };
    s.ss.push(String::from("a"));
    s.ss.push(String::from("b"));
    s.ss.push(String::from("c"));
    s.ss.push(String::from("d"));
    (*s)[0] = String::from("x");
    (*s)[1] = String::from("y");
    let t0: String = s.ss[1].clone();
    let t1: String = s.ss[2].clone();
    let mut r: i32 = 0;
    if t0 == "x" { r += 1; }
    if t1 == "y" { r += 2; }
    if s.ss[0] == "a" { r += 4; }
    if s.ss[3] == "d" { r += 8; }
    if s.ss[1].len() == 1 { r += 16; }
    let mut o: O = O { os: Vec::new() };
    o.os.push(String::from("p"));
    o.os.push(String::from("q"));
    (*o)[0] = String::from("u");
    let u: String = o.os[1].clone();
    if u == "u" { r += 32; }
    if o.os[0] == "p" { r += 64; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3sdss_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3sdss.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "132 127 124",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_slice_deref_mut_compound_place_rustc_parity() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct W { xs: Vec<i32> }
impl Deref for W {
    type Target = [i32];
    fn deref(&self) -> &[i32] { &self.xs }
}
impl DerefMut for W {
    fn deref_mut(&mut self) -> &mut [i32] { &mut self.xs[1..3] }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut w: W = W { xs: Vec::new() };
    w.xs.push(n);
    w.xs.push(n + 1);
    w.xs.push(n + 2);
    w.xs.push(n + 3);
    (*w)[0] = 50;
    (*w)[1] = 55;
    (*w)[1] += 5;
    (*w)[0] += 3;
    let a: i32 = (*w)[0];
    let b: i32 = (*w)[3];
    let mut r: i32 = w.xs[0] + w.xs[1] + w.xs[2] + w.xs[3];
    r += a;
    if b == w.xs[3] { r += 1; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3sdmc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3sdmc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "132 117 108",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_dyn_ref_struct_field_rustc_parity() {
    let src = r#"trait Shape {
    fn area(&self) -> i32;
    fn scaled(&self, k: i32) -> i32;
}
struct Sq { s: i32 }
struct Ci { r: i32 }
impl Shape for Sq {
    fn area(&self) -> i32 { self.s * self.s }
    fn scaled(&self, k: i32) -> i32 { self.s * k }
}
impl Shape for Ci {
    fn area(&self) -> i32 { 3 * self.r * self.r }
    fn scaled(&self, k: i32) -> i32 { 3 * self.r * k }
}
struct Holder<'a> { sh: &'a dyn Shape, z: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let sq: Sq = Sq { s: n };
    let ci: Ci = Ci { r: 2 };
    let mut h: Holder = Holder { sh: &sq, z: 7 };
    let mut r: i32 = 0;
    r += h.sh.area();
    r += h.z;
    r += h.sh.scaled(2);
    h.sh = &ci;
    r += h.sh.area();
    r += h.sh.scaled(3);
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3dynrf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3dynrf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "72 37 40",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_dyn_struct_field_rustc_parity() {
    let src = r#"trait Shape {
    fn area(&self) -> i32;
    fn scaled(&self, k: i32) -> i32;
}
struct Sq { s: i32 }
struct Ci { r: i32 }
impl Shape for Sq {
    fn area(&self) -> i32 { self.s * self.s }
    fn scaled(&self, k: i32) -> i32 { self.s * k }
}
impl Shape for Ci {
    fn area(&self) -> i32 { 3 * self.r * self.r }
    fn scaled(&self, k: i32) -> i32 { 3 * self.r * k }
}
struct Holder { sh: Box<dyn Shape>, z: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut h1: Holder = Holder { sh: Box::new(Sq { s: n }), z: 7 };
    let mut h2: Holder = Holder { sh: Box::new(Ci { r: 2 }), z: 9 };
    let mut r: i32 = 0;
    r += h1.sh.area();
    r += h2.sh.area();
    r += h1.sh.scaled(3);
    r += h2.sh.scaled(2);
    r += h1.z;
    r += h2.z;
    let sq: Sq = Sq { s: n + 1 };
    h1.sh = Box::new(sq);
    r += h1.sh.area();
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3dynf_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3dynf.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "116 41 44",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_slice_deref_mut_range_rustc_parity() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct W { xs: Vec<i32> }
impl Deref for W {
    type Target = [i32];
    fn deref(&self) -> &[i32] { &self.xs }
}
impl DerefMut for W {
    fn deref_mut(&mut self) -> &mut [i32] { &mut self.xs[1..3] }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut w: W = W { xs: Vec::new() };
    w.xs.push(n);
    w.xs.push(n + 1);
    w.xs.push(n + 2);
    w.xs.push(n + 3);
    (*w)[0] = 50;
    (*w)[1] = 55;
    w.xs[2] += 5;
    let a: i32 = (*w)[0];
    let b: i32 = (*w)[3];
    let mut r: i32 = w.xs[0] + w.xs[1] + w.xs[2] + w.xs[3];
    r += a;
    if b == w.xs[3] { r += 1; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3sdmr_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3sdmr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "129 114 105",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_dyn_dispatch_args_rustc_parity() {
    let src = r#"trait Shape {
    fn area(&self) -> i32;
    fn scaled(&self, k: i32) -> i32;
}
struct Sq { s: i32 }
struct Ci { r: i32 }
impl Shape for Sq {
    fn area(&self) -> i32 { self.s * self.s }
    fn scaled(&self, k: i32) -> i32 { self.s * k }
}
impl Shape for Ci {
    fn area(&self) -> i32 { 3 * self.r * self.r }
    fn scaled(&self, k: i32) -> i32 { 3 * self.r * k }
}
trait Counter {
    fn get(&self) -> i32;
    fn bump(&mut self, d: i32);
}
struct Cnt { v: i32 }
impl Counter for Cnt {
    fn get(&self) -> i32 { self.v }
    fn bump(&mut self, d: i32) { self.v += d; }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let sq: Sq = Sq { s: n };
    let ci: Ci = Ci { r: 2 };
    let a: &dyn Shape = &sq;
    let b: &dyn Shape = &ci;
    let mut r: i32 = 0;
    r += a.scaled(2);
    r += b.scaled(3);
    let mut shapes: Vec<Box<dyn Shape>> = Vec::new();
    shapes.push(Box::new(Sq { s: n + 1 }));
    shapes.push(Box::new(Ci { r: 1 }));
    r += shapes[0].scaled(10);
    r += shapes[1].scaled(10);
    let mut c: Cnt = Cnt { v: n };
    let rc: &mut dyn Counter = &mut c;
    rc.bump(3);
    rc.bump(4);
    r += rc.get();
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3dynd_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3dynd.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "130 65 26",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_slice_deref_mut_subslice_rustc_parity() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct W { xs: Vec<i32> }
impl Deref for W {
    type Target = [i32];
    fn deref(&self) -> &[i32] { &self.xs }
}
impl DerefMut for W {
    fn deref_mut(&mut self) -> &mut [i32] { &mut self.xs[1..] }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut w: W = W { xs: Vec::new() };
    w.xs.push(n);
    w.xs.push(n + 1);
    w.xs.push(n + 2);
    (*w)[0] = 5;
    w.xs[1] * 10 + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3sdmsub_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3sdmsub.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "55 50",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_slice_deref_mut_string_nested_rustc_parity() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct In { xs: Vec<i32> }
struct W { inner: In }
impl Deref for W {
    type Target = [i32];
    fn deref(&self) -> &[i32] { &self.inner.xs }
}
impl DerefMut for W {
    fn deref_mut(&mut self) -> &mut [i32] { &mut self.inner.xs }
}
struct S { ss: Vec<String> }
impl Deref for S {
    type Target = [String];
    fn deref(&self) -> &[String] { &self.ss }
}
impl DerefMut for S {
    fn deref_mut(&mut self) -> &mut [String] { &mut self.ss }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut w: W = W { inner: In { xs: Vec::new() } };
    w.inner.xs.push(n);
    w.inner.xs.push(n + 1);
    (*w)[0] = 7;
    let a: i32 = (*w)[0];
    let b: i32 = (*w)[1];
    let mut s: S = S { ss: Vec::new() };
    s.ss.push(String::from("aa"));
    (*s)[0] = String::from("bb");
    let t: String = (*s)[0].clone();
    let mut r: i32 = a * 10 + b;
    if t == "bb" { r += 100; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3sdmsn_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3sdmsn.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "176 171",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_slice_deref_mut_rustc_parity() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct V { xs: Vec<i32> }
impl Deref for V {
    type Target = [i32];
    fn deref(&self) -> &[i32] { &self.xs }
}
impl DerefMut for V {
    fn deref_mut(&mut self) -> &mut [i32] { &mut self.xs }
}
struct W { ys: Vec<f64> }
impl Deref for W {
    type Target = [f64];
    fn deref(&self) -> &[f64] { &self.ys }
}
impl DerefMut for W {
    fn deref_mut(&mut self) -> &mut [f64] { &mut self.ys }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: V = V { xs: Vec::new() };
    v.xs.push(n);
    v.xs.push(n + 2);
    (*v)[0] = 5;
    (*v)[1] += 3;
    let a: i32 = (*v)[0];
    let b: i32 = (*v)[1];
    let mut w: W = W { ys: Vec::new() };
    w.ys.push(1.5);
    w.ys.push(2.5);
    (*w)[1] = 0.5;
    let c: f64 = (*w)[1];
    let mut r: i32 = 0;
    r += a * 10;
    r += b;
    if c > 0.25 { r += 100; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3sdm_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3sdm.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "160 155",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_vec_option_payload_enum_payload_rustc_parity() {
    let src = r#"#[derive(Clone, PartialEq, PartialOrd)]
enum K { A, B(i32), C { x: i32, s: String } }
#[derive(PartialEq, PartialOrd)]
enum E { X, B(Vec<Vec<Option<K>>>), D(Option<Vec<Vec<Option<K>>>>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut o1: Vec<Option<K>> = Vec::new();
    o1.push(None);
    o1.push(Some(K::A));
    let mut o2: Vec<Option<K>> = Vec::new();
    o2.push(None);
    o2.push(Some(K::B(1)));
    let mut o3: Vec<Option<K>> = Vec::new();
    o3.push(Some(K::B(1)));
    let mut o4: Vec<Option<K>> = Vec::new();
    o4.push(Some(K::C { x: 1, s: String::from("a") }));
    let mut o5: Vec<Option<K>> = Vec::new();
    o5.push(Some(K::C { x: 1, s: String::from("b") }));
    let mut o6: Vec<Option<K>> = Vec::new();
    o6.push(None);
    let x: E = E::X;
    let y1: E = E::B(vec![o1]);
    let y2: E = E::B(vec![o2]);
    let y3: E = E::B(vec![o3]);
    let y4: E = E::B(vec![o4]);
    let y5: E = E::B(vec![o5]);
    let mut o1b: Vec<Option<K>> = Vec::new();
    o1b.push(None);
    let d0: E = E::D(None);
    let d1: E = E::D(Some(vec![o1b]));
    let mut o3b: Vec<Option<K>> = Vec::new();
    o3b.push(Some(K::B(2)));
    let d2: E = E::D(Some(vec![o3b]));
    let mut r: i32 = 0;
    if x < y1 { r += 1; }
    if y1 < y2 { r += 2; }
    if y2 > y1 { r += 4; }
    if y3 < y1 { r += 8; }
    if y1 > y3 { r += 16; }
    if y4 < y5 { r += 32; }
    if y5 > y4 { r += 64; }
    if y5 < d0 { r += 128; }
    if d0 < d1 { r += 256; }
    if d1 < d2 { r += 512; }
    if d2 > d1 { r += 1024; }
    if y1 <= y1 { r += 2048; }
    if d2 >= d2 { r += 4096; }
    if y2 < y1 { r += 8192; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvvoep_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvvoep.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8172 8167",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_vec_option_named_payload_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct P { a: i32, s: String }
#[derive(PartialEq, PartialOrd)]
enum K { A, B, C }
#[derive(PartialEq, PartialOrd)]
enum E { X, B(Vec<Vec<Option<P>>>), C(Vec<Vec<Option<K>>>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut p1: Vec<Option<P>> = Vec::new();
    p1.push(None);
    p1.push(Some(P { a: 1, s: String::from("a") }));
    let mut p2: Vec<Option<P>> = Vec::new();
    p2.push(None);
    p2.push(Some(P { a: 1, s: String::from("b") }));
    let mut p3: Vec<Option<P>> = Vec::new();
    p3.push(Some(P { a: 1, s: String::from("a") }));
    let mut p4: Vec<Option<P>> = Vec::new();
    p4.push(None);
    let x: E = E::X;
    let y1: E = E::B(vec![p1]);
    let y2: E = E::B(vec![p2]);
    let y3: E = E::B(vec![p3]);
    let y4: E = E::B(vec![p4]);
    let mut k1: Vec<Option<K>> = Vec::new();
    k1.push(Some(K::A));
    let mut k2: Vec<Option<K>> = Vec::new();
    k2.push(Some(K::B));
    let mut k3: Vec<Option<K>> = Vec::new();
    k3.push(None);
    let z1: E = E::C(vec![k1]);
    let z2: E = E::C(vec![k2]);
    let z3: E = E::C(vec![k3]);
    let mut r: i32 = 0;
    if x < y1 { r += 1; }
    if y1 < y2 { r += 2; }
    if y2 > y1 { r += 4; }
    if y3 < y1 { r += 8; }
    if y1 > y3 { r += 16; }
    if y4 < y1 { r += 32; }
    if y1 > y4 { r += 64; }
    if z1 < z2 { r += 128; }
    if z3 < z1 { r += 256; }
    if y2 < z1 { r += 512; }
    if y1 <= y1 { r += 1024; }
    if z2 >= z2 { r += 2048; }
    if y2 < y1 { r += 4096; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvvon_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvvon.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4076 4071",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_vec_option_payload_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
enum E { X, B(Vec<Vec<Option<i32>>>), C(Vec<Vec<Option<String>>>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a1: Vec<Option<i32>> = Vec::new();
    a1.push(None);
    a1.push(Some(1));
    let mut a2: Vec<Option<i32>> = Vec::new();
    a2.push(None);
    a2.push(Some(2));
    let mut a3: Vec<Option<i32>> = Vec::new();
    a3.push(Some(1));
    let mut a4: Vec<Option<i32>> = Vec::new();
    a4.push(None);
    let x: E = E::X;
    let y1: E = E::B(vec![a1]);
    let y2: E = E::B(vec![a2]);
    let y3: E = E::B(vec![a3]);
    let y4: E = E::B(vec![a4]);
    let mut s1: Vec<Option<String>> = Vec::new();
    s1.push(Some(String::from("a")));
    let mut s2: Vec<Option<String>> = Vec::new();
    s2.push(Some(String::from("b")));
    let z1: E = E::C(vec![s1]);
    let z2: E = E::C(vec![s2]);
    let mut r: i32 = 0;
    if x < y1 { r += 1; }
    if y1 < y2 { r += 2; }
    if y2 > y1 { r += 4; }
    if y3 < y1 { r += 8; }
    if y1 > y3 { r += 16; }
    if y4 < y1 { r += 32; }
    if y1 > y4 { r += 64; }
    if z1 < z2 { r += 128; }
    if z2 > z1 { r += 256; }
    if y2 < z1 { r += 512; }
    if y1 <= y1 { r += 1024; }
    if y2 < y1 { r += 2048; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvvopt_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvvopt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2028 2023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_vec_payload_enum_payload_rustc_parity() {
    let src = r#"#[derive(Clone, PartialEq, PartialOrd)]
enum K { A, B(i32), C { x: i32, s: String } }
#[derive(PartialEq, PartialOrd)]
enum E { X, B(Vec<Vec<K>>), D(Option<Vec<Vec<K>>>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut k1: Vec<K> = Vec::new();
    k1.push(K::A);
    let mut k2: Vec<K> = Vec::new();
    k2.push(K::B(1));
    let mut k3: Vec<K> = Vec::new();
    k3.push(K::B(2));
    let mut k4: Vec<K> = Vec::new();
    k4.push(K::C { x: 1, s: String::from("a") });
    let mut k5: Vec<K> = Vec::new();
    k5.push(K::C { x: 1, s: String::from("b") });
    let mut k6: Vec<K> = Vec::new();
    k6.push(K::B(1));
    k6.push(K::A);
    let mut k1b: Vec<K> = Vec::new();
    k1b.push(K::A);
    let mut k2b: Vec<K> = Vec::new();
    k2b.push(K::B(1));
    let mut k3b: Vec<K> = Vec::new();
    k3b.push(K::B(2));
    let mut k1c: Vec<K> = Vec::new();
    k1c.push(K::A);
    let x: E = E::X;
    let b1: E = E::B(vec![k1]);
    let b2: E = E::B(vec![k2]);
    let b3: E = E::B(vec![k3]);
    let b4: E = E::B(vec![k4]);
    let b5: E = E::B(vec![k5]);
    let b6: E = E::B(vec![k6]);
    let d0: E = E::D(None);
    let d1: E = E::D(Some(vec![k1b]));
    let d2: E = E::D(Some(vec![k2b]));
    let d3: E = E::D(Some(vec![k3b]));
    let mut r: i32 = 0;
    if x < b1 { r += 1; }
    if b1 < b2 { r += 2; }
    if b2 < b3 { r += 4; }
    if b3 > b2 { r += 8; }
    if b3 < b4 { r += 16; }
    if b4 < b5 { r += 32; }
    if b2 < b6 { r += 64; }
    if b6 > b2 { r += 128; }
    if b5 < d0 { r += 256; }
    if d0 < d1 { r += 512; }
    if d1 < d2 { r += 1024; }
    if d2 < d3 { r += 2048; }
    if d3 > d2 { r += 4096; }
    if b1 <= b1 { r += 8192; }
    if d2 >= d2 { r += 16384; }
    if b2 < b1 { r += 32768; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvvpe_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvvpe.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32772 32767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_vec_named_payload_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct P { a: i32, s: String }
#[derive(PartialEq, PartialOrd)]
enum K { A, B, C }
#[derive(PartialEq, PartialOrd)]
enum E { X, B(Vec<Vec<P>>), C(Vec<Vec<K>>), D(Option<Vec<Vec<P>>>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut pa: Vec<P> = Vec::new();
    pa.push(P { a: 1, s: String::from("a") });
    let mut pb: Vec<P> = Vec::new();
    pb.push(P { a: 1, s: String::from("b") });
    let mut pc: Vec<P> = Vec::new();
    pc.push(P { a: 2, s: String::from("a") });
    let mut pd: Vec<P> = Vec::new();
    pd.push(P { a: 1, s: String::from("a") });
    let mut pe: Vec<P> = Vec::new();
    pe.push(P { a: 1, s: String::from("a") });
    pe.push(P { a: 0, s: String::from("z") });
    let mut ka: Vec<K> = Vec::new();
    ka.push(K::A);
    let mut kb: Vec<K> = Vec::new();
    kb.push(K::B);
    let mut kd: Vec<K> = Vec::new();
    kd.push(K::A);
    kd.push(K::C);
    let x: E = E::X;
    let b1: E = E::B(vec![pa]);
    let mut pa2: Vec<P> = Vec::new();
    pa2.push(P { a: 1, s: String::from("b") });
    let b2: E = E::B(vec![pa2]);
    let mut pb2: Vec<P> = Vec::new();
    pb2.push(P { a: 2, s: String::from("a") });
    let b3: E = E::B(vec![pb2]);
    let mut pd2: Vec<P> = Vec::new();
    pd2.push(P { a: 1, s: String::from("a") });
    pd2.push(P { a: 0, s: String::from("z") });
    let b4: E = E::B(vec![pd2]);
    let c1: E = E::C(vec![ka]);
    let c2: E = E::C(vec![kb]);
    let c3: E = E::C(vec![kd]);
    let d0: E = E::D(None);
    let mut d1v: Vec<P> = Vec::new();
    d1v.push(P { a: 1, s: String::from("a") });
    let d1: E = E::D(Some(vec![d1v]));
    let mut d2v: Vec<P> = Vec::new();
    d2v.push(P { a: 1, s: String::from("b") });
    let d2: E = E::D(Some(vec![d2v]));
    let mut r: i32 = 0;
    if x < b1 { r += 1; }
    if b1 < b2 { r += 2; }
    if b2 < b3 { r += 4; }
    if b3 > b2 { r += 8; }
    if b1 < b4 { r += 16; }
    if b4 > b1 { r += 32; }
    if c1 < c2 { r += 64; }
    if c2 < c3 { r += 128; }
    if c3 > c2 { r += 256; }
    if b3 < d0 { r += 512; }
    if d0 < d1 { r += 1024; }
    if d1 < d2 { r += 2048; }
    if d2 > d1 { r += 4096; }
    if b1 <= b1 { r += 8192; }
    if d1 >= d1 { r += 16384; }
    if b2 < b1 { r += 32768; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvvn_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvvn.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32388 32383",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_vec_payload_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
enum E { A, B(Vec<Vec<i32>>), C(Vec<Vec<String>>), D(Option<Vec<Vec<i32>>>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut b1: Vec<Vec<i32>> = Vec::new();
    b1.push(vec![1, 2]);
    let mut b2: Vec<Vec<i32>> = Vec::new();
    b2.push(vec![1, 3]);
    let mut b3: Vec<Vec<i32>> = Vec::new();
    b3.push(vec![1, 2]);
    b3.push(vec![9]);
    let mut b4: Vec<Vec<i32>> = Vec::new();
    b4.push(vec![1]);
    let mut c1: Vec<Vec<String>> = Vec::new();
    c1.push(vec![String::from("a")]);
    let mut c2: Vec<Vec<String>> = Vec::new();
    c2.push(vec![String::from("b")]);
    let x: E = E::A;
    let y1: E = E::B(b1);
    let y2: E = E::B(b2);
    let y3: E = E::B(b3);
    let y4: E = E::B(b4);
    let z1: E = E::C(c1);
    let z2: E = E::C(c2);
    let d0: E = E::D(None);
    let mut d1v: Vec<Vec<i32>> = Vec::new();
    d1v.push(vec![1, 2]);
    let mut d2v: Vec<Vec<i32>> = Vec::new();
    d2v.push(vec![1, 3]);
    let d1: E = E::D(Some(d1v));
    let d2: E = E::D(Some(d2v));
    let mut r: i32 = 0;
    if x < y1 { r += 1; }
    if y1 < y2 { r += 2; }
    if y2 > y1 { r += 4; }
    if y1 < y3 { r += 8; }
    if y3 > y1 { r += 16; }
    if y4 < y1 { r += 32; }
    if y1 > y4 { r += 64; }
    if z1 < z2 { r += 128; }
    if z2 > z1 { r += 256; }
    if y2 < d0 { r += 512; }
    if d0 < d1 { r += 1024; }
    if d1 < d2 { r += 2048; }
    if d2 > d1 { r += 4096; }
    if y1 <= y1 { r += 8192; }
    if d1 >= d1 { r += 16384; }
    if y2 < y1 { r += 32768; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvvp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvvp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32772 32767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_container_payload_element_enum_rustc_parity() {
    let src = r#"#[derive(Clone, PartialEq, PartialOrd)]
enum Inner { A, B(Vec<i32>), C(i32), D(Vec<String>) }
#[derive(PartialEq, PartialOrd)]
enum Outer { X, Y(Vec<Inner>), Z(Option<Vec<Inner>>) }
#[derive(PartialEq, PartialOrd)]
struct W { xs: Vec<Option<Inner>> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut i1: Vec<Inner> = Vec::new();
    i1.push(Inner::A);
    let mut i2: Vec<Inner> = Vec::new();
    i2.push(Inner::B(vec![1, 2]));
    let mut i3: Vec<Inner> = Vec::new();
    i3.push(Inner::B(vec![1, 3]));
    let mut i4: Vec<Inner> = Vec::new();
    i4.push(Inner::C(1));
    let mut i5: Vec<Inner> = Vec::new();
    i5.push(Inner::C(2));
    let mut i6: Vec<Inner> = Vec::new();
    i6.push(Inner::D(vec![String::from("a")]));
    let mut i7: Vec<Inner> = Vec::new();
    i7.push(Inner::D(vec![String::from("b")]));
    let mut i8: Vec<Inner> = Vec::new();
    i8.push(Inner::B(vec![1, 2]));
    i8.push(Inner::A);
    let x: Outer = Outer::X;
    let y2: Outer = Outer::Y(i2.clone());
    let y3: Outer = Outer::Y(i3.clone());
    let y4: Outer = Outer::Y(i4.clone());
    let y5: Outer = Outer::Y(i5.clone());
    let y6: Outer = Outer::Y(i6.clone());
    let y7: Outer = Outer::Y(i7.clone());
    let y8: Outer = Outer::Y(i8.clone());
    let z0: Outer = Outer::Z(None);
    let z1: Outer = Outer::Z(Some(i1.clone()));
    let z2: Outer = Outer::Z(Some(i2.clone()));
    let z3: Outer = Outer::Z(Some(i3.clone()));
    let mut w1: W = W { xs: Vec::new() };
    let mut w2: W = W { xs: Vec::new() };
    let mut w3: W = W { xs: Vec::new() };
    let mut w4: W = W { xs: Vec::new() };
    w1.xs.push(None);
    w2.xs.push(Some(Inner::B(vec![1, 2])));
    w3.xs.push(Some(Inner::B(vec![1, 3])));
    w4.xs.push(Some(Inner::C(1)));
    let mut r: i32 = 0;
    if x < y2 { r += 1; }
    if y2 < y3 { r += 2; }
    if y3 > y2 { r += 4; }
    if y3 < y4 { r += 8; }
    if y4 < y5 { r += 16; }
    if y6 < y7 { r += 32; }
    if y7 > y6 { r += 64; }
    if y2 < y8 { r += 128; }
    if y5 < z0 { r += 256; }
    if z0 < z1 { r += 512; }
    if z1 < z2 { r += 1024; }
    if z2 < z3 { r += 2048; }
    if z3 > z2 { r += 4096; }
    if w1 < w2 { r += 8192; }
    if w2 < w3 { r += 16384; }
    if w3 > w2 { r += 32768; }
    if w4 < w3 { r += 65536; }
    if y2 <= y2 { r += 131072; }
    if z2 >= z2 { r += 262144; }
    if y3 < y2 { r += 524288; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordcpe_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordcpe.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "458756 458751",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_option_payload_enum_rustc_parity() {
    let src = r#"#[derive(Clone, PartialEq, PartialOrd)]
enum K { A, B(i32), C { x: i32, s: String } }
#[derive(PartialEq, PartialOrd)]
struct V { xs: Vec<Option<K>> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v1: V = V { xs: Vec::new() };
    let mut v2: V = V { xs: Vec::new() };
    let mut v3: V = V { xs: Vec::new() };
    let mut v4: V = V { xs: Vec::new() };
    let mut v5: V = V { xs: Vec::new() };
    let mut v6: V = V { xs: Vec::new() };
    let mut v7: V = V { xs: Vec::new() };
    v1.xs.push(None);
    v2.xs.push(Some(K::A));
    v3.xs.push(Some(K::B(1)));
    v4.xs.push(Some(K::B(2)));
    v5.xs.push(Some(K::C { x: 1, s: String::from("a") }));
    v6.xs.push(Some(K::C { x: 1, s: String::from("b") }));
    v7.xs.push(Some(K::B(1)));
    v7.xs.push(None);
    let mut r: i32 = 0;
    if v1 < v2 { r += 1; }
    if v2 < v3 { r += 2; }
    if v3 < v4 { r += 4; }
    if v4 > v3 { r += 8; }
    if v4 < v5 { r += 16; }
    if v5 < v6 { r += 32; }
    if v3 < v7 { r += 64; }
    if v7 > v3 { r += 128; }
    if v2 <= v2 { r += 256; }
    if v5 >= v5 { r += 512; }
    if v4 < v3 { r += 1024; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvoe_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvoe.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1028 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_payload_enum_elements_rustc_parity() {
    let src = r#"#[derive(Clone, PartialEq, PartialOrd)]
enum K { A, B(i32), C { x: i32, s: String } }
#[derive(PartialEq, PartialOrd)]
enum E { A, B(Vec<K>), F(Option<Vec<K>>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut k1: Vec<K> = Vec::new();
    k1.push(K::A);
    let mut k2: Vec<K> = Vec::new();
    k2.push(K::B(1));
    let mut k3: Vec<K> = Vec::new();
    k3.push(K::B(2));
    let mut k4: Vec<K> = Vec::new();
    k4.push(K::C { x: 1, s: String::from("a") });
    let mut k5: Vec<K> = Vec::new();
    k5.push(K::C { x: 1, s: String::from("b") });
    let mut k6: Vec<K> = Vec::new();
    k6.push(K::B(1));
    k6.push(K::A);
    let a: E = E::A;
    let b1: E = E::B(k1.clone());
    let b2: E = E::B(k2.clone());
    let b3: E = E::B(k3.clone());
    let b4: E = E::B(k4.clone());
    let b5: E = E::B(k5.clone());
    let b6: E = E::B(k6);
    let f0: E = E::F(None);
    let f1: E = E::F(Some(k1.clone()));
    let f2: E = E::F(Some(k2.clone()));
    let f3: E = E::F(Some(k5.clone()));
    let mut r: i32 = 0;
    if a < b1 { r += 1; }
    if b1 < b2 { r += 2; }
    if b2 < b3 { r += 4; }
    if b3 > b2 { r += 8; }
    if b3 < b4 { r += 16; }
    if b4 < b5 { r += 32; }
    if b2 < b6 { r += 64; }
    if b6 > b2 { r += 128; }
    if b5 < f0 { r += 256; }
    if f0 < f1 { r += 512; }
    if f1 < f2 { r += 1024; }
    if f2 < f3 { r += 2048; }
    if f3 > f2 { r += 4096; }
    if b2 <= b2 { r += 8192; }
    if f2 >= f2 { r += 16384; }
    if b2 < b1 { r += 32768; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvee_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvee.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32772 32767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_enum_payload_rustc_parity() {
    let src = r#"#[derive(Clone, PartialEq, PartialOrd)]
enum K { A, B, C }
#[derive(PartialEq, PartialOrd)]
enum E { A, B(Vec<K>), F(Option<Vec<K>>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut k1: Vec<K> = Vec::new();
    k1.push(K::A);
    let mut k2: Vec<K> = Vec::new();
    k2.push(K::B);
    let mut k3: Vec<K> = Vec::new();
    k3.push(K::B);
    k3.push(K::A);
    let mut k4: Vec<K> = Vec::new();
    k4.push(K::A);
    k4.push(K::C);
    let a: E = E::A;
    let b1: E = E::B(k1.clone());
    let b2: E = E::B(k2.clone());
    let b3: E = E::B(k3);
    let b4: E = E::B(k4);
    let f0: E = E::F(None);
    let f1: E = E::F(Some(k1));
    let f2: E = E::F(Some(k2));
    let mut r: i32 = 0;
    if a < b1 { r += 1; }
    if b1 < b2 { r += 2; }
    if b2 > b1 { r += 4; }
    if b1 < b3 { r += 8; }
    if b1 < b4 { r += 16; }
    if b2 < f0 { r += 32; }
    if f0 < f1 { r += 64; }
    if f1 < f2 { r += 128; }
    if f2 > f1 { r += 256; }
    if b2 <= b2 { r += 512; }
    if f1 >= f1 { r += 1024; }
    if b2 < b1 { r += 2048; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvep_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvep.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2052 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_struct_payload_rustc_parity() {
    let src = r#"#[derive(Clone, PartialEq, PartialOrd)]
struct P { a: i32, s: String }
#[derive(PartialEq, PartialOrd)]
enum E { A, B(Vec<P>), F(Option<Vec<P>>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut x1: Vec<P> = Vec::new();
    x1.push(P { a: 1, s: String::from("a") });
    let mut x2: Vec<P> = Vec::new();
    x2.push(P { a: 1, s: String::from("b") });
    let mut x3: Vec<P> = Vec::new();
    x3.push(P { a: 2, s: String::from("a") });
    let mut x4: Vec<P> = Vec::new();
    x4.push(P { a: 1, s: String::from("a") });
    x4.push(P { a: 0, s: String::from("z") });
    let a: E = E::A;
    let b1: E = E::B(x1);
    let b2: E = E::B(x2.clone());
    let b3: E = E::B(x3);
    let b4: E = E::B(x4);
    let f0: E = E::F(None);
    let f1: E = E::F(Some(x2));
    let mut r: i32 = 0;
    if a < b1 { r += 1; }
    if b1 < b2 { r += 2; }
    if b2 < b3 { r += 4; }
    if b3 > b2 { r += 8; }
    if b1 < b4 { r += 16; }
    if b4 > b1 { r += 32; }
    if b3 < f0 { r += 64; }
    if f0 < f1 { r += 128; }
    if b1 < f1 { r += 256; }
    if b2 <= b2 { r += 512; }
    if f1 >= f1 { r += 1024; }
    if b2 < b1 { r += 2048; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvsp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvsp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2052 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_option_enum_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
enum K { A, B, C }
#[derive(PartialEq, PartialOrd)]
struct V { xs: Vec<Option<K>> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v1: V = V { xs: Vec::new() };
    let mut v2: V = V { xs: Vec::new() };
    let mut v3: V = V { xs: Vec::new() };
    let mut v4: V = V { xs: Vec::new() };
    let mut v5: V = V { xs: Vec::new() };
    let mut v6: V = V { xs: Vec::new() };
    let mut v7: V = V { xs: Vec::new() };
    v1.xs.push(None);
    v2.xs.push(Some(K::A));
    v3.xs.push(Some(K::B));
    v4.xs.push(Some(K::C));
    v5.xs.push(Some(K::A));
    v5.xs.push(None);
    v6.xs.push(Some(K::A));
    v6.xs.push(Some(K::A));
    v7.xs.push(Some(K::A));
    v7.xs.push(Some(K::B));
    let mut r: i32 = 0;
    if v1 < v2 { r += 1; }
    if v2 < v3 { r += 2; }
    if v3 < v4 { r += 4; }
    if v4 > v3 { r += 8; }
    if v2 <= v2 { r += 16; }
    if v3 >= v3 { r += 32; }
    if v5 < v6 { r += 64; }
    if v7 > v6 { r += 128; }
    if v3 < v2 { r += 256; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordve_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordve.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "260 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_payload_enum_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
enum E { A, B(Vec<i32>), C(Vec<String>), D(Vec<bool>), F(Option<Vec<i32>>), G(Option<Vec<String>>) }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: E = E::A;
    let b1: E = E::B(vec![1, 2]);
    let b2: E = E::B(vec![1, 3]);
    let b3: E = E::B(vec![1]);
    let c1: E = E::C(vec![String::from("a")]);
    let c2: E = E::C(vec![String::from("b")]);
    let d1: E = E::D(vec![false]);
    let d2: E = E::D(vec![true]);
    let f0: E = E::F(None);
    let f1: E = E::F(Some(vec![1, 2]));
    let f2: E = E::F(Some(vec![1, 3]));
    let g1: E = E::G(Some(vec![String::from("a")]));
    let g2: E = E::G(Some(vec![String::from("b")]));
    let mut r: i32 = 0;
    if a < b1 { r += 1; }
    if b1 < b2 { r += 2; }
    if b2 > b1 { r += 4; }
    if b3 < b1 { r += 8; }
    if b1 > b3 { r += 16; }
    if b2 < c1 { r += 32; }
    if c1 < c2 { r += 64; }
    if c2 > c1 { r += 128; }
    if d1 < d2 { r += 256; }
    if d2 > d1 { r += 512; }
    if b2 < f0 { r += 1024; }
    if f0 < f1 { r += 2048; }
    if f1 < f2 { r += 4096; }
    if f2 > f1 { r += 8192; }
    if f2 < g1 { r += 16384; }
    if g1 < g2 { r += 32768; }
    if g2 > g1 { r += 65536; }
    if b1 <= b1 { r += 131072; }
    if f1 >= f1 { r += 262144; }
    if b2 < b1 { r += 524288; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "524292 524287",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_option_struct_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct In { v: i32 }
#[derive(PartialEq, PartialOrd)]
struct P { a: i32, s: String, inn: In }
#[derive(PartialEq, PartialOrd)]
struct V { xs: Vec<Option<P>> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v1: V = V { xs: Vec::new() };
    let mut v2: V = V { xs: Vec::new() };
    let mut v3: V = V { xs: Vec::new() };
    let mut v4: V = V { xs: Vec::new() };
    let mut v5: V = V { xs: Vec::new() };
    let mut v6: V = V { xs: Vec::new() };
    let mut v7: V = V { xs: Vec::new() };
    v1.xs.push(None);
    v2.xs.push(Some(P { a: 1, s: String::from("a"), inn: In { v: 1 } }));
    v3.xs.push(Some(P { a: 1, s: String::from("b"), inn: In { v: 1 } }));
    v4.xs.push(Some(P { a: 2, s: String::from("a"), inn: In { v: 1 } }));
    v5.xs.push(Some(P { a: 1, s: String::from("a"), inn: In { v: 1 } }));
    v5.xs.push(None);
    v6.xs.push(Some(P { a: 1, s: String::from("a"), inn: In { v: 1 } }));
    v6.xs.push(Some(P { a: 1, s: String::from("a"), inn: In { v: 1 } }));
    v7.xs.push(Some(P { a: 1, s: String::from("a"), inn: In { v: 1 } }));
    v7.xs.push(Some(P { a: 1, s: String::from("a"), inn: In { v: 2 } }));
    let mut r: i32 = 0;
    if v1 < v2 { r += 1; }
    if v2 < v3 { r += 2; }
    if v3 < v4 { r += 4; }
    if v2 < v2 { r += 8; }
    if v5 < v6 { r += 32; }
    if v7 > v6 { r += 64; }
    if v5 <= v5 { r += 128; }
    if v6 >= v6 { r += 256; }
    if v2 < v1 { r += 512; }
    if v4 > v3 { r += 1024; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvos_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvos.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1516 1511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_struct_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct In { v: i32 }
#[derive(PartialEq, PartialOrd)]
struct P { a: i32, s: String, inn: In }
#[derive(PartialEq, PartialOrd)]
enum K { A, B }
#[derive(PartialEq, PartialOrd)]
struct S { xs: Vec<P> }
#[derive(PartialEq, PartialOrd)]
struct U { xs: Vec<K> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s1: S = S { xs: Vec::new() };
    let mut s2: S = S { xs: Vec::new() };
    let mut s3: S = S { xs: Vec::new() };
    let mut s4: S = S { xs: Vec::new() };
    let mut s5: S = S { xs: Vec::new() };
    s1.xs.push(P { a: 1, s: String::from("a"), inn: In { v: 1 } });
    s2.xs.push(P { a: 1, s: String::from("b"), inn: In { v: 1 } });
    s3.xs.push(P { a: 2, s: String::from("a"), inn: In { v: 1 } });
    s4.xs.push(P { a: 1, s: String::from("a"), inn: In { v: 2 } });
    s5.xs.push(P { a: 1, s: String::from("a"), inn: In { v: 1 } });
    s5.xs.push(P { a: 0, s: String::from("z"), inn: In { v: 0 } });
    let mut u1: U = U { xs: Vec::new() };
    let mut u2: U = U { xs: Vec::new() };
    u1.xs.push(K::A);
    u2.xs.push(K::B);
    let mut r: i32 = 0;
    if s1 < s2 { r += 1; }
    if s1 < s3 { r += 2; }
    if s1 < s4 { r += 4; }
    if s1 < s5 { r += 8; }
    if s5 > s1 { r += 16; }
    if s1 <= s1 { r += 32; }
    if u1 < u2 { r += 2048; }
    if u2 > u1 { r += 4096; }
    if s2 < s1 { r += 8192; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvs_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvs.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6212 6207",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_option_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct A { xs: Vec<Option<i32>> }
#[derive(PartialEq, PartialOrd)]
struct S { xs: Vec<Option<String>> }
#[derive(PartialEq, PartialOrd)]
struct B { xs: Vec<Option<bool>> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a1: A = A { xs: Vec::new() };
    let mut a2: A = A { xs: Vec::new() };
    let mut a3: A = A { xs: Vec::new() };
    let mut a4: A = A { xs: Vec::new() };
    a1.xs.push(None); a1.xs.push(Some(1));
    a2.xs.push(None); a2.xs.push(Some(2));
    a3.xs.push(Some(1));
    a4.xs.push(None);
    let mut s1: S = S { xs: Vec::new() };
    let mut s2: S = S { xs: Vec::new() };
    let mut s3: S = S { xs: Vec::new() };
    s1.xs.push(None); s1.xs.push(Some(String::from("a")));
    s2.xs.push(None); s2.xs.push(Some(String::from("b")));
    s3.xs.push(Some(String::from("a")));
    let mut b1: B = B { xs: Vec::new() };
    let mut b2: B = B { xs: Vec::new() };
    b1.xs.push(Some(false));
    b2.xs.push(Some(true));
    let mut r: i32 = 0;
    if a1 < a2 { r += 1; }
    if a2 > a1 { r += 2; }
    if a3 < a1 { r += 4; }
    if a1 > a3 { r += 8; }
    if a4 < a1 { r += 16; }
    if a1 > a4 { r += 32; }
    if a1 <= a1 { r += 64; }
    if a1 >= a1 { r += 128; }
    if s1 < s2 { r += 256; }
    if s2 > s1 { r += 512; }
    if s3 < s1 { r += 1024; }
    if b1 < b2 { r += 2048; }
    if b2 > b1 { r += 4096; }
    if a3 > a2 { r += 8192; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordvo_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordvo.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "15352 15347",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_payload_enum_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
enum E { A, B(i32), C(i32, String), D { x: i32, s: String } }
#[derive(PartialEq, PartialOrd)]
struct W { e: Option<E> }
#[derive(PartialEq, PartialOrd)]
struct S { e: E, k: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: E = E::A;
    let b1: E = E::B(1);
    let b2: E = E::B(2);
    let c1: E = E::C(1, String::from("a"));
    let c2: E = E::C(1, String::from("b"));
    let c3: E = E::C(2, String::from("a"));
    let d1: E = E::D { x: 1, s: String::from("a") };
    let d2: E = E::D { x: 1, s: String::from("b") };
    let d3: E = E::D { x: 2, s: String::from("a") };
    let w1: W = W { e: None };
    let w2: W = W { e: Some(E::A) };
    let w3: W = W { e: Some(E::B(2)) };
    let w4: W = W { e: Some(E::B(3)) };
    let s1: S = S { e: E::B(2), k: 0 };
    let s2: S = S { e: E::B(3), k: 0 };
    let mut r: i32 = 0;
    if a < b1 { r += 1; }
    if b1 < b2 { r += 2; }
    if b2 > b1 { r += 4; }
    if b2 < c1 { r += 8; }
    if c1 < c2 { r += 16; }
    if c3 > c2 { r += 32; }
    if c2 < c3 { r += 64; }
    if c3 < d1 { r += 128; }
    if d1 < d2 { r += 256; }
    if d3 > d2 { r += 512; }
    if a <= a { r += 1024; }
    if b1 >= b1 { r += 2048; }
    if w1 < w2 { r += 4096; }
    if w2 < w3 { r += 8192; }
    if w3 < w4 { r += 16384; }
    if w4 > w3 { r += 32768; }
    if s1 < s2 { r += 65536; }
    if a > b1 { r += 131072; }
    if b2 < b1 { r += 262144; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3orde_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3orde.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "131076 131071",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_enum_payload_nested_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct P { a: i32, s: String }
#[derive(PartialEq, PartialOrd)]
enum I { X, Y(i32) }
#[derive(PartialEq, PartialOrd)]
enum O { A, B(I), C(P), D }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: O = O::A;
    let b0: O = O::B(I::X);
    let b1: O = O::B(I::Y(1));
    let b2: O = O::B(I::Y(2));
    let c1: O = O::C(P { a: 1, s: String::from("a") });
    let c2: O = O::C(P { a: 1, s: String::from("b") });
    let c3: O = O::C(P { a: 2, s: String::from("a") });
    let d: O = O::D;
    let mut r: i32 = 0;
    if a < b0 { r += 1; }
    if b0 < b1 { r += 2; }
    if b1 < b2 { r += 4; }
    if b2 > b1 { r += 8; }
    if b2 < c1 { r += 16; }
    if c1 < c2 { r += 32; }
    if c2 < c3 { r += 64; }
    if c3 > c2 { r += 128; }
    if c3 < d { r += 256; }
    if b2 < b1 { r += 512; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3orden_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3orden.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "516 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_vec_fields_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct P { xs: Vec<i32> }
#[derive(PartialEq, PartialOrd)]
struct S { xs: Vec<String> }
#[derive(PartialEq, PartialOrd)]
struct B { xs: Vec<bool> }
#[derive(PartialEq, PartialOrd)]
struct M { a: i32, xs: Vec<i32>, ys: Vec<String> }
#[derive(PartialEq, PartialOrd)]
struct F { xs: Vec<f64> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: P = P { xs: Vec::new() };
    let mut b: P = P { xs: Vec::new() };
    let mut c: P = P { xs: Vec::new() };
    a.xs.push(1); a.xs.push(2);
    b.xs.push(1); b.xs.push(3);
    c.xs.push(1);
    let mut sa: S = S { xs: Vec::new() };
    let mut sb: S = S { xs: Vec::new() };
    sa.xs.push(String::from("a"));
    sb.xs.push(String::from("b"));
    let mut ba: B = B { xs: Vec::new() };
    let mut bb: B = B { xs: Vec::new() };
    ba.xs.push(false);
    bb.xs.push(true);
    let mut m1: M = M { a: 1, xs: Vec::new(), ys: Vec::new() };
    let mut m2: M = M { a: 1, xs: Vec::new(), ys: Vec::new() };
    let mut m3: M = M { a: 1, xs: Vec::new(), ys: Vec::new() };
    let mut m4: M = M { a: 2, xs: Vec::new(), ys: Vec::new() };
    m1.xs.push(5); m1.ys.push(String::from("a"));
    m2.xs.push(5); m2.ys.push(String::from("b"));
    m3.xs.push(7); m3.ys.push(String::from("a"));
    m4.xs.push(1); m4.ys.push(String::from("a"));
    let mut f1: F = F { xs: Vec::new() };
    let mut f2: F = F { xs: Vec::new() };
    f1.xs.push(1.5); f1.xs.push(2.5);
    f2.xs.push(1.5); f2.xs.push(3.5);
    let mut r: i32 = 0;
    if a < b { r += 1; }
    if a > b { r += 2; }
    if a <= b { r += 4; }
    if a >= b { r += 8; }
    if b > a { r += 16; }
    if c < a { r += 32; }
    if a > c { r += 64; }
    if a <= a { r += 128; }
    if a >= a { r += 256; }
    if sa < sb { r += 512; }
    if sb > sa { r += 1024; }
    if sa <= sa { r += 2048; }
    if ba < bb { r += 4096; }
    if bb > ba { r += 8192; }
    if m1 < m2 { r += 16384; }
    if m2 > m1 { r += 32768; }
    if m1 < m3 { r += 65536; }
    if m3 > m1 { r += 131072; }
    if m1 < m4 { r += 262144; }
    if m4 > m3 { r += 524288; }
    if f1 < f2 { r += 1048576; }
    if f2 > f1 { r += 2097152; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordv_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordv.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4194298 4194293",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_nested_option_rustc_parity() {
    let src = r##"#[derive(PartialEq, PartialOrd)]
struct Inner { x: i32, s: String }
#[derive(PartialEq, PartialOrd)]
struct Outer { a: i32, inner: Inner }
#[derive(PartialEq, PartialOrd)]
enum K { A, B }
#[derive(PartialEq, PartialOrd)]
struct WithK { k: K, n: i32 }
#[derive(PartialEq, PartialOrd)]
struct O { a: i32, o: Option<i32> }
#[derive(PartialEq, PartialOrd)]
struct S { o: Option<String> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let o1: Outer = Outer { a: n, inner: Inner { x: n, s: String::from("b") } };
    let o2: Outer = Outer { a: n, inner: Inner { x: n, s: String::from("c") } };
    let o3: Outer = Outer { a: n, inner: Inner { x: n + 1, s: String::from("a") } };
    let w1: WithK = WithK { k: K::A, n: n };
    let w2: WithK = WithK { k: K::B, n: n };
    let p1: O = O { a: n, o: None };
    let p2: O = O { a: n, o: Some(n) };
    let p3: O = O { a: n, o: Some(n + 1) };
    let q1: S = S { o: None };
    let q2: S = S { o: Some(String::from("a")) };
    let q3: S = S { o: Some(String::from("b")) };
    let mut r: i32 = 0;
    if o1 < o2 { r += 1; }
    if o1 < o3 { r += 2; }
    if o3 > o1 { r += 4; }
    if o1 <= o2 { r += 8; }
    if o1 >= o1 { r += 16; }
    if w1 < w2 { r += 32; }
    if w2 > w1 { r += 64; }
    if p1 < p2 { r += 128; }
    if p2 < p3 { r += 256; }
    if p3 > p2 { r += 512; }
    if q1 < q2 { r += 1024; }
    if q2 < q3 { r += 2048; }
    if q3 > q2 { r += 4096; }
    r
}
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ordn_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ordn.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8191 8191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_partial_ord_derive_rustc_parity() {
    let src = r#"#[derive(PartialEq, PartialOrd)]
struct P { a: i32, s: String }
#[derive(PartialEq, PartialOrd)]
enum E { A, B, C }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let x: P = P { a: n, s: String::from("b") };
    let y: P = P { a: n, s: String::from("c") };
    let z: P = P { a: n + 1, s: String::from("a") };
    let mut r: i32 = 0;
    if x < y { r += 1; }
    if x <= y { r += 2; }
    if y > x { r += 4; }
    if x < z { r += 8; }
    if z > x { r += 16; }
    if x >= x { r += 32; }
    if x > y { r += 64; }
    let e1: E = E::A;
    let e2: E = E::B;
    if e1 < e2 { r += 128; }
    if e1 <= e1 { r += 256; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3ord_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3ord.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "447 447",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_derive_bound_check_rustc_parity() {
    let src = r#"#[derive(Clone, PartialEq, Copy)]
struct P { x: i32 }
fn one<T: Clone>(x: T) -> i32 { 1 }
fn same<T: PartialEq>(a: T, b: T) -> bool { a == b }
fn cp<T: Copy>(x: T) -> i32 { 2 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: P = P { x: n };
    let q: P = P { x: n + 1 };
    let mut r: i32 = one(p) + cp(q);
    if same(p, q) { r += 10; }
    r + n
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3bound_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3bound.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8 3",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_deref_index_target_rustc_parity() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct V { xs: Vec<i32> }
impl Deref for V { type Target = i32; fn deref(&self) -> &i32 { &self.xs[0] } }
impl DerefMut for V { fn deref_mut(&mut self) -> &mut i32 { &mut self.xs[0] } }
struct In { xs: Vec<i32> }
struct W { inner: In }
impl Deref for W { type Target = i32; fn deref(&self) -> &i32 { &self.inner.xs[1] } }
impl DerefMut for W { fn deref_mut(&mut self) -> &mut i32 { &mut self.inner.xs[1] } }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: V = V { xs: vec![n, 2] };
    *v = 7;
    *v += 1;
    let x: i32 = *v;
    let mut w: W = W { inner: In { xs: vec![n, 5] } };
    *w = 4;
    *w += 2;
    let y: i32 = *w;
    x + v.xs[0] + y + w.inner.xs[1]
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3idx_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3idx.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "28 28",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_deref_chain_callargs_rustc_parity() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct W { x: i32 }
impl Deref for W { type Target = i32; fn deref(&self) -> &i32 { &self.x } }
impl DerefMut for W { fn deref_mut(&mut self) -> &mut i32 { &mut self.x } }
fn add(a: i32, b: i32) -> i32 { a + b }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut w: W = W { x: n };
    let mut b: Box<i32> = Box::new(n + 1);
    let mut r: i32 = 0;
    r = r + *w + *b;
    r = add(r, *w);
    r = add(r, *b);
    *w = r + 1;
    r + *b + w.x
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3chain_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3chain.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "51 6",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_deref_binary_fields_rustc_parity() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct W { x: i32 }
impl Deref for W { type Target = i32; fn deref(&self) -> &i32 { &self.x } }
impl DerefMut for W { fn deref_mut(&mut self) -> &mut i32 { &mut self.x } }
struct S { v: i32, b: i32 }
enum E { P { v: i32 }, Q }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut w: W = W { x: n };
    let mut b: Box<i32> = Box::new(n + 1);
    let wv: i32 = *w;
    let bv: i32 = *b;
    let mut r: i32 = 0;
    r = r + wv + bv;
    *w = r + 1;
    let s: S = S { v: *w, b: *b };
    let e: E = E::P { v: *w };
    let mut q: i32 = 0;
    match e { E::P { v } => { q = v; } E::Q => {} }
    r + s.v + s.b + q
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3bin_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3bin.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "41 6",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c3_deref_positions_rustc_parity() {
    let src = r#"use std::ops::{Deref, DerefMut};
struct In { v: i32 }
struct W { inner: In }
impl Deref for W { type Target = i32; fn deref(&self) -> &i32 { &self.inner.v } }
impl DerefMut for W { fn deref_mut(&mut self) -> &mut i32 { &mut self.inner.v } }
fn pick(w: W) -> i32 { *w }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut w: W = W { inner: In { v: n } };
    let mut r: i32 = 0;
    r += *w * 2;
    *w = r + 1;
    let out = *w;
    r += pick(w);
    let mut b: Box<i32> = Box::new(n);
    *b = 7;
    *b += 2;
    let bv: i32 = *b;
    r + out + bv
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c3deref_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c3deref.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "41 11",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c5_box_named_fields_rustc_parity() {
    let src = r##"#[derive(Clone, PartialEq)]
struct P { x: i32, s: String }
#[derive(Clone, PartialEq)]
enum E { A, B(i32) }
#[derive(Clone, PartialEq)]
struct Q { b: Box<P>, e: Box<E>, v: Box<Vec<i32>> }
#[derive(Clone, PartialEq)]
struct R { v: Box<Vec<P>> }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v1: Vec<i32> = vec![n, 2];
    let v2: Vec<i32> = vec![n, 2];
    let v3: Vec<i32> = vec![n, 3];
    let q1: Q = Q { b: Box::new(P { x: n, s: String::from("a") }),
                    e: Box::new(E::B(n)), v: Box::new(v1) };
    let q2: Q = Q { b: Box::new(P { x: n, s: String::from("a") }),
                    e: Box::new(E::B(n)), v: Box::new(v2.clone()) };
    let q3: Q = Q { b: Box::new(P { x: n + 1, s: String::from("a") }),
                    e: Box::new(E::B(n)), v: Box::new(v2.clone()) };
    let q4: Q = Q { b: Box::new(P { x: n, s: String::from("a") }),
                    e: Box::new(E::B(n + 1)), v: Box::new(v2.clone()) };
    let q5: Q = Q { b: Box::new(P { x: n, s: String::from("a") }),
                    e: Box::new(E::B(n)), v: Box::new(v3) };
    let q6: Q = Q { b: Box::new(P { x: n, s: String::from("b") }),
                    e: Box::new(E::B(n)), v: Box::new(v2.clone()) };
    let q7: Q = Q { b: Box::new(P { x: n, s: String::from("a") }),
                    e: Box::new(E::A), v: Box::new(v2.clone()) };
    let q8: Q = Q { b: Box::new(P { x: n, s: String::from("a") }),
                    e: Box::new(E::A), v: Box::new(v2.clone()) };

    let mut r1: Vec<P> = Vec::new();
    r1.push(P { x: n, s: String::from("r") });
    let mut r2: Vec<P> = Vec::new();
    r2.push(P { x: n, s: String::from("r") });
    let mut r3: Vec<P> = Vec::new();
    r3.push(P { x: n + 1, s: String::from("r") });
    let s1: R = R { v: Box::new(r1) };
    let s2: R = R { v: Box::new(r2) };
    let s3: R = R { v: Box::new(r3) };

    let mut r: i32 = 0;
    if q1 == q2 { r += 1; }
    if q1 == q3 { r += 10; }
    if q1 == q4 { r += 100; }
    if q1 == q5 { r += 1000; }
    if q1 == q6 { r += 10000; }
    if q7 == q8 { r += 100000; }
    if s1 == s2 { r += 1000000; }
    if s1 == s3 { r += 10000000; }
    r
}
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c5box_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c5box.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(6)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1100001 1100001",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c5_deep_enum_eq_rustc_parity() {
    let src = r#"#[derive(Clone, PartialEq)]
enum A { X, Y(u32) }
#[derive(Clone, PartialEq)]
enum B { P(A), Q }
#[derive(Clone, PartialEq)]
enum C { M(B), N }
#[derive(Clone, PartialEq)]
enum D { K(C), L }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: D = D::K(C::M(B::P(A::Y(n as u32))));
    let b: D = D::K(C::M(B::P(A::Y(n as u32))));
    let c: D = D::K(C::M(B::P(A::X)));
    let mut r: i32 = 0;
    if a == b { r += 1; }
    if a == c { r += 10; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c5d4_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c5d4.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(6)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1 1",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c5_nested_named_vec_eq_rustc_parity() {
    let src = r##"#[derive(Clone, PartialEq)]
struct P { x: i32, s: String }
#[derive(Clone, PartialEq)]
enum E { A, B(i32) }
#[derive(Clone, PartialEq)]
struct Bag { rows: Vec<Vec<P>>, tags: Vec<Vec<E>> }

fn mkp(n: i32) -> Vec<P> {
    let mut v: Vec<P> = Vec::new();
    v.push(P { x: n, s: String::from("a") });
    v
}
fn mke(n: i32) -> Vec<E> {
    let mut v: Vec<E> = Vec::new();
    v.push(E::B(n));
    v
}
fn bag(n: i32, delta: i32) -> Bag {
    let mut rows: Vec<Vec<P>> = Vec::new();
    let r0: Vec<P> = mkp(n);
    rows.push(r0);
    let mut tags: Vec<Vec<E>> = Vec::new();
    let e0: Vec<E> = mke(n + delta);
    tags.push(e0);
    Bag { rows: rows, tags: tags }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut a: Vec<Vec<P>> = Vec::new();
    let a0: Vec<P> = mkp(n);
    a.push(a0);
    let a1: Vec<P> = mkp(n + 1);
    a.push(a1);
    let mut b: Vec<Vec<P>> = Vec::new();
    let b0: Vec<P> = mkp(n);
    b.push(b0);
    let b1: Vec<P> = mkp(n + 1);
    b.push(b1);
    let mut c: Vec<Vec<P>> = Vec::new();
    let c0: Vec<P> = mkp(n);
    c.push(c0);
    let c1: Vec<P> = mkp(n + 2);
    c.push(c1);

    let mut d: Vec<Vec<E>> = Vec::new();
    let d0: Vec<E> = mke(n);
    d.push(d0);
    let mut f: Vec<Vec<E>> = Vec::new();
    let f0: Vec<E> = mke(n);
    f.push(f0);

    let mut empty1: Vec<Vec<P>> = Vec::new();
    let ez0: Vec<P> = Vec::new();
    empty1.push(ez0);
    let mut empty2: Vec<Vec<P>> = Vec::new();
    let ez1: Vec<P> = Vec::new();
    empty2.push(ez1);

    let g1: Bag = bag(n, 0);
    let g2: Bag = bag(n, 0);
    let g3: Bag = bag(n, 1);

    let mut r: i32 = 0;
    if a == b { r += 1; }
    if a == c { r += 10; }
    if d == f { r += 100; }
    if empty1 == empty2 { r += 1000; }
    if g1 == g2 { r += 10000; }
    if g1 == g3 { r += 100000; }
    r
}
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c5nvec_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c5nvec.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(6)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "11101 11101",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c5_deep_matches_rustc_parity() {
    let src = r#"enum A { X, Y(i32) }
enum B { P(A), Q }
enum C { M(B), N }
enum D { K(C), L }
enum S { U, V(String) }
enum T { W(S), Z }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let d: D = D::K(C::M(B::P(A::Y(n))));
    let s: T = T::W(S::V(String::from("ab")));
    let mut r: i32 = 0;
    if matches!(d, D::K(C::M(B::P(A::Y(_))))) { r += 1; }
    if matches!(d, D::K(C::M(B::P(A::Y(5))))) { r += 10; }
    if matches!(d, D::K(C::M(B::P(A::X)))) { r += 100; }
    if matches!(d, D::K(C::M(B::Q))) { r += 1000; }
    if matches!(s, T::W(S::V(_))) { r += 100000; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c5deep_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c5deep.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(6)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "100011 100001",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn d2_entry_string_push_char_writeback() {
    let src = r#"use std::collections::BTreeMap;
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: BTreeMap<String, String> = BTreeMap::new();
    let mut i: i32 = 0;
    while i < n {
        let mut s = m.entry(format!("k{}", i % 3)).or_insert(String::from("x"));
        s.push('a');
        i += 1;
    }
    let mut total: i32 = 0;
    for (k, v) in &m { total += v.len() as i32; }
    total
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_entrypc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("entrypc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(6),e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "9 0 6",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn d2_entry_string_push_inline_remove_swap() {
    let src = r#"use std::collections::HashMap;
use std::collections::BTreeMap;

#[derive(Clone, PartialEq)]
struct P { x: i32, s: String }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: HashMap<String, i32> = HashMap::new();
    let k: String = String::from("a");
    *m.entry(k.clone()).or_insert(0) += 1;
    *m.entry(k.clone()).or_insert(0) += 1;
    *m.entry(k.clone()).or_insert(0) += n;
    let mut r: i32 = 0;
    if let Some(v) = m.get(&k) { r += *v * 1000; }

    let mut bt: BTreeMap<String, i32> = BTreeMap::new();
    *bt.entry(k.clone()).or_insert(0) += 1;
    *bt.entry(k.clone()).or_insert(0) += 1;
    if let Some(v) = bt.get(&k) { r += *v; }

    let mut ms: HashMap<String, String> = HashMap::new();
    let mut sv = ms.entry(k.clone()).or_insert(String::new());
    sv.push_str("xy");
    if let Some(s) = ms.get(&k) { r += s.len() as i32 * 10; }

    let mut mr: HashMap<String, i32> = HashMap::new();
    mr.insert(k.clone(), n);
    if mr.remove(&k).is_none() { r += 1; }
    if mr.remove(&k).is_none() { r += 10; }

    let mut v: Vec<P> = Vec::new();
    v.push(P { x: 1, s: String::from("a") });
    v.push(P { x: 2, s: String::from("b") });
    v.swap(0, 1);
    r += v[0].x * 10 + v[1].x + v[0].s.len() as i32;
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_d2par_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("d2par.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7054 2054",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_adapters_and_then_filter_take_replace() {
    let src = r#"
fn half(x: i32) -> Option<i32> { if x % 2 == 0 { Some(x / 2) } else { None } }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut o: Option<i32> = Some(n);
    let mut r: i32 = 0;
    if let Some(v) = o.filter(|x| *x > 2) { r += v; }
    if let Some(v) = o.and_then(half) { r += v; }
    let a: Option<i32> = o.take();
    if let Some(x) = a { r += x; }
    let old: Option<i32> = o.replace(5);
    if old.is_none() { r += 100; }
    if let Some(x) = o { r += x * 1000; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_opta_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("opta.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(2),e.run(5)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "5103 5110",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_get_range_and_chars_collect() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("abcdef");
    let mut r: i32 = 0;
    if s.get(0..2).is_some() { r += 1; }
    if s.get(9..10).is_none() { r += 2; }
    if let Some(x) = s.get(1..3) { if x == "bc" { r += 4; } }
    let chars: Vec<char> = s.chars().collect();
    r + chars.len() as i32 + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_sgcc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sgcc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "13 13",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_fold_zip_named() {
    let src = r#"
struct P { x: i32, y: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<P> = vec![P { x: 1, y: 2 }, P { x: 3, y: 4 }];
    let r1: i32 = v.iter().fold(0, |a, p| a + p.x + p.y);
    let a: Vec<P> = vec![P { x: 1, y: 0 }, P { x: 2, y: 0 }];
    let b: Vec<P> = vec![P { x: 10, y: 0 }, P { x: 20, y: 0 }];
    let mut r2: i32 = 0;
    for (p, q) in a.iter().zip(b.iter()) { r2 += p.x * q.x; }
    r1 + r2 + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_fzn_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fzn.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "60 60",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn systemtime_duration_since_sprachfeature() {
    let src = r#"
use std::time::{Duration, SystemTime, UNIX_EPOCH};
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let t = UNIX_EPOCH + Duration::from_secs(5);
    let mut r: i32 = 0;
    if t.duration_since(UNIX_EPOCH).is_ok() { r += 1; }
    if UNIX_EPOCH.duration_since(t).is_err() { r += 2; }
    if let Ok(d) = t.duration_since(UNIX_EPOCH) { r += d.as_secs() as i32; }
    let d = UNIX_EPOCH.duration_since(UNIX_EPOCH);
    if d.is_ok() { r += 8; }
    if let Ok(z) = d { r += z.as_secs() as i32; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_st_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("st.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "16 16",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn path_api_sprachfeature() {
    let src = r#"
use std::path::Path;
fn parts(p: &str) -> i32 {
    let path: &Path = Path::new(p);
    let mut r: i32 = 0;
    if let Some(name) = path.file_name() { if name == "b.txt" { r += 1; } }
    if let Some(ext) = path.extension() { if ext == "txt" { r += 2; } }
    if let Some(stem) = path.file_stem() { if stem == "b" { r += 4; } }
    let mut cnt: i32 = 0;
    for comp in path.components() { let _ = comp; cnt += 1; }
    r + cnt
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: &Path = Path::new("/tmp/a/b.txt");
    let mut r: i32 = parts("/tmp/a/b.txt");
    if let Some(q) = p.parent() { if q == "/tmp/a" { r += 8; } }
    if p.starts_with("/tmp") { r += 16; }
    if p.file_stem().is_some() { r += 32; }
    let p2: &Path = Path::new("a/b/c.txt");
    let nm = p2.file_name().unwrap_or_default().to_string_lossy();
    r + nm.len() as i32 + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_path_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("path.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "72 72",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn ffi_strict_export_ablehnung() {
    let bad = "#![deny(improper_ctypes_definitions)]\n#[no_mangle]\npub extern \"C\" fn ffi(o: Option<i32>) -> i32 { o.unwrap_or(0) }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n * 0 }\n";
    let e = compiler::compile(bad).expect_err("muss abgelehnt werden");
    assert!(e.msg.contains("FFI-sicherer"), "{}", e.msg);
    let bad2 = "#![deny(improper_ctypes_definitions)]\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> Result<i32, i32> { Ok(n) }\n";
    let e2 = compiler::compile(bad2).expect_err("Result-export muss abgelehnt werden");
    assert!(e2.msg.contains("Result<...>"), "{}", e2.msg);
    let good = "#[no_mangle]\npub extern \"C\" fn ffi(s: String) -> i32 { s.len() as i32 }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n * 0 }\n";
    compiler::compile(good).expect("ohne deny-attribut ok");
}

#[test]
fn map_err_und_ok_or_else_ketten() {
    let src = r#"
fn f(n: i32) -> Result<i32, i32> { if n < 0 { return Err(1); } Ok(n) }
fn g(n: i32) -> Result<i32, i32> {
    let v: i32 = f(n).map_err(|e| e + 10)?;
    Ok(v * 2)
}
fn h(n: i32) -> Option<i32> { if n > 0 { Some(n) } else { None } }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let res = g(n);
    if let Ok(v) = res { r += v; }
    if let Err(e) = res { r -= e; }
    let w: i32 = h(n).ok_or_else(|| 42).unwrap_or(0);
    r + w
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c11c_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c11c.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "15 -11",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn continue_split_und_char_pred_literal() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("aa\n\nbb");
    let mut r: i32 = 0;
    for line in s.lines() {
        if line.len() == 0 { continue; }
        r += line.len() as i32;
    }
    let t: String = String::from("a,b,,c");
    for part in t.split(',') {
        if part.len() == 0 { continue; }
        r += 1;
    }
    let c: char = ' ';
    if c.is_whitespace() { r += 1; }
    if 'x'.is_ascii_alphabetic() { r += 2; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w9_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w9.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "10 10",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_str_vergleich_und_bytes_iter() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("alpha=beta");
    let mut r: i32 = 0;
    if s.as_str().get(0..5) == Some("alpha") { r += 1; }
    if s.as_str().strip_prefix("alpha") == Some("=beta") { r += 2; }
    if s.get(0..2) != Some("zz") { r += 4; }
    let b = s.as_bytes();
    for x in b.iter() { r += (*x as i32) % 3; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w10_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w10.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "20 20",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_parse_und_elem_field_compound() {
    let src = r#"
struct Row { sum: i32, count: i32 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<Row> = Vec::new();
    v.push(Row { sum: 1, count: 1 });
    v[0].sum += n;
    v[0].count += 1;
    let s: String = String::from("42");
    let x: i32 = s.parse().unwrap_or(-1);
    let t: String = String::from("3.5");
    let y: f64 = t.parse().unwrap_or(0.0);
    v[0].sum + v[0].count + x + (y * 2.0) as i32
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w11_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w11.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(3),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "55 49",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn matches_guard_range_und_cfg_arm() {
    let src = r#"
enum E { A(i32), B }
macro_rules! is_pos {
    ($p:pat) => { matches!(5, $p) };
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let e = E::A(n + 5);
    let mut r: i32 = 0;
    if matches!(e, E::A(x) if x > 3) { r += 1; }
    if matches!(e, E::B) { r += 2; }
    if is_pos!(1..=9) { r += 4; }
    if is_pos!(10..=20) { r += 8; }
    match n {
        #[cfg(unix)]
        1 => { r += 16; }
        #[cfg(not(unix))]
        1 => { r += 32; }
        _ => { r += 64; }
    }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w12_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w12.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(1)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "69 37",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn clone_feld_und_at_range() {
    let src = r#"
#[derive(Clone)]
struct Row { name: String }
enum E { A(i32), B }
fn f(e: E) -> i32 {
    match e {
        E::A(x @ 1..=3) => x * 10,
        E::A(_) => 0,
        E::B => 7,
    }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut rows: Vec<Row> = Vec::new();
    rows.push(Row { name: String::from("abc") });
    let name: String = rows[0].clone().name;
    name.len() as i32 + f(E::A(2)) + f(E::A(9)) * 100 + f(E::B) * 10000 + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w13_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w13.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "70023 70023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn repr_und_await_ablehnung() {
    let bad = "#[repr(align(3))]\nstruct P { a: i32 }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n * 0 }\n";
    assert!(compiler::compile(bad).is_err(), "align(3) muss abgelehnt werden");
    let bad2 = "#[repr(transparent)]\nstruct S { a: i32, b: i32 }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n * 0 }\n";
    assert!(compiler::compile(bad2).is_err(), "transparent+2 felder muss abgelehnt werden");
    let bad3 = "fn f() -> i32 { let x = async { 1 }; x.await }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { f() + n * 0 }\n";
    assert!(compiler::compile(bad3).is_err(), "await in sync-fn muss abgelehnt werden");
    let good = "#[repr(C)]\nstruct S { a: i32, b: i32 }\n#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { let s = S { a: n, b: 2 }; s.a + s.b }\n";
    let w = compiler::compile(good).expect("repr(C) ok");
    assert!(!w.is_empty());
}

#[test]
fn string_replace_leeres_muster() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s: String = String::from("ab");
    let t: String = s.replace("", "-");
    let mut r: i32 = 0;
    if t == "-a-b-" { r += 1; }
    if t.len() == 5 { r += 2; }
    let u: String = String::from("x").replace("", "::");
    if u == "::x::" { r += 4; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w15_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w15.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7 7",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn tuple_rueckgabe_mit_string() {
    let src = r#"
fn pair(n: i32) -> (String, String) {
    (format!("a{}", n), format!("b{}", n))
}
fn mixed(n: i32) -> (String, i32) {
    (format!("x{}", n), n + 7)
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: (String, String) = pair(n);
    let q: (String, i32) = mixed(n);
    p.0.len() as i32 + p.1.len() as i32 + q.0.len() as i32 * 10 + q.1
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w16_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w16.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "36 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn entry_or_default_compound() {
    let src = r#"
use std::collections::{BTreeMap, HashMap};
fn bump() -> i32 {
    let mut m: BTreeMap<String, i32> = BTreeMap::new();
    let mut keys: Vec<String> = Vec::new();
    keys.push(String::from("a"));
    keys.push(String::from("b"));
    keys.push(String::from("a"));
    let mut i: usize = 0;
    while i < keys.len() {
        *m.entry(keys[i].clone()).or_default() += 1;
        i += 1;
    }
    let mut r: i32 = 0;
    for (k, v) in &m { r = r * 10 + *v; }
    r
}
fn mixed(n: i32) -> i32 {
    let mut h: HashMap<String, i32> = HashMap::new();
    *h.entry(String::from("x")).or_insert(5) += n;
    *h.entry(String::from("x")).or_default() += 1;
    let mut out: i32 = -1;
    if let Some(v) = h.get(&String::from("x")) { out = *v; }
    out
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { bump() * 100 + mixed(n) + n * 0 }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w17_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w17.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(3),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2109 2106",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn closure_lokale_mit_capture() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let k: i32 = n + 1;
    let f = |x: i32| x + k;
    let g = |a: i32, b: i32| a * b + k;
    let h = |x: i32| x * x + x;
    f(2) * 10000 + g(3, 4) * 100 + h(3)
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w18_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w18.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "81812 31312",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn nested_macro_repetition() {
    let src = r#"
macro_rules! flat {
    ($($($x:expr),*);*) => {{
        let mut s = 0;
        $( $( s += $x; )* )*
        s
    }};
}
macro_rules! nums {
    ($($($x:expr),*);*) => { vec![$($( $x, )*)*] };
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: Vec<i32> = nums!(1, 2; 3, 4);
    flat!(1, 2; 3, 4) + v[0] + v[1] + v[2] + v[3] + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w19_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w19.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "20 20",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn async_await_positionen() {
    let src = r#"
async fn add(a: i32, b: i32) -> i32 { a + b }
async fn pair(v: i32) -> (i32, i32) { (v, v * 2) }
struct P { x: i32, y: i32 }
async fn mk(v: i32) -> P { P { x: v, y: v * 2 } }
async fn two(n: i32) -> Result<i32, i32> { if n < 0 { Err(1) } else { Ok(n + 1) } }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = block_on(async { let p: P = mk(n).await; p.x + p.y });
    r += block_on(async { let (a, b) = pair(n).await; a + b });
    r += block_on(async {
        let v: i32 = add(n, 2).await;
        match v { 0 => 10, x if x < 0 => -1, x => x }
    });
    r += block_on(async {
        let mut s: i32 = 0;
        if two(n).await.is_ok() { s += 5; }
        s
    });
    r += block_on(async {
        let mut s2: i32 = 0;
        loop {
            s2 += add(1, 1).await;
            if s2 > 5 { break add(n, 1).await; }
        }
    });
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w20_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w20.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "48 8",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn bsearch_und_string_with_capacity() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s = String::with_capacity(8);
    let chunk = String::from("ab");
    let mut k: i32 = 0;
    while k < 3 {
        s.push_str(&chunk);
        k += 1;
    }
    let v: Vec<i32> = vec![1, 3, 5, 7, 9];
    let w: Vec<String> = vec![String::from("aa"), String::from("bb"), String::from("cc")];
    let mut r: i32 = s.len() as i32;
    if v.binary_search(&5) == Ok(2) { r += 1; }
    if v.binary_search(&4) == Err(2) { r += 2; }
    if v.binary_search(&2).is_err() { r += 4; }
    if let Ok(idx) = v.binary_search(&7) { r += idx as i32; }
    if w.binary_search(&String::from("bb")) == Ok(1) { r += 8; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w21_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w21.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "24 24",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn checked_und_wrapping_literale() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if n.checked_add(1).is_some() { r += 1; }
    if i32::MAX.checked_add(1).is_none() { r += 2; }
    if i32::MIN.checked_sub(1).is_none() { r += 4; }
    if i32::MAX.wrapping_add(1) == i32::MIN { r += 8; }
    if i32::MAX.saturating_add(10) == i32::MAX { r += 16; }
    if i32::MIN.saturating_sub(10) == i32::MIN { r += 32; }
    if n.wrapping_mul(0) == 0 { r += 64; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w22_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w22.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn wrapping_shifts_i32_i64() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a = i64::MIN;
    let mut r: i32 = 0;
    if a.wrapping_shl(1) == 0 { r += 1; }
    if a.wrapping_shr(63) == -1 { r += 2; }
    if (1i64 << 63) == i64::MIN { r += 4; }
    if a.wrapping_shl(64) == i64::MIN { r += 8; }
    if a.wrapping_shr(64) == i64::MIN { r += 16; }
    let b: i32 = i32::MIN;
    if b.wrapping_shl(1) == 0 { r += 32; }
    if i32::MAX.wrapping_shr(1) == 1073741823 { r += 64; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w23_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w23.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_filter_map_kette() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let o = Some(n);
    let a: i32 = o.filter(|x| *x > 0).map(|x| x * 2).unwrap_or(-1);
    let b: i32 = o.map(|x| x * 2).filter(|x| *x > 4).unwrap_or(-1);
    let d: i32 = o.filter(|x| *x > 0).map(|x| x * 2).filter(|x| *x > 4).unwrap_or(-1);
    a + b * 10 + d * 100
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w24_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w24.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1110 -111",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn c11_error_adapters_rustc_parity() {
    let src = r#"fn half(x: i32) -> Option<i32> {
    if x % 2 == 0 { Some(x / 2) } else { None }
}

fn f(n: i32) -> Result<i32, i32> {
    if n < 0 { Err(1) } else { Ok(n) }
}

fn chain_map_err(n: i32) -> Result<i32, i32> {
    let v: i32 = f(n).map_err(|e| e + 10)?;
    Ok(v * 2)
}

fn chain_ok_or_else(o: Option<i32>) -> Result<i32, i32> {
    let v: i32 = o.ok_or_else(|| 42)?;
    Ok(v + 1)
}

fn chain_ok_or(n: i32) -> Result<i32, i32> {
    let o: Option<i32> = if n > 0 { Some(n) } else { None };
    let v: i32 = o.ok_or(-7)?;
    Ok(v * 3)
}

fn tail_ok_or_map_err(n: i32) -> Result<i32, i32> {
    let o: Option<i32> = if n > 0 { Some(n) } else { None };
    o.ok_or(-1).map_err(|e| e * 2)
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    match chain_map_err(n) {
        Ok(v) => { r += v; }
        Err(e) => { r += e * 100; }
    }
    let oo: Option<i32> = if n > 3 { Some(n) } else { None };
    match chain_ok_or_else(oo) {
        Ok(v) => { r += v * 1000; }
        Err(e) => { r += e * 10000; }
    }
    match chain_ok_or(n) {
        Ok(v) => { r += v * 100000; }
        Err(e) => { r += e * 1000000; }
    }
    match tail_ok_or_map_err(n) {
        Ok(v) => { r += v * 10000000; }
        Err(e) => { r += e * 100000000; }
    }
    let mut o: Option<i32> = Some(n);
    if let Some(v) = o.filter(|x| *x > 2) { r += v * 10; }
    if let Some(v) = o.and_then(half) { r += v * 1000000000; }
    let t: Option<i32> = o.take();
    if let Some(v) = t { r += v; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_c11par_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("c11par.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(2),e.run(-3),e.run(1)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "51506065 1021020006 -206578903 10720003",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_ok_or_map_err_kette() {
    let src = r#"
fn get(n: i32) -> Result<i32, i32> {
    let o = if n > 0 { Some(n) } else { None };
    o.ok_or(-1).map_err(|e| e * 2)
}
fn get2(n: i32) -> Result<i32, i32> {
    let o = if n > 2 { Some(n) } else { None };
    o.ok_or(-7)
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let a = get(n);
    match a { Ok(v) => { r += v; }, Err(e) => { r += e * 100; } }
    let b = get2(n);
    match b { Ok(v) => { r += v * 1000; }, Err(e) => { r += e * 10000; } }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w25_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w25.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(-3),e.run(1)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "5005 -70200 -69999",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_take_filter_map() {
    let src = r#"
fn take_sum(n: i32) -> i32 {
    let mut o = Some(n);
    let t = o.take();
    let r = t.filter(|x| *x > 0).map(|x| x + 1).unwrap_or(-1);
    if o.is_none() { r } else { -100 }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { take_sum(n) + n * 0 }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w26_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w26.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(-3),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6 -1 -1",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn trim_split_und_case() {
    let src = r#"
fn trims(n: i32) -> i32 {
    let s = "  1,2, 3 ,4  ";
    let mut sum: i32 = 0;
    for part in s.trim().split(',') {
        let p = part.trim();
        if p == "1" { sum += 1; } else if p == "2" { sum += 2; } else if p == "3" { sum += 3; } else if p == "4" { sum += 4; }
    }
    sum + n * 0
}
fn upper(n: i32) -> i32 {
    let s = " ab ";
    let u = s.trim().to_uppercase();
    if u == "AB" { 5 } else { -5 + n * 0 }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { trims(n) * 10 + upper(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w27_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w27.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "105 105",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn repr_c_pointer_layout() {
    let src = r#"
#[repr(C)]
struct Mixed { a: u8, b: i32, c: u16, d: u8 }
#[repr(C)]
struct Pair { x: u8, y: u8 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let m = Mixed { a: 1, b: 2, c: 3, d: 4 };
    let mut r: i32 = 0;
    if std::mem::size_of_val(&m) == 12 { r += 1; }
    if std::mem::align_of_val(&m) == 4 { r += 2; }
    if std::mem::offset_of!(Mixed, b) == 4 { r += 4; }
    if std::mem::offset_of!(Mixed, c) == 8 { r += 8; }
    if std::mem::offset_of!(Mixed, d) == 10 { r += 16; }
    let p = Pair { x: 1, y: 2 };
    if std::mem::size_of_val(&p) == 2 { r += 32; }
    if std::mem::align_of_val(&p) == 1 { r += 64; }
    if std::mem::offset_of!(Pair, y) == 1 { r += 128; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w28_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w28.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_to_bits_from_bits() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if (1.5f64).to_bits() == 0x3FF8_0000_0000_0000 { r += 1; }
    if f64::from_bits(0x3FF8_0000_0000_0000) == 1.5 { r += 2; }
    if (-0.0f64).to_bits() == 0x8000_0000_0000_0000 { r += 4; }
    if (1.5f32).to_bits() == 0x3FC00000 { r += 8; }
    if f32::from_bits(0x3FC00000) == 1.5 { r += 16; }
    let f: f32 = -2.5;
    if f32::from_bits(f.to_bits()) == f { r += 32; }
    let d: f64 = 3.25;
    if f64::from_bits(d.to_bits()) == d { r += 64; }
    let z: f64 = 0.0;
    if z.to_bits() == 0 { r += 128; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w29_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w29.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn utf8_bytes_chars_und_case() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s = "aé漢";
    let a = "Ä";
    let k = "漢";
    let mut r: i32 = 0;
    if s.len() == 6 { r += 1; }
    if s.chars().count() == 3 { r += 2; }
    if s.chars().next() == Some('a') { r += 4; }
    if "é".chars().count() == 1 { r += 8; }
    if "Hello".to_uppercase() == "HELLO" { r += 16; }
    if "ÄÖÜ".to_lowercase() == "äöü" { r += 32; }
    if "äöü".to_uppercase() == "ÄÖÜ" { r += 64; }
    if "".chars().count() == 0 { r += 128; }
    if a.len() == 2 { r += 256; }
    if k.chars().count() == 1 { r += 512; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w30_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w30.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn dyn_dispatch_vtable() {
    let src = r#"
trait Shape {
    fn area(&self) -> i32;
}

struct A { id: i32 }
struct B { id: i32 }

impl Shape for A {
    fn area(&self) -> i32 { 11 }
}

impl Shape for B {
    fn area(&self) -> i32 { 22 }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a = A { id: 0 };
    let b = B { id: 0 };
    let s: &dyn Shape = if n > 0 { &a } else { &b };
    let t: &dyn Shape = if n < 0 { &b } else { &a };
    let c = A { id: 0 };
    let u: &dyn Shape = &c;
    s.area() + t.area() * 10 + u.area() * 100 + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w31_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w31.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7),e.run(-7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1232 1221 1342",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn dyn_dispatch_widened_layout_runs() {
    let src = r#"
trait T { fn f(&self) -> i32; }
struct P { a: i32 }
struct Q { a: i32, b: i32 }
impl T for P { fn f(&self) -> i32 { 1 } }
impl T for Q { fn f(&self) -> i32 { 2 } }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = P { a: 0 };
    let q = Q { a: 0, b: 0 };
    let s: &dyn T = if n > 0 { &p } else { &q };
    s.f() + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("widened dyn layout");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w68w_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w68w.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(1)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2 1",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn fs_error_result_match() {
    let src = r#"
use std::fs;
use std::io::ErrorKind;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    match fs::read_to_string("prep_d7_missing.txt") {
        Ok(_) => {}
        Err(e) => {
            r += 1;
            if e.kind() == ErrorKind::NotFound {
                r += 2;
            }
            if !e.to_string().is_empty() {
                r += 4;
            }
            if e.to_string().len() >= 1 {
                r += 8;
            }
        }
    }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w32_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w32.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "13 13",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn fs_error_ok_bind_lehnt_ab() {
    let src = r#"
use std::fs;
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    match fs::read_to_string("x.txt") {
        Ok(s) => { r = s.len() as i32; }
        Err(_) => {}
    }
    r + n * 0
}
"#;
    let e = compiler::compile(src).expect_err("Ok-bind muss abgelehnt werden");
    assert!(e.msg.contains("Ok(_)"), "msg: {}", e.msg);
}

#[test]
fn raw_ptr_copy_arrays() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let src: [i32; 4] = [1, 2, 3, 4];
    let mut dst: [i32; 4] = [0; 4];
    let ps: *const i32 = src.as_ptr();
    let pd: *mut i32 = dst.as_mut_ptr();
    unsafe {
        std::ptr::copy_nonoverlapping(ps, pd, 4);
    }
    let mut r: i32 = 0;
    if dst == [1, 2, 3, 4] { r += 1; }
    if dst[0] + dst[3] == 5 { r += 2; }
    let mut v: [i32; 4] = [1, 2, 3, 4];
    let p: *mut i32 = v.as_mut_ptr();
    unsafe {
        std::ptr::copy(p, p.add(1), 3);
    }
    if v == [1, 1, 2, 3] { r += 4; }
    if v[3] == 3 { r += 8; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w33_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w33.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "15 15",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn box_raw_roundtrip_i32() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: Box<i32> = Box::new(n + 3);
    let p: *mut i32 = Box::into_raw(b);
    let q: Box<i32> = unsafe { Box::from_raw(p) };
    let r: i32 = *q;
    let b2: Box<i32> = Box::new(2);
    let p2: *mut i32 = Box::into_raw(b2);
    unsafe {
        *p2 = 9;
    }
    let q2: Box<i32> = unsafe { Box::from_raw(p2) };
    let r2: i32 = *q2;
    r + r2 * 10 + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w34_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w34.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "93 100",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn box_raw_i64_deref_compound() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: Box<i64> = Box::new(1234567890123);
    let p: *mut i64 = Box::into_raw(b);
    let mut r: i32 = 0;
    unsafe {
        if *p == 1234567890123 { r += 1; }
        *p += 1;
        if *p == 1234567890124 { r += 2; }
    }
    let q: Box<i64> = unsafe { Box::from_raw(p) };
    if *q == 1234567890124 { r += 4; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w35_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w35.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7 7",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn addr_cast_chain_writeback() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut x: i32 = 5;
    let p: *const i32 = &x as *const i32;
    let a: usize = p as usize;
    let q: *const i32 = a as *const i32;
    let mut r: i32 = 0;
    if unsafe { *q } == 5 { r += 1; }
    let m: *mut i32 = &mut x as *mut i32;
    unsafe { *m = 9; }
    if x == 9 { r += 2; }
    let mut y: i64 = 7;
    let pm: *mut i64 = &mut y as *mut i64;
    unsafe { *pm += 3; }
    if y == 10 { r += 4; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w36_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w36.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7 7",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn box_raw_nested_i32() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: Box<Box<i32>> = Box::new(Box::new(7));
    let p: *mut Box<i32> = Box::into_raw(b);
    let q: Box<Box<i32>> = unsafe { Box::from_raw(p) };
    let v: i32 = **q;
    let b2: Box<Box<i64>> = Box::new(Box::new(41));
    let p2: *mut Box<i64> = Box::into_raw(b2);
    let q2: Box<Box<i64>> = unsafe { Box::from_raw(p2) };
    let v2: i64 = **q2;
    v + (v2 as i32) + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w37_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w37.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "48 48",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn box_raw_slice_array() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: Box<[i32; 3]> = Box::new([1, 2, 3]);
    let p: *mut [i32; 3] = Box::into_raw(b);
    let q: Box<[i32; 3]> = unsafe { Box::from_raw(p) };
    let mut r: i32 = 0;
    if q[0] == 1 { r += 1; }
    if q[1] == 2 { r += 2; }
    if q[2] == 3 { r += 4; }
    let b2: Box<[i64; 2]> = Box::new([1234567890123, 7]);
    let p2: *mut [i64; 2] = Box::into_raw(b2);
    let q2: Box<[i64; 2]> = unsafe { Box::from_raw(p2) };
    if q2[0] == 1234567890123 { r += 8; }
    if q2[1] == 7 { r += 16; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w38_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w38.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn ptr_copy_struct_arrays() {
    let src = r#"
#[repr(C)]
#[derive(Clone, Copy)]
pub struct P { pub x: i32, pub y: i32 }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let src: [P; 3] = [P { x: 1, y: 2 }, P { x: 3, y: 4 }, P { x: 5, y: 6 }];
    let mut dst: [P; 3] = [P { x: 0, y: 0 }; 3];
    let ps: *const P = unsafe { src.as_ptr().add(1) };
    let pd: *mut P = dst.as_mut_ptr();
    unsafe { std::ptr::copy_nonoverlapping(ps, pd, 2); }
    let mut r: i32 = 0;
    if dst[0].x == 3 && dst[0].y == 4 { r += 1; }
    if dst[1].x == 5 && dst[1].y == 6 { r += 2; }
    if dst[2].x == 0 && dst[2].y == 0 { r += 4; }
    let mut dst2: [P; 2] = [P { x: 0, y: 0 }; 2];
    let p2: *const P = src.as_ptr();
    let d2: *mut P = dst2.as_mut_ptr();
    unsafe { std::ptr::copy_nonoverlapping(p2, d2, 2); }
    if dst2[0].x == 1 && dst2[1].y == 4 { r += 8; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w39_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w39.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "15 15",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn ffi_export_ptr_return() {
    let src = r#"
#[no_mangle]
pub extern "C" fn make_ptr() -> *mut i32 {
    Box::into_raw(Box::new(7))
}

#[no_mangle]
pub extern "C" fn make_ptr64() -> *mut i64 {
    Box::into_raw(Box::new(1234567890123))
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: *mut i32 = make_ptr();
    let v: i32 = unsafe { *p };
    let q: *mut i64 = make_ptr64();
    let w: i64 = unsafe { *q };
    let mut r: i32 = 0;
    if v == 7 { r += 1; }
    if w == 1234567890123 { r += 2; }
    unsafe { *p = 9; }
    if unsafe { *p } == 9 { r += 4; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w40_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w40.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7 7",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn ffi_ptr_param_field_deref() {
    let src = r#"
#[repr(C)]
pub struct Pair { pub a: i32, pub b: i32 }

#[no_mangle]
pub extern "C" fn pair_sum(p: *const Pair) -> i32 {
    unsafe { (*p).a + (*p).b }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = Pair { a: 3, b: 4 };
    let mut r: i32 = 0;
    if pair_sum(&p) == 7 { r += 1; }
    let pp: *const Pair = &p;
    if std::mem::size_of_val(&pp) == std::mem::size_of_val(&0usize) { r += 2; }
    let q = Pair { a: 10, b: 20 };
    if pair_sum(&q) == 30 { r += 4; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w41_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w41.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7 7",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn mut_ref_ptr_read_write() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut x: i32 = 5;
    let p: *mut i32 = &mut x;
    let mut r: i32 = 0;
    unsafe {
        if *p == 5 { r += 1; }
        *p = 7;
        if *p == 7 { r += 2; }
    }
    if x == 7 { r += 4; }
    unsafe {
        p.write(11);
    }
    if x == 11 { r += 8; }
    if unsafe { p.read() } == 11 { r += 16; }
    let mut y: i64 = 1234567890123;
    let q: *mut i64 = &mut y;
    unsafe { *q += 1; }
    if y == 1234567890124 { r += 32; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w42_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w42.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chain_ptr_add_store() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: [i32; 3] = [10, 20, 30];
    let p: *mut i32 = v.as_mut_ptr();
    let mut r: i32 = 0;
    unsafe {
        if *p.add(1) == 20 { r += 1; }
        *p.add(1) = 21;
        if *p.offset(1) == 21 { r += 2; }
    }
    if v[1] == 21 { r += 4; }
    let b: Box<[i64; 3]> = Box::new([5, 6, 7]);
    let q: *mut i64 = Box::into_raw(b) as *mut i64;
    unsafe {
        *q.add(2) = 70;
        if *q.offset(2) == 70 { r += 8; }
        if *q.add(1) == 6 { r += 16; }
    }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w43_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w43.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn ptr_null_swap_offset_from() {
    let src = r#"
#[repr(C)]
pub struct P { pub x: i32, pub y: i32 }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p: *const i32 = std::ptr::null();
    let q: *mut i32 = std::ptr::null_mut();
    let mut r: i32 = 0;
    if p.is_null() && q.is_null() { r += 1; }
    let mut a: i32 = 1;
    let mut b: i32 = 2;
    let pa: *mut i32 = &mut a;
    let pb: *mut i32 = &mut b;
    unsafe { std::ptr::swap(pa, pb); }
    if a == 2 && b == 1 { r += 2; }
    let arr: [i32; 3] = [10, 20, 30];
    let s: *const i32 = arr.as_ptr();
    let e: *const i32 = s.wrapping_add(2);
    unsafe {
        if e.offset_from(s) == 2 { r += 4; }
        if *s.wrapping_offset(1) == 20 { r += 8; }
    }
    let mut u = P { x: 1, y: 2 };
    let mut v = P { x: 3, y: 4 };
    let pu: *mut P = &mut u;
    let pv: *mut P = &mut v;
    unsafe { std::ptr::swap(pu, pv); }
    if u.x == 3 && u.y == 4 && v.x == 1 && v.y == 2 { r += 16; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w44_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w44.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn box_struct_drop_at_scope_end() {
    let src = r#"
static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D {
    fn drop(&mut self) {
        unsafe { ORDER = ORDER * 10 + self.id; }
    }
}
#[no_mangle]
pub extern "C" fn order() -> i32 { unsafe { ORDER } }
fn inner(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    let b: Box<D> = Box::new(D { id: 1 });
    let p: *mut D = Box::into_raw(b);
    let _q: Box<D> = unsafe { Box::from_raw(p) };
    let r: i32 = unsafe { ORDER };
    r + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: i32 = inner(n);
    let o: i32 = order();
    r * 10 + o
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w45_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w45.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1 1",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn box_nested_struct_single_drop() {
    let src = r#"
static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D {
    fn drop(&mut self) {
        unsafe { ORDER = ORDER * 10 + self.id; }
    }
}
#[no_mangle]
pub extern "C" fn order() -> i32 { unsafe { ORDER } }
fn inner(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    let b: Box<Box<D>> = Box::new(Box::new(D { id: 1 }));
    let raw: *mut Box<D> = Box::into_raw(b);
    let back: Box<Box<D>> = unsafe { Box::from_raw(raw) };
    let r: i32 = unsafe { ORDER };
    let _keep = back;
    r + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: i32 = inner(n);
    let o: i32 = order();
    r * 10 + o
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w46_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w46.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1 1",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn repr_layout_and_negative_ptr_offset() {
    let src = r#"
#[repr(C, align(16))]
pub struct A16 { pub x: i32 }
#[repr(C)]
pub struct Outer { pub a: A16, pub y: i32 }
#[repr(C)]
pub struct Scalars { pub a: u8, pub b: i32, pub c: u16, pub d: u8 }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if std::mem::size_of::<A16>() == 16 { r += 1; }
    if std::mem::align_of::<A16>() == 16 { r += 2; }
    if std::mem::offset_of!(Outer, y) == 16 { r += 4; }
    if std::mem::size_of::<[A16; 2]>() == 32 { r += 8; }
    if std::mem::size_of::<Scalars>() == 12 && std::mem::align_of::<Scalars>() == 4 { r += 16; }
    let mut v: [i32; 3] = [10, 20, 30];
    let p: *mut i32 = v.as_mut_ptr();
    unsafe {
        let q = p.add(2);
        let q2 = q.offset(-1);
        if *q2 == 20 { r += 32; }
        *q2 = 21;
    }
    if v[1] == 21 { r += 64; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w47_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w47.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn repr_c_enum_layout_intrinsics() {
    let src = r#"
#[repr(C)]
pub enum E { A, B(u32), C }
#[repr(C)]
pub enum L { X, Y(i64) }
#[repr(C)]
pub struct S { pub e: E, pub n: i32 }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if std::mem::size_of::<E>() == 8 { r += 1; }
    if std::mem::align_of::<E>() == 4 { r += 2; }
    if std::mem::size_of::<L>() == 16 { r += 4; }
    if std::mem::align_of::<L>() == 8 { r += 8; }
    if std::mem::size_of::<S>() == 16 { r += 16; }
    let e = E::B(n as u32 + 5);
    match e {
        E::B(v) => { if v == n as u32 + 5 { r += 32; } }
        _ => {}
    }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w48_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w48.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "47 47",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn transmute_same_size_scalars() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: u32 = 0xFFFF_FFFF;
    let b: i32 = unsafe { std::mem::transmute::<u32, i32>(a) };
    let mut r: i32 = 0;
    if b == -1 { r += 1; }
    let f: f32 = 1.0;
    let bits: u32 = unsafe { std::mem::transmute::<f32, u32>(f) };
    if bits == 0x3F80_0000 { r += 2; }
    let back: f32 = unsafe { std::mem::transmute::<u32, f32>(bits) };
    if back == 1.0 { r += 4; }
    let d: f64 = 2.0;
    let db: i64 = unsafe { std::mem::transmute::<f64, i64>(d) };
    let dback: f64 = unsafe { std::mem::transmute::<i64, f64>(db) };
    if dback == 2.0 { r += 8; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w49_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w49.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "15 15",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn le_bytes_and_byteswap() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: [u8; 4] = [1, 2, 3, 4];
    let v = u32::from_le_bytes(b);
    let mut r: i32 = 0;
    if v == 0x0403_0201 { r += 1; }
    let w: u32 = 0x0403_0201;
    let out = w.to_le_bytes();
    if out[0] == 1 && out[3] == 4 { r += 2; }
    if 0x0102_0304u32.swap_bytes() == 0x0403_0201 { r += 4; }
    let x: i64 = 0x0807_0605_0403_0201;
    let xb = x.to_le_bytes();
    if xb[0] == 1 && xb[7] == 8 { r += 8; }
    if x.swap_bytes() == 0x0102_0304_0506_0708 { r += 16; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w50_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w50.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn repr_c_union_aliasing_layout() {
    let src = r#"
#[repr(C)]
union U {
    a: i32,
    b: u32,
}
#[repr(C)]
union M {
    x: i64,
    y: f64,
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    if std::mem::size_of::<U>() == 4 { r += 1; }
    if std::mem::align_of::<U>() == 4 { r += 2; }
    let mut u = U { a: 7 };
    let x: i32 = unsafe { u.a };
    if x == 7 { r += 4; }
    unsafe {
        u.b = 9;
        if u.b == 9 { r += 8; }
    }
    if std::mem::size_of::<M>() == 8 { r += 16; }
    if std::mem::align_of::<M>() == 8 { r += 32; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w51_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w51.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn struct_ptr_read_unaligned() {
    let src = r#"
#[repr(C)]
#[derive(Clone, Copy)]
pub struct P { pub x: i32, pub y: i32 }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let buf: [u8; 8] = [1, 0, 0, 0, 2, 0, 0, 0];
    let p: *const P = buf.as_ptr() as *const P;
    let v = unsafe { p.read_unaligned() };
    let mut r: i32 = 0;
    if v.x == 1 { r += 1; }
    if v.y == 2 { r += 2; }
    let words: [i32; 2] = [0x00000007, 0x00000009];
    let q: *const P = words.as_ptr() as *const P;
    let w = unsafe { q.read() };
    if w.x == 7 && w.y == 9 { r += 4; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w52_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w52.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7 7",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn fnptr_indirect_calls() {
    let src = r#"
extern "C" fn inc(a: i32) -> i32 { a + 1 }
extern "C" fn dbl(a: i32) -> i32 { a * 2 }

pub extern "C" fn apply(f: extern "C" fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

pub extern "C" fn apply2(f: extern "C" fn(i32, i32) -> i32, a: i32, b: i32) -> i32 {
    f(a, b)
}

extern "C" fn add(a: i32, b: i32) -> i32 { a + b }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let f: extern "C" fn(i32) -> i32 = if n > 0 { inc } else { dbl };
    let mut r: i32 = f(n);
    if apply(inc, 10) == 11 { r += 100; }
    if apply(dbl, 10) == 20 { r += 200; }
    if apply2(add, 3, 4) == 7 { r += 400; }
    let g: extern "C" fn(i32) -> i32 = if n > 2 { dbl } else { inc };
    r + g(5) + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w53_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w53.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(1),e.run(5)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "708 716",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn fnptr_returns() {
    let src = r#"
extern "C" fn inc(a: i32) -> i32 { a + 1 }
extern "C" fn dbl(a: i32) -> i32 { a * 2 }

pub extern "C" fn choose(n: i32) -> extern "C" fn(i32) -> i32 {
    if n > 0 { inc } else { dbl }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let f = choose(n);
    let g: extern "C" fn(i32) -> i32 = choose(-n);
    f(n + 3) + g(n + 3) * 10 + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w54_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w54.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(2),e.run(-2)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "106 22",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn fnptr_arrays_indirect() {
    let src = r#"
extern "C" fn inc(a: i32) -> i32 { a + 1 }
extern "C" fn dbl(a: i32) -> i32 { a * 2 }
extern "C" fn neg(a: i32) -> i32 { -a }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let fns: [extern "C" fn(i32) -> i32; 3] = [inc, dbl, neg];
    let idx: usize = if n < 0 { 0 } else { if n == 0 { 2 } else { 1 } };
    let f = fns[idx];
    let g: extern "C" fn(i32) -> i32 = fns[2];
    f(n) + g(4) * 100 + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w55_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w55.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(-3),e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-402 -400 -386",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn packed_struct_read_and_unaligned_ref_rejected() {
    let ok_src = r#"
#[repr(packed)]
pub struct P { pub a: u32, pub b: u8 }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = P { a: 7, b: 2 };
    (p.a as i32) + (p.b as i32) * 100 + n * 0
}
"#;
    let wasm = compiler::compile(ok_src).expect("packed-read compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w56_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w56.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(5)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "207 207",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let bad_src = r#"
#[repr(packed)]
pub struct P { pub a: u32, pub b: u8 }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let p = P { a: 1, b: 2 };
    let r: &u32 = &p.a;
    (*r as i32) + n * 0
}
"#;
    let e = compiler::compile(bad_src).expect_err("E0793 erwartet");
    assert!(
        format!("{:?}", e).contains("E0793"),
        "fehlermeldung: {:?}",
        e
    );
}

#[test]
fn ffi_imports_direct_and_fnptr() {
    let src = r#"
#[link(wasm_import_module = "env")]
extern "C" {
    fn host_add(a: i32) -> i32;
    fn host_add2(a: i32, b: i32) -> i32;
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let v: i32 = unsafe { host_add(41) };
    let f: unsafe extern "C" fn(i32) -> i32 = host_add;
    let w: i32 = unsafe { f(9) };
    let s: i32 = unsafe { host_add2(3, 4) };
    v + w + s + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("imports compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w57_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w57.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  const imports={env:{host_add:(a)=>(a|0)+1,host_add2:(a,b)=>(a|0)+(b|0)}};\
                  WebAssembly.instantiate(b,imports).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(5)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "59 59",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn block_scope_drops_before_read() {
    let src = r#"
static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D {
    fn drop(&mut self) { unsafe { ORDER = ORDER * 10 + self.id; } }
}
#[no_mangle]
pub extern "C" fn order() -> i32 { unsafe { ORDER } }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    {
        let _a = D { id: 1 };
        let _b = D { id: 2 };
        let _c = D { id: 3 };
    }
    let r: i32 = unsafe { ORDER };
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("block-drops compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w58_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w58.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(5),e.order()].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "321 321 321",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_field_reassign_and_enum_vec_payload_drops() {
    let src = r#"
static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D {
    fn drop(&mut self) { unsafe { ORDER = ORDER * 10 + self.id; } }
}
struct S { v: Vec<D> }
enum E { V(Vec<D>), Empty }

#[no_mangle]
pub extern "C" fn order() -> i32 { unsafe { ORDER } }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    let mut s = S { v: Vec::new() };
    s.v.push(D { id: 1 });
    s.v.push(D { id: 2 });
    s.v = Vec::new();
    let r: i32 = unsafe { ORDER };
    s.v.push(D { id: 3 });
    r + n * 0
}

#[no_mangle]
pub extern "C" fn run_enum(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    let _e = E::V(vec![D { id: 1 }, D { id: 2 }, D { id: 3 }]);
    n * 0
}
"#;
    let wasm = compiler::compile(src).expect("vec-drop compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w59_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w59.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.order(),e.run_enum(0),e.order()].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "12 123 0 123",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn nested_partial_move_drop_order() {
    let src = r#"
static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D { fn drop(&mut self) { unsafe { ORDER = ORDER * 10 + self.id; } } }
#[no_mangle]
pub extern "C" fn order() -> i32 { unsafe { ORDER } }
struct Inner { a: D, b: D }
struct Outer { x: D, inner: Inner }
struct Inner2 { v: Vec<D>, x: D }
struct Outer2 { y: D, inner: Inner2 }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    let o = Outer { x: D { id: 3 }, inner: Inner { a: D { id: 1 }, b: D { id: 2 } } };
    let _a = o.inner.a;
    let r: i32 = unsafe { ORDER };
    r + n * 0
}
#[no_mangle]
pub extern "C" fn run_vec(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    let o = Outer2 { y: D { id: 4 }, inner: Inner2 { v: vec![D { id: 1 }, D { id: 2 }], x: D { id: 3 } } };
    let _v = o.inner.v;
    let r: i32 = unsafe { ORDER };
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("nested-move compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w60_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w60.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.order(),e.run_vec(0),e.order()].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "0 132 0 1243",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn enum_payload_partial_move_match_value() {
    let src = r#"
static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D {
    fn drop(&mut self) { unsafe { ORDER = ORDER * 10 + self.id; } }
}
struct Inner { a: D, b: D }
enum E { V(Inner, D), Empty }
#[no_mangle]
pub extern "C" fn order() -> i32 { unsafe { ORDER } }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    let e = E::V(Inner { a: D { id: 1 }, b: D { id: 2 } }, D { id: 3 });
    let _inner = match e {
        E::V(inner, _) => inner,
        E::Empty => Inner { a: D { id: 0 }, b: D { id: 0 } },
    };
    let r: i32 = unsafe { ORDER };
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("enum-partial compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w61_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w61.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.order()].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "0 123",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn callee_tail_reads_before_param_drops() {
    let src = r#"
static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D {
    fn drop(&mut self) { unsafe { ORDER = ORDER * 10 + self.id; } }
}
fn consume(_a: D, _b: D) -> i32 { unsafe { ORDER } }
#[no_mangle]
pub extern "C" fn order() -> i32 { unsafe { ORDER } }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    let v = consume(D { id: 1 }, D { id: 2 });
    let r: i32 = unsafe { ORDER };
    v + r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("param-drop compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w62_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w62.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(5),e.order()].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "21 21 21",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn closure_body_and_move_capture_drops() {
    let src = r#"
static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D {
    fn drop(&mut self) { unsafe { ORDER = ORDER * 10 + self.id; } }
}
#[no_mangle]
pub extern "C" fn order() -> i32 { unsafe { ORDER } }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    let f = || {
        let _d = D { id: 3 };
        5
    };
    let v = f();
    let r: i32 = unsafe { ORDER };
    r + v * 0 + n * 0
}
#[no_mangle]
pub extern "C" fn run_move(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    let d = D { id: 1 };
    let f = move || d.id;
    let v = f();
    let r: i32 = unsafe { ORDER };
    r + v * 0 + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("closure-drop compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w63_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w63.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.order(),e.run_move(0),e.order()].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3 3 0 1",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn catch_unwind_and_panic_hook_subset() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r = std::panic::catch_unwind(|| {
        if n > 0 {
            panic!("boom");
        }
        5
    });
    if r.is_ok() { 1 } else { 2 }
}
#[no_mangle]
pub extern "C" fn run_hook(n: i32) -> i32 {
    std::panic::set_hook(Box::new(|_info| {}));
    let h = std::panic::take_hook();
    std::panic::set_hook(h);
    n * 0 + 1
}
"#;
    let wasm = compiler::compile(src).expect("panic-api compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w64_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w64.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  const a=e.run(0); let trap=0;\
                  try { e.run(5); } catch (err) { trap=1; }\
                  console.log([a,trap,e.run_hook(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1 1 1",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn tuple_local_partial_drop_and_panic() {
    let src = r#"
static mut ORDER: i32 = 0;
struct D { id: i32 }
impl Drop for D {
    fn drop(&mut self) { unsafe { ORDER = ORDER * 10 + self.id; } }
}
#[no_mangle]
pub extern "C" fn order() -> i32 { unsafe { ORDER } }
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    let t = (D { id: 1 }, D { id: 2 });
    let _a = t.0;
    if n > 0 {
        panic!("boom");
    }
    let r: i32 = unsafe { ORDER };
    r + n * 0
}
#[no_mangle]
pub extern "C" fn run_nopanic(n: i32) -> i32 {
    unsafe { ORDER = 0; }
    let t = (D { id: 1 }, D { id: 2 });
    let _a = t.0;
    let r: i32 = unsafe { ORDER };
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("tuple-drop compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w65_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w65.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  let out=[]; out.push(e.run(0),e.order());\
                  try { e.run(5); } catch (err) {}\
                  out.push(e.order()); out.push(e.run_nopanic(0),e.order());\
                  console.log(out.join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "0 12 0 0 12",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_copy_conflict_rejected() {
    let src = r#"
#[derive(Clone, Copy)]
struct D { id: i32 }

impl Drop for D {
    fn drop(&mut self) {}
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let _d = D { id: 0 };
    n * 0
}
"#;
    let e = compiler::compile(src).expect_err("E0184 erwartet");
    assert!(format!("{:?}", e).contains("E0184"), "fehlermeldung: {:?}", e);
}

#[test]
fn impl_trait_struct_returns_and_dyn_borrow() {
    let src = r#"
trait Shape {
    fn area(&self) -> i32;
    fn bonus(&self) -> i32;
}
struct S { v: i32 }
impl Shape for S {
    fn area(&self) -> i32 { self.v }
    fn bonus(&self) -> i32 { 2 }
}
fn make(n: i32) -> impl Shape { S { v: n } }
fn make2() -> impl Shape { S { v: 5 } }

trait T {
    fn a(&self) -> i32;
    fn b(&self) -> i32 where Self: Sized { 9 }
}
struct A { id: i32 }
impl T for A { fn a(&self) -> i32 { 1 } }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    make2().area() + make(n).bonus() + n * 0
}
#[no_mangle]
pub extern "C" fn run_dyn(n: i32) -> i32 {
    let x = A { id: 0 };
    let d: &dyn T = &x;
    d.a() + x.b() + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("impl-trait compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w66_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w66.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3),e.run_dyn(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7 7 10",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn box_dyn_dispatch_two_impls_supertrait_mut_drop() {
    let src = r#"
trait Shape {
    fn area(&self) -> i32;
    fn scale(&self) -> i32;
}

struct A { k: i32 }
impl Shape for A {
    fn area(&self) -> i32 { 3 }
    fn scale(&self) -> i32 { 2 }
}
struct B { k: i32 }
impl Shape for B {
    fn area(&self) -> i32 { 5 }
    fn scale(&self) -> i32 { 4 }
}

trait Base { fn base(&self) -> i32; }
trait Sub: Base { fn sub(&self) -> i32; }
struct S { v: i32 }
impl Base for S { fn base(&self) -> i32 { 3 } }
impl Sub for S { fn sub(&self) -> i32 { 4 } }
impl Shape for S {
    fn area(&self) -> i32 { 7 }
    fn scale(&self) -> i32 { 1 }
}

trait Counter { fn bump(&mut self) -> i32; }
struct C { v: i32 }
impl Counter for C {
    fn bump(&mut self) -> i32 { self.v += 1; self.v }
}
impl Shape for C {
    fn area(&self) -> i32 { self.v }
    fn scale(&self) -> i32 { 0 }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let b: Box<dyn Shape> = if n > 0 { Box::new(B { k: 0 }) } else { Box::new(A { k: 0 }) };
    let s: Box<dyn Sub> = Box::new(S { v: 0 });
    let mut c: Box<dyn Counter> = Box::new(C { v: 0 });
    let a = c.bump();
    let d = c.bump();
    b.area() * 100 + b.scale() * 10 + s.base() + s.sub() + a * 3 + d + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("box-dyn compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w67_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w67.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(-1),e.run(1)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "332 552",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_box_dyn_hetero_and_dyn_return() {
    let src = r#"
trait Shape {
    fn area(&self) -> i32;
    fn tag(&self) -> i32;
}

struct Rect { w: i32, h: i32 }
impl Shape for Rect {
    fn area(&self) -> i32 { self.w * self.h }
    fn tag(&self) -> i32 { 1 }
}
struct Square { s: i32 }
impl Shape for Square {
    fn area(&self) -> i32 { self.s * self.s }
    fn tag(&self) -> i32 { 2 }
}

fn make(n: i32) -> Box<dyn Shape> {
    if n > 0 {
        Box::new(Rect { w: 2, h: 3 })
    } else {
        Box::new(Square { s: 4 })
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<Box<dyn Shape>> = Vec::new();
    v.push(Box::new(Rect { w: 2, h: 3 }));
    v.push(Box::new(Square { s: 4 }));
    let mut sum: i32 = 0;
    let mut i: usize = 0;
    while i < v.len() {
        sum += v[i].area() + v[i].tag();
        i += 1;
    }
    let b = make(n);
    sum + b.area() + b.tag() + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("vec-box-dyn compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w68_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w68.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(-1),e.run(1)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "43 32",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn assoc_consts_defaults_and_dyn_assoc() {
    let src = r#"
trait HasN {
    const N: i32 = 3;
    fn val(&self) -> i32 {
        Self::N
    }
    fn plus(&self, k: i32) -> i32 {
        Self::N + k
    }
}

trait Store {
    type Item;
    fn get(&self) -> i32;
}

struct S { v: i32 }
impl HasN for S {
    const N: i32 = 7;
    fn val(&self) -> i32 {
        Self::N + self.v
    }
}
struct D { v: i32 }
impl HasN for D {}
impl Store for D {
    type Item = i32;
    fn get(&self) -> i32 { self.v * 2 }
}

fn twice<T: Source<Item = i32>>(t: &T) -> i32
where
    T::Item: Clone,
{
    let x = t.get();
    let y = x.clone();
    y * 2
}

trait Source {
    type Item: Clone;
    fn get(&self) -> i32;
}
impl Source for S {
    type Item = i32;
    fn get(&self) -> i32 { self.v }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s = S { v: 1 };
    let d = D { v: 4 };
    let ds: &dyn Store<Item = i32> = &d;
    s.val() + S::N + d.plus(2) + D::N + ds.get() + twice(&s) + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("assoc-const compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w69_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w69.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(5)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "33 33",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn dyn_assoc_unbound_rejected() {
    let src = r#"
trait Store {
    type Item;
    fn get(&self) -> i32;
}
struct S { id: i32 }
impl Store for S {
    type Item = i32;
    fn get(&self) -> i32 { 1 }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let s = S { id: 0 };
    let d: &dyn Store = &s;
    let r: i32 = d.get();
    r + n * 0
}
"#;
    let e = compiler::compile(src).expect_err("E0191 erwartet");
    assert!(format!("{:?}", e).contains("E0191"), "fehlermeldung: {:?}", e);
}

#[test]
fn impl_iterator_adapters_and_dyn_upcast() {
    let src = r#"
trait Store { type Item; fn get(&self) -> Self::Item; }
struct S { v: i32 }
impl Store for S { type Item = i32; fn get(&self) -> i32 { self.v } }
fn make(seed: i32) -> impl Store<Item = i32> { S { v: seed } }

fn range(n: i32) -> impl Iterator<Item = i32> + Clone { 0..n }
fn evens(n: i32) -> impl Iterator<Item = i32> { (0..n).filter(|x| x % 2 == 0) }
fn doubles(n: i32) -> impl Iterator<Item = i32> { (0..n).map(|x| x * 2) }

trait Super { fn base(&self) -> i32; }
trait Sub: Super { fn extra(&self) -> i32; }
struct A { id: i32 }
impl Super for A { fn base(&self) -> i32 { 5 } }
impl Sub for A { fn extra(&self) -> i32 { 7 } }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s: i32 = 0;
    for x in range(4) { s += x; }
    for x in evens(6) { s += x; }
    for x in doubles(4) { s += x; }
    let a = A { id: 0 };
    let su: &dyn Sub = &a;
    let up: &dyn Super = su;
    let m = make(5);
    let d = m.get();
    let u = up.base();
    let e = su.extra();
    s * 1000 + d * 100 + u * 10 + e + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("impl-iterator compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w70_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w70.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "24557 24557",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn generic_impl_trait_and_duration_checked() {
    let src = r#"
use std::time::{Duration, SystemTime, UNIX_EPOCH};

trait Shape { fn area(&self) -> i32; }
struct A { v: i32 }
impl Shape for A { fn area(&self) -> i32 { self.v } }
fn make<T: Shape>(t: T) -> impl Shape { t }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let a = Duration::from_millis(1500);
    if a.checked_add(Duration::from_millis(500)) == Some(Duration::from_secs(2)) {
        r += 1;
    }
    if a.checked_sub(Duration::from_secs(2)).is_none() {
        r += 2;
    }
    let s = a.checked_add(Duration::from_millis(500)).unwrap();
    r += s.as_millis() as i32;
    let t = UNIX_EPOCH.checked_add(Duration::from_secs(42));
    if let Some(t) = t {
        if let Ok(d) = t.duration_since(UNIX_EPOCH) {
            r += d.as_secs() as i32;
        }
    }
    r + make(A { v: 5 }).area() + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("generic-impl-trait compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w71_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w71.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2050 2050",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn path_slice_join_push_components_strip() {
    let src = r#"
use std::path::{Path, PathBuf};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let p = Path::new("a/b.txt");
    if p.to_str() == Some("a/b.txt") { r += 1; }
    if p.file_name().and_then(|s| s.to_str()) == Some("b.txt") { r += 2; }
    if p.parent().and_then(|s| s.to_str()) == Some("a") { r += 4; }
    if p.extension().and_then(|s| s.to_str()) == Some("txt") { r += 8; }

    let j = Path::new("a").join("b").join("c.txt");
    if j.to_str() == Some("a/b/c.txt") { r += 16; }

    let mut q = PathBuf::from("x/y");
    q.push("z.rs");
    if q.to_str() == Some("x/y/z.rs") { r += 32; }
    q.set_extension("txt");
    if q.to_str() == Some("x/y/z.txt") { r += 64; }
    let popped = q.pop();
    if popped && q.to_str() == Some("x/y") { r += 128; }

    let pc = Path::new("m/n/o");
    let mut c: i32 = 0;
    for comp in pc.components() {
        if comp.as_os_str().to_str().unwrap_or("") != "" { c += 1; }
    }
    if c == 3 { r += 256; }
    if pc.components().count() == 3 { r += 512; }
    if Path::new("/a/b").strip_prefix("/a").is_ok() { r += 1024; }
    if Path::new("a/b").strip_prefix("/a").is_err() { r += 2048; }
    if Path::new("/x").has_root() && !Path::new("x").has_root() { r += 4096; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("path-slice compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w72_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w72.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8191 8191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn env_io_instant_and_duration_checked_edges() {
    let src = r#"
use std::env;
use std::io;
use std::io::ErrorKind;
use std::time::Duration;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let v = env::var("WASMRUST_MISSING");
    if v.is_err() { r += 1; }
    if env::var("WASMRUST_MISSING").is_err() { r += 2; }
    if env::var_os("WASMRUST_MISSING").is_none() { r += 4; }
    if env::args().count() == 0 { r += 8; }
    if env::args_os().next().is_none() { r += 16; }
    if env::current_dir().is_err() { r += 32; }
    let e = io::Error::from(ErrorKind::NotFound);
    if e.kind() == ErrorKind::NotFound { r += 64; }
    let raw = io::Error::from_raw_os_error(2);
    if raw.raw_os_error() == Some(2) { r += 128; }
    let a = Duration::from_secs(3);
    if let Some(b) = a.checked_mul(2) { r += b.as_secs() as i32 * 100; }
    if a.checked_mul(u32::MAX).is_none() { r += 1000; }
    let max = Duration::from_secs(u64::MAX);
    if max.checked_add(Duration::from_secs(1)).is_none() { r += 2000; }
    if max.as_secs() == u64::MAX { r += 4000; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("env/io/duration compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w73_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w73.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6855 6855",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn fs_metadata_and_string_getmut_range() {
    let src = r#"
use std::fs;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let p = "w78_meta.txt";
    let _ = fs::write(p, "hello");
    match fs::metadata(p) {
        Ok(m) => {
            if m.len() == 5 { r += 1; }
            if m.is_file() { r += 2; }
            if m.is_dir() { r += 4; }
        }
        Err(_) => { r += 8; }
    }
    if let Ok(m) = fs::metadata(p) {
        if m.len() == 5 { r += 16; }
    }
    match fs::metadata("w78_missing.txt") {
        Ok(_) => { r += 32; }
        Err(_) => { r += 64; }
    }
    let _ = fs::remove_file(p);

    let mut s = String::from("hello");
    if let Some(t) = s.get_mut(1..4) {
        t.make_ascii_uppercase();
    }
    if s == "hELLo" { r += 128; }
    if let Some(t) = s.get_mut(0..2) {
        t.make_ascii_lowercase();
    }
    if s == "heLLo" { r += 256; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("fs-metadata/get_mut compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w78_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w78.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "467 467",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn net_wasm_unsupported_and_thread_current_id() {
    let src = r#"
use std::io::ErrorKind;
use std::net::{TcpListener, TcpStream};

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    match TcpListener::bind("127.0.0.1:0") {
        Ok(_) => { r += 1; }
        Err(e) => {
            if e.kind() == ErrorKind::Unsupported { r += 2; }
            if e.kind() != ErrorKind::NotFound { r += 4; }
            if !e.to_string().is_empty() { r += 8; }
        }
    }
    match TcpStream::connect("127.0.0.1:9") {
        Ok(_) => { r += 16; }
        Err(e) => { if e.kind() == ErrorKind::Unsupported { r += 32; } }
    }
    if TcpListener::bind("127.0.0.1:0").is_err() { r += 64; }
    if TcpStream::connect("127.0.0.1:9").is_err() { r += 128; }
    if std::thread::current().id() == std::thread::current().id() { r += 256; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("net/thread compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w79_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w79.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "494 494",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn thread_sleep_and_spawn_trappen() {
    let src = r#"
use std::thread;
use std::time::Duration;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut r: i32 = 0;
    let _ = thread::spawn(|| 3);
    thread::sleep(Duration::from_millis(1));
    r += 1;
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("thread compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w79t_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w79t.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{try{r.instance.exports.run(0);\
                  console.log('NO-TRAP');}catch(e){console.log('TRAP');}});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "TRAP",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn ptr_free_read_write_sub_and_deref() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: [i32; 3] = [10, 20, 30];
    let p: *mut i32 = v.as_mut_ptr();
    let mut r: i32 = 0;
    unsafe {
        let a = std::ptr::read(p);
        if a == 10 { r += 1; }
        std::ptr::write(p.add(1), 25);
        if *p.add(1) == 25 { r += 2; }
        let q = p.add(2);
        let q2 = q.sub(1);
        if *q2 == 25 { r += 4; }
        let b = std::ptr::read_unaligned(p.add(2));
        if b == 30 { r += 8; }
        std::ptr::write_unaligned(p.add(2), 35);
        if v[2] == 35 { r += 16; }
        std::ptr::write_volatile(p, 11);
        if std::ptr::read_volatile(p) == 11 { r += 32; }
    }
    if v[1] == 25 { r += 64; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("ptr-subset compilen");
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_w80_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("w80.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("run.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn feld_push_str_amortisiert() {
    let src = r#"
struct Logger {
    log: String,
}

impl Logger {
    fn new() -> Logger {
        Logger { log: String::new() }
    }

    fn add(&mut self, n: i32) {
        self.log.push_str(&format!("{},", n));
    }

    fn take(&mut self) -> i32 {
        let l: i32 = self.log.len() as i32;
        self.log = String::new();
        l
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut lg: Logger = Logger::new();
    let mut i: i32 = 0;
    while i < 10 {
        lg.add(i);
        i += 1;
    }
    let l1: i32 = lg.take();
    lg.add(99);
    let l2: i32 = lg.take();
    l1 * 10 + l2 + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("feld_push.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("feld_push.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{console.log(String(r.instance.exports.run(5)));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(
        stdout,
        "203",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_cross_call_amortized() {
    let src = r#"
struct B { s: String, t: String }

impl B {
    fn add_s(&mut self, x: &str) {
        self.s.push_str(x);
    }
    fn add_t(&mut self, x: &str) {
        self.t.push_str(x);
    }
    fn reset_s(&mut self) {
        self.s = String::from("r");
    }
}

fn starts_abab(s: &str) -> bool {
    s.starts_with("abab")
}

fn eqz(s: &str) -> bool {
    s == "rz"
}

fn addc(s: &mut String) {
    s.push('x');
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let other: String = String::from("MAGIC");
    let mut b: B = B { s: String::new(), t: String::new() };
    let mut i: i32 = 0;
    while i < n {
        b.add_s("ab");
        b.add_t("c");
        i += 1;
    }
    let mut c: String = String::new();
    let mut j: i32 = 0;
    while j < n {
        addc(&mut c);
        j += 1;
    }
    let mut r: i32 = 0;
    if b.s.len() as i32 == n * 2 { r = r + 1; }
    if b.t.len() as i32 == n { r = r + 2; }
    if starts_abab(&b.s) { r = r + 4; }
    b.reset_s();
    b.add_s("z");
    if eqz(&b.s) { r = r + 8; }
    if other == "MAGIC" { r = r + 16; }
    if c.len() as i32 == n { r = r + 32; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strcross.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strcross.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(200000)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 59",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_string_elem_in_place_push() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<String> = Vec::new();
    v.push(String::from("ab"));
    v.push(String::from("q"));
    v[0].push_str("c");
    v[0].push('d');
    let suf: String = String::from("E");
    v[0].push_str(&suf);
    let mut i: i32 = 0;
    while i < n {
        v[0].push_str("xy");
        i += 1;
    }
    v[1].push('!');
    v[1] = String::from("r");
    v[1].push_str("s");
    let z: String = v[0].clone();
    let mut r: i32 = 0;
    if v[0].len() as i32 == 5 + n * 2 { r = r + 1; }
    if n == 3 { if v[0] == "abcdExyxyxy" { r = r + 2; } }
    if n == 0 { if v[0] == "abcdE" { r = r + 2; } }
    if z.starts_with("abcdE") { r = r + 4; }
    if v[1] == "rs" { r = r + 8; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("vecelem_push.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("vecelem_push.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(3)+' '+e.run(0)+' '+e.run(100000));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "15 15 13",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_string_element_caps_consistent() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<String> = Vec::new();
    v.push(String::from("bb"));
    v.push(String::from("aa"));
    v.push(String::from("cc"));
    v[0] = String::from("zz");
    v.swap(0, 2);
    v.insert(1, String::from("dd"));
    v.sort();
    let mut r: i32 = 0;
    if v.len() == 4 { r = r + 1; }
    if v[0] == "aa" && v[1] == "cc" && v[2] == "dd" && v[3] == "zz" { r = r + 2; }

    let mut d: Vec<String> = Vec::new();
    d.push(String::from("x"));
    d.push(String::from("x"));
    d.push(String::from("y"));
    d.dedup();
    if d.len() == 2 { r = r + 4; }
    d.retain(|s| s != "y");
    if d.len() == 1 && d[0] == "x" { r = r + 8; }

    let text: String = String::from("a,b,c");
    let parts: Vec<String> = text.split(",").collect();
    if parts.len() == 3 && parts[2] == "c" { r = r + 16; }

    let big: String = String::from("l1\nl2");
    let lines: Vec<String> = big.lines().collect();
    if lines.len() == 2 && lines[1] == "l2" { r = r + 32; }

    let mut mm: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    row.push(String::from("q"));
    mm.push(row);
    mm[0][0] = String::from("w");
    if mm[0][0] == "w" { r = r + 64; }

    let mut g: Vec<String> = Vec::new();
    g.push(String::from("old"));
    if let Some(s) = g.get_mut(0) { *s = String::from("new"); }
    if g[0] == "new" { r = r + 128; }
    r + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("veccaps.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("veccaps.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0)+' '+e.run(5));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_reassigned_local_and_field_growth() {
    let src = r#"
struct F { s: String }

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut s1: String = String::new();
    let mut k: i32 = 0;
    while k < 100 {
        s1.push_str("0123456789");
        k += 1;
    }
    s1 = String::from("a");
    s1.push_str("b");

    let mut s2: String = String::from("x");
    let mut i: i32 = 0;
    while i < n {
        s2 = String::from("q");
        s2.push_str("z");
        i += 1;
    }

    let mut s3: String = String::new();
    let mut j: i32 = 0;
    while j < n {
        s3.push_str("ab");
        j += 1;
    }

    let mut f: F = F { s: String::from("longlonglong") };
    f.s = String::from("a");
    f.s.push_str("b");

    let mut r: i32 = 0;
    if s1 == "ab" { r = r + 1; }
    if s2 == "qz" { r = r + 2; }
    if s3.len() as i32 == n * 2 { r = r + 4; }
    if f.s == "ab" { r = r + 8; }
    if n > 0 && s3.starts_with("abab") { r = r + 16; }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strreassign.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strreassign.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(3)+' '+e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 13",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn feld_push_str_mehr_felder() {
    let src = r#"
struct Acc {
    a: String,
    b: String,
}

impl Acc {
    fn put_a(&mut self, n: i32) {
        self.a.push_str(&format!("a{};", n));
    }

    fn put_b(&mut self, n: i32) {
        self.b.push_str(&format!("b{};", n));
    }

    fn lens(&self) -> i32 {
        (self.a.len() + self.b.len()) as i32
    }
}

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut acc: Acc = Acc { a: String::new(), b: String::new() };
    let mut i: i32 = 0;
    while i < 8 {
        acc.put_a(i);
        acc.put_b(i * 2);
        i += 1;
    }
    acc.lens() + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("feld_push2.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("feld_push2.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{console.log(String(r.instance.exports.run(3)));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
    assert_eq!(
        stdout,
        "51",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn drop_ordering_return_value_before_scope_drops() {
    let src = r#"
struct D { n: i32 }
static mut G: i32 = 0;
impl Drop for D {
    fn drop(&mut self) {
        unsafe { G = G + 1; }
    }
}
fn early(n: i32) -> i32 {
    let d: D = D { n: 1 };
    if n > 0 {
        let e: D = D { n: 2 };
        if n > 2 {
            let r: i32 = unsafe { G + 10 };
            unsafe { G = G + 100; }
            return r;
        }
    }
    unsafe { G + 20 }
}
fn tailx() -> i32 {
    let d: D = D { n: 1 };
    unsafe { G + 30 }
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let a: i32 = early(5);
    let b: i32 = early(0);
    let c: i32 = tailx();
    let g: i32 = unsafe { G };
    a * 1000000 + b * 10000 + c * 100 + g + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("droporder.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("droporder.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log(e.run(0));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "11233404",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn dyn_vtable_call_indirect_rustc_parity() {
    let src = r#"
trait Speak {
    fn speak(&self) -> i32;
    fn weighted(&self, k: i32) -> i32;
}
struct A { x: i32 }
struct B { y: i32 }
impl Speak for A {
    fn speak(&self) -> i32 { self.x }
    fn weighted(&self, k: i32) -> i32 { self.x * k }
}
impl Speak for B {
    fn speak(&self) -> i32 { self.y * 2 }
    fn weighted(&self, k: i32) -> i32 { self.y * 3 + k }
}
fn dyn_box(n: i32) -> i32 {
    let a: A = A { x: n };
    let b: B = B { y: n + 1 };
    let d: Box<dyn Speak> = if n > 0 { Box::new(a) } else { Box::new(b) };
    d.speak() * 10 + d.weighted(3)
}
fn dyn_ref(n: i32) -> i32 {
    let a: A = A { x: n };
    let b: B = B { y: n + 1 };
    let d: &dyn Speak = if n > 0 { &a } else { &b };
    d.speak() * 100 + d.weighted(5)
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    dyn_box(n) * 100000 + dyn_ref(n)
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dynvt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("dynvt.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(-3),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6500525 -4300401 2600208",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn dyn_vtable_fallback_heterogeneous_layout() {
    let src = r#"
trait S { fn v(&self) -> i32; }
struct A { x: i32 }
struct B { y: i32, z: i32 }
impl S for A { fn v(&self) -> i32 { self.x } }
impl S for B { fn v(&self) -> i32 { self.y * 10 + self.z } }
fn f(n: i32) -> i32 {
    let a: A = A { x: n };
    let b: B = B { y: n + 1, z: 2 };
    let d: Box<dyn S> = if n > 0 { Box::new(a) } else { Box::new(b) };
    d.v()
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dynvtfb.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("dynvtfb.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(-3),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "5 -18 12",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn dyn_vtable_thunk_heterogeneous_prefix_rustc_parity() {
    let src = r#"
trait S { fn v(&self, k: i32) -> i64; }
struct A { a: i64 }
struct B { a: i64, b: f64 }
impl S for A { fn v(&self, k: i32) -> i64 { self.a * k as i64 } }
impl S for B { fn v(&self, k: i32) -> i64 { self.a + (self.b as i64) * k as i64 } }
trait N { fn nl(&self) -> i32; }
struct C { name: String }
struct D { name: String, k: i32 }
impl N for C { fn nl(&self) -> i32 { self.name.len() as i32 } }
impl N for D { fn nl(&self) -> i32 { self.name.len() as i32 + self.k } }
fn fi(n: i32) -> i64 {
    let a: A = A { a: n as i64 };
    let b: B = B { a: n as i64 + 1, b: 2.0 };
    let d: Box<dyn S> = if n > 0 { Box::new(a) } else { Box::new(b) };
    d.v(3)
}
fn fs(n: i32) -> i32 {
    let c: C = C { name: String::from("abc") };
    let d: D = D { name: String::from("wxyz"), k: 5 };
    let o: Box<dyn N> = if n > 0 { Box::new(c) } else { Box::new(d) };
    o.nl()
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    (fi(n) as i32) * 100 + fs(n)
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("dynthunk2.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("dynthunk2.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(-3),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1503 409 709",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn option_map_or_and_string_matches_count_rustc_parity() {
    let src = r#"
static mut G: i32 = 0;
fn bump() -> i32 {
    unsafe { G = G + 1; }
    100
}
fn double(x: i32) -> i32 { x * 2 }
fn f(n: i32) -> i32 {
    let o: Option<i32> = if n > 0 { Some(n) } else { None };
    let a: i32 = o.map_or(bump(), |x| double(x));
    let b: i32 = o.map_or_else(|| 7, |x| x + 1);
    let s: String = String::from("a,b,c,,d");
    let c: i32 = s.matches(",").count() as i32;
    let e: i32 = String::from("").matches(",").count() as i32;
    let f2: i32 = String::from("abc").matches("").count() as i32;
    let g: i32 = String::from("").matches("").count() as i32;
    let gg: i32 = unsafe { G };
    a * 1000000 + b * 100000 + c * 10000 + e * 1000 + f2 * 100 + g * 10 + gg
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("mapormatches.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("mapormatches.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(5),e.run(-3),e.run(0)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "10640411 100740412 100740413",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chars_nth_and_binary_search_combo_rustc_parity() {
    let src = r#"
struct W { s: String }
fn f(n: i32) -> i32 {
    let s: String = String::from("abc");
    let mut r: i32 = 0;
    let a: i32 = s.chars().nth(1).unwrap_or('x') as i32;
    r = r + a;
    if let Some(c) = s.chars().nth(n as usize) {
        r = r + (c as i32) * 10;
    }
    if s.chars().nth(n as usize).is_none() {
        r = r + 1000;
    }
    if s.chars().nth(0).is_some() {
        r = r + 10000;
    }
    let o: Option<char> = s.chars().nth(2);
    match o {
        Some(c) => { r = r + (c as i32) * 100; }
        None => { r = r + 100000; }
    }
    let neg: Option<char> = s.chars().nth((0 - 1) as usize);
    if neg.is_none() {
        r = r + 1000000;
    }
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(3);
    v.push(5);
    match v.binary_search(&3) {
        Ok(i) => { r = r + (i as i32) * 10; }
        Err(i) => { r = r + (i as i32) * 1000; }
    }
    match v.binary_search(&4) {
        Ok(i) => { r = r + (i as i32) * 100; }
        Err(i) => { r = r + (i as i32) * 1000; }
    }
    let w: W = W { s: String::from("abc") };
    let wa: i32 = w.s.chars().nth(1).unwrap_or('x') as i32;
    if let Some(c) = w.s.chars().nth(n as usize) {
        r = r + (c as i32) * 10;
    }
    r = r + wa * 1000;
    r
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("nthcombo.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("nthcombo.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(1),e.run(5),e.run(-3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1121948 1121968 1121008 1121008",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn step_by_iterator_adapters_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(10);
    v.push(20);
    v.push(30);
    v.push(40);
    v.push(50);
    let mut r: i32 = 0;
    for x in v.iter().step_by(2) {
        r = r + *x;
    }
    for x in v.iter().step_by(n as usize) {
        r = r + *x * 100;
    }
    for x in v.iter().step_by(2) {
        if *x == 30 {
            continue;
        }
        r = r + *x;
    }
    let c: i32 = v.iter().step_by(2).count() as i32;
    r = r + c * 1000000;
    let c2: i32 = v.iter().step_by(7).count() as i32;
    let c3: i32 = v.iter().step_by(1).count() as i32;
    r = r + c2 * 100000 + c3 * 10000;
    for x in v.iter().rev().step_by(2) {
        r = r + *x * 10;
    }
    for (i, x) in v.iter().step_by(2).enumerate() {
        r = r + (*x % 10) * (i as i32 + 1);
    }
    r
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("stepby.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("stepby.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(1),e.run(2),e.run(3),e.run(9)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "3166050 3160050 3156050 3152050",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn step_by_zero_traps() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    let mut r: i32 = 0;
    for x in v.iter().step_by(n as usize) {
        r = r + *x;
    }
    r
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("stepzero.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("stepzero.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  try{e.run(0);console.log('NO-TRAP');}catch(err){console.log('TRAP');}});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "TRAP",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chars_rev_loop_rustc_parity() {
    let src = r#"
struct W { s: String }
fn f(n: i32) -> i32 {
    let s: String = String::from("abc");
    let mut r: i32 = 0;
    for c in s.chars().rev() {
        r = r * 10 + (c as i32);
    }
    let e: String = String::from("");
    let mut c0: i32 = 0;
    for c in e.chars().rev() {
        c0 = c0 + 1;
    }
    let w: W = W { s: String::from("xy") };
    for c in w.s.chars().rev() {
        r = r + (c as i32) * 100000;
    }
    let mut sk: i32 = 0;
    for c in s.chars().rev() {
        if c as i32 == 98 {
            continue;
        }
        sk = sk + (c as i32);
    }
    r + c0 * 10000000 + sk
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("chrev.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("chrev.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(5)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "24111173 24111173",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn step_by_sum_adapter_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    let a: i32 = v.iter().step_by(2).sum();
    let b: i32 = v.iter().step_by(2).map(|x| *x * 10).sum();
    let c: i32 = v.iter().map(|x| *x * 10).step_by(2).sum();
    let d: i32 = v.iter().rev().step_by(2).sum();
    let e: i32 = v.iter().step_by(n as usize).sum();
    let g: i32 = v.iter().step_by(9).sum();
    let h: i32 = v.iter().step_by(1).sum();
    let mut empty: Vec<i32> = Vec::new();
    empty.push(0);
    empty.clear();
    let i0: i32 = empty.iter().step_by(3).sum();
    let mut w: Vec<i64> = Vec::new();
    w.push(10000000000);
    w.push(20000000000);
    w.push(30000000000);
    let j: i64 = w.iter().step_by(2).sum();
    let mut fv: Vec<f64> = Vec::new();
    fv.push(1.5);
    fv.push(2.5);
    fv.push(3.5);
    let k: f64 = fv.iter().step_by(2).sum();
    a * 1000000 + b * 10000 + c * 100 + d + e * 10 + g * 100000000 + h * 10000000 + i0 + (j / 10000000000) as i32 * 1000 + ((k * 2.0) as i32) * 1000000000
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("stepsum.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("stepsum.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(1),e.run(2),e.run(3),e.run(4)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1669978567 1669978507 1669978467 1669978477",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn step_by_collect_adapter_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    let a: Vec<i32> = v.iter().copied().collect();
    let b: Vec<i32> = v.iter().step_by(2).copied().collect();
    let c: Vec<i32> = v.iter().step_by(2).map(|x| *x * 10).collect();
    let d: Vec<i32> = v.iter().map(|x| *x * 10).step_by(2).collect();
    let e: Vec<i32> = v.iter().step_by(n as usize).copied().collect();
    let g: Vec<i32> = v.iter().step_by(9).copied().collect();
    let mut empty: Vec<i32> = Vec::new();
    empty.push(0);
    empty.clear();
    let h: Vec<i32> = empty.iter().step_by(3).copied().collect();
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("bb"));
    sv.push(String::from("cc"));
    let s2: Vec<String> = sv.iter().step_by(2).map(|s| s.clone()).collect();
    let mut ra: i32 = 0;
    for x in a.iter() { ra = ra * 10 + *x; }
    let mut rb: i32 = 0;
    for x in b.iter() { rb = rb * 10 + *x; }
    let mut rc: i32 = 0;
    for x in c.iter() { rc = rc * 10 + *x; }
    let mut rd: i32 = 0;
    for x in d.iter() { rd = rd * 10 + *x; }
    let mut re: i32 = 0;
    for x in e.iter() { re = re + *x; }
    let rl: i32 = s2.len() as i32;
    let mut rs: i32 = 0;
    for s in s2.iter() { rs = rs + s.len() as i32; }
    ra * 1000000 + rb * 10000 + rc * 1000 + rd * 100 + re * 10 + g.len() as i32 * 10000000 + h.len() as i32 * 100000000 + rl * 100000000 * 10 + rs
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("stepcol.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("stepcol.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(1),e.run(2),e.run(3),e.run(7)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1472933266 1472933206 1472933166 1472933126",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn step_by_zero_collect_traps() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    let w: Vec<i32> = v.iter().step_by(n as usize).copied().collect();
    w.len() as i32
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("stepcolzero.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("stepcolzero.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  try{e.run(0);console.log('NO-TRAP');}catch(err){console.log('TRAP');}});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "TRAP",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn filter_step_by_sum_count_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    let a: i32 = v.iter().filter(|x| **x > 1).step_by(2).sum();
    let b: i32 = v.iter().rev().filter(|x| **x > 1).step_by(2).sum();
    let c: i32 = v.iter().filter(|x| **x > 1).step_by(n as usize).sum();
    let d: i32 = v.iter().filter(|x| **x > 1).step_by(2).count() as i32;
    let e: i32 = v.iter().filter(|x| **x > 1).step_by(9).count() as i32;
    let f0: i32 = v.iter().filter(|x| **x > 9).step_by(2).count() as i32;
    let mut w: Vec<i64> = Vec::new();
    w.push(10);
    w.push(20);
    w.push(30);
    let kk: i64 = w.iter().filter(|x| **x > 10).step_by(1).sum();
    a * 1000000 + b * 100000 + c * 1000 + d * 100 + e * 10 + f0 + kk as i32
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fsteps.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("fsteps.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(1),e.run(2),e.run(3),e.run(9)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "6814260 6806260 6807260 6802260",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn filter_step_by_collect_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    let g: Vec<i32> = v.iter().filter(|x| **x > 1).step_by(2).copied().collect();
    let h: Vec<i32> = v.iter().rev().filter(|x| **x > 1).step_by(2).copied().collect();
    let i0: Vec<i32> = v.iter().filter(|x| **x > 1).step_by(9).copied().collect();
    let j: Vec<i32> = v.iter().filter(|x| **x > 9).step_by(2).copied().collect();
    let mut rg: i32 = 0;
    for x in g.iter() { rg = rg * 10 + *x; }
    let mut rh: i32 = 0;
    for x in h.iter() { rh = rh * 10 + *x; }
    let mut ri: i32 = 0;
    for x in i0.iter() { ri = ri * 10 + *x; }
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("bbb"));
    sv.push(String::from("c"));
    sv.push(String::from("dd"));
    let s2: Vec<String> = sv.iter().filter(|s| s.len() > 1).step_by(2).cloned().collect();
    let rl: i32 = s2.len() as i32;
    let mut rs: i32 = 0;
    for s in s2.iter() { rs = rs + s.len() as i32; }
    rg * 100000 + rh * 1000 + ri * 100 + j.len() as i32 * 10 + rl * 1000000 + rs + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fstepc.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("fstepc.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(5)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4453204 4453204",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn step_by_filter_sum_count_collect_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    let a: i32 = v.iter().step_by(2).filter(|x| **x > 1).sum();
    let b: i32 = v.iter().rev().step_by(2).filter(|x| **x > 1).sum();
    let c: i32 = v.iter().step_by(n as usize).filter(|x| **x > 1).sum();
    let d: i32 = v.iter().step_by(2).filter(|x| **x > 1).count() as i32;
    let e: i32 = v.iter().step_by(9).filter(|x| **x > 1).count() as i32;
    let g: Vec<i32> = v.iter().step_by(2).filter(|x| **x > 1).copied().collect();
    let h: Vec<i32> = v.iter().rev().step_by(2).filter(|x| **x > 1).copied().collect();
    let mut rg: i32 = 0;
    for x in g.iter() { rg = rg * 10 + *x; }
    let mut rh: i32 = 0;
    for x in h.iter() { rh = rh * 10 + *x; }
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("bbb"));
    sv.push(String::from("c"));
    sv.push(String::from("dd"));
    let s2: Vec<String> = sv.iter().step_by(2).filter(|s| s.len() > 1).cloned().collect();
    let rl: i32 = s2.len() as i32;
    let mut rs: i32 = 0;
    for s in s2.iter() { rs = rs + s.len() as i32; }
    let mut w: Vec<i64> = Vec::new();
    w.push(10);
    w.push(20);
    w.push(30);
    let kk: i64 = w.iter().step_by(1).filter(|x| **x > 10).sum();
    a * 1000000 + b * 100000 + c * 10000 + d * 1000 + e * 100 + rg * 10 + rh + rl * 10000000 + rs * 100000000 + kk as i32
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("sbfilter.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("sbfilter.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(1),e.run(2),e.run(3),e.run(9)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "218942453 218882453 218842453 218802453",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn filter_map_count_and_rev_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    let a: i32 = v.iter().filter(|x| **x > 1).map(|x| *x * 10).sum();
    let b: i32 = v.iter().filter(|x| **x > 1).map(|x| *x * 10).count() as i32;
    let c: i32 = v.iter().rev().filter(|x| **x > 1).map(|x| *x * 10).sum();
    let d: Vec<i32> = v.iter().rev().filter(|x| **x > 1).map(|x| *x * 10).collect();
    let e: i32 = v.iter().rev().filter(|x| **x > 1).map(|x| *x * 10).count() as i32;
    let g: Vec<i32> = v.iter().filter(|x| **x > 1).map(|x| *x * 10).collect();
    let mut rg: i32 = 0;
    for x in g.iter() { rg = rg * 10 + *x; }
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("b"));
    sv.push(String::from("ccc"));
    let s2: Vec<String> = sv.iter().filter(|s| s.len() > 1).map(|s| s.clone()).collect();
    let rl: i32 = s2.len() as i32;
    let mut rs: i32 = 0;
    for s in s2.iter() { rs = rs + s.len() as i32; }
    let mut w: Vec<i64> = Vec::new();
    w.push(10);
    w.push(20);
    w.push(30);
    let kk: i64 = w.iter().filter(|x| **x > 10).map(|x| *x * 2).sum();
    a * 1000000 + b * 100000 + c * 10000 + e * 1000 + (d[0] % 1000) * 10 + (rg % 1000) + rl * 100000000 + rs * 10000000 + kk as i32 + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fmrev.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("fmrev.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(5)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "391805050 391805050",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn filter_map_step_by_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    let a: i32 = v.iter().filter(|x| **x > 1).map(|x| *x * 10).step_by(2).sum();
    let b: i32 = v.iter().filter(|x| **x > 1).map(|x| *x * 10).step_by(2).count() as i32;
    let c: i32 = v.iter().filter(|x| **x > 1).map(|x| *x * 10).step_by(n as usize).sum();
    let d: Vec<i32> = v.iter().filter(|x| **x > 1).map(|x| *x * 10).step_by(2).collect();
    let e: i32 = v.iter().rev().filter(|x| **x > 1).map(|x| *x * 10).step_by(2).sum();
    let g: Vec<i32> = v.iter().rev().filter(|x| **x > 1).map(|x| *x * 10).step_by(2).collect();
    let h: i32 = v.iter().filter(|x| **x > 1).map(|x| *x * 10).step_by(9).sum();
    let mut rd: i32 = 0;
    for x in d.iter() { rd = rd * 100 + *x; }
    let mut rg: i32 = 0;
    for x in g.iter() { rg = rg * 100 + *x; }
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("b"));
    sv.push(String::from("ccc"));
    let s2: Vec<String> = sv.iter().filter(|s| s.len() > 1).map(|s| s.clone()).step_by(1).collect();
    let rl: i32 = s2.len() as i32;
    let mut rs: i32 = 0;
    for s in s2.iter() { rs = rs + s.len() as i32; }
    let mut w: Vec<i64> = Vec::new();
    w.push(10);
    w.push(20);
    w.push(30);
    let kk: i64 = w.iter().filter(|x| **x > 10).map(|x| *x * 2).step_by(2).sum();
    a * 10000000 + b * 1000000 + c * 10000 + rd * 100 + e * 10 + h + rl * 100000000 + rs * 10000000 + kk as i32 + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("fmsstep.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("fmsstep.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(1),e.run(2),e.run(3),e.run(9)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "853604860 852804860 852904860 852404860",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_split_at_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    let (a, b) = v.split_at(2);
    let mut r: i32 = (a.len() as i32) * 100 + (b.len() as i32) * 10;
    r = r * 100 + a[0] * 10 + a[1];
    r = r * 100 + b[0] * 10 + b[2];
    let (c, d) = v.split_at(0);
    r = r + (c.len() as i32) * 100000 + (d.len() as i32) * 10000;
    let (e, g) = v.split_at(n as usize);
    r = r + (e.len() as i32) * 1000 + (g.len() as i32) * 100;
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("bb"));
    sv.push(String::from("cc"));
    let (sa, sb) = sv.split_at(1);
    let mut rs: i32 = (sa.len() as i32) * 10 + sb.len() as i32;
    if sa[0] == "aa" { rs = rs + 1000; }
    if sb[0] == "bb" { rs = rs + 2000; }
    if sb[1] == "cc" { rs = rs + 4000; }
    r + rs * 100000000
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("splita.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("splita.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(2),e.run(5)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1122682487 1122684287 1122686987",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_split_at_out_of_bounds_traps() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    let (a, b) = v.split_at(n as usize);
    (a.len() + b.len()) as i32
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("splitaoob.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("splitaoob.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  try{e.run(2);console.log('NO-TRAP');}catch(err){console.log('TRAP');}});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "TRAP",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_split_first_rustc_parity() {
    let src = r#"
struct Box2 { xs: Vec<i32> }
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(7);
    v.push(8);
    v.push(9);
    let mut r: i32 = 0;
    if let Some((first, rest)) = v.split_first() {
        r = *first * 100 + (rest.len() as i32) * 10 + rest[0];
        r = r * 10 + rest[1];
        let mut s: i32 = 0;
        for x in rest.iter() { s = s * 10 + *x; }
        r = r + s;
    }
    let orig: i32 = v.len() as i32;
    let mut e: Vec<i32> = Vec::new();
    let mut re: i32 = 0;
    if let Some((x, rest2)) = e.split_first() {
        re = *x + rest2.len() as i32;
    } else {
        re = -1;
    }
    let mut w: Vec<i64> = Vec::new();
    w.push(10);
    let mut rw: i64 = 0;
    if let Some((x, rest)) = w.split_first() {
        rw = *x + rest.len() as i64;
    }
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("b"));
    sv.push(String::from("ccc"));
    let mut rs: i32 = 0;
    if let Some((first, rest)) = sv.split_first() {
        if first == "aa" { rs = rs + 100; }
        rs = rs + (first.len() as i32) * 10 + rest.len() as i32;
        if rest[1] == "ccc" { rs = rs + 1000; }
        let mut t: String = rest[0].clone();
        if t == "b" { rs = rs + 2000; }
    }
    let mut b: Box2 = Box2 { xs: Vec::new() };
    b.xs.push(4);
    b.xs.push(5);
    let mut rf: i32 = 0;
    if let Some((first, rest)) = b.xs.split_first() {
        rf = *first * 10 + rest.len() as i32;
    }
    let mut sk: i32 = 0;
    if let Some((_, rest)) = v.split_first() { sk = (rest.len() as i32) * 10 + rest[0]; }
    let mut sf: i32 = 0;
    if let Some((first, _)) = v.split_first() { sf = *first; }
    let mut one: Vec<i32> = Vec::new();
    one.push(1);
    let mut r1: i32 = 0;
    if let Some((first, rest)) = one.split_first() {
        r1 = *first + rest.len() as i32;
    }
    r * 10000000 + orig * 1000000 + re * 100000 + (rw as i32) * 1000 + rs * 10 + rf + r1 + sk * 1000000 + sf * 100000000 + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("splitfirst.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("splitfirst.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1496497230 1496497230",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_split_last_rustc_parity() {
    let src = r#"
struct Box2 { xs: Vec<i32> }
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(7);
    v.push(8);
    v.push(9);
    let mut r: i32 = 0;
    if let Some((last, rest)) = v.split_last() {
        r = *last * 100 + (rest.len() as i32) * 10 + rest[0];
        r = r * 10 + rest[1];
        let mut s: i32 = 0;
        for x in rest.iter() { s = s * 10 + *x; }
        r = r + s;
    }
    let orig: i32 = v.len() as i32;
    let mut e: Vec<i32> = Vec::new();
    let mut re: i32 = 0;
    if let Some((last, rest2)) = e.split_last() {
        re = *last + rest2.len() as i32;
    } else {
        re = -1;
    }
    let mut w: Vec<i64> = Vec::new();
    w.push(10);
    let mut rw: i64 = 0;
    if let Some((last, rest)) = w.split_last() {
        rw = *last + rest.len() as i64;
    }
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("b"));
    sv.push(String::from("ccc"));
    let mut rs: i32 = 0;
    if let Some((last, rest)) = sv.split_last() {
        if last == "ccc" { rs = rs + 100; }
        rs = rs + (last.len() as i32) * 10 + rest.len() as i32;
        if rest[1] == "b" { rs = rs + 1000; }
        if rest[0] == "aa" { rs = rs + 2000; }
    }
    let mut b: Box2 = Box2 { xs: Vec::new() };
    b.xs.push(4);
    b.xs.push(5);
    let mut rf: i32 = 0;
    if let Some((last, rest)) = b.xs.split_last() {
        rf = *last * 10 + rest.len() as i32;
    }
    let mut sk: i32 = 0;
    if let Some((_, rest)) = v.split_last() { sk = (rest.len() as i32) * 10 + rest[0]; }
    let mut sf: i32 = 0;
    if let Some((last, _)) = v.split_last() { sf = *last; }
    let mut one: Vec<i32> = Vec::new();
    one.push(1);
    let mut r1: i32 = 0;
    if let Some((last, rest)) = one.split_last() {
        r1 = *last + rest.len() as i32;
    }
    r * 10000000 + orig * 1000000 + re * 100000 + (rw as i32) * 1000 + rs * 10 + rf + r1 + sk * 1000000 + sf * 100000000 + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("splitlast.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("splitlast.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "660860 660860",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn match_split_edge_rustc_parity() {
    let src = r#"
struct Box2 { xs: Vec<i32> }
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(7);
    v.push(8);
    v.push(9);
    let a: i32 = match v.split_first() {
        Some((x, rest)) => *x * 100 + (rest.len() as i32) * 10 + rest[0],
        None => -1,
    };
    let mut b: i32 = 0;
    match v.split_last() {
        Some((x, rest)) => { b = *x * 100 + (rest.len() as i32) * 10 + rest[1]; },
        None => { b = -2; }
    }
    let mut e: Vec<i32> = Vec::new();
    let mut c: i32 = 0;
    match e.split_first() {
        Some((x, rest)) => { c = *x + rest.len() as i32; },
        None => { c = -3; }
    }
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("b"));
    sv.push(String::from("ccc"));
    let mut d: i32 = 0;
    match sv.split_last() {
        Some((last, rest)) => {
            if last == "ccc" { d = d + 100; }
            d = d + (rest.len() as i32) * 10;
            if rest[1] == "b" { d = d + 10; }
        }
        None => { d = -4; }
    }
    let mut bx: Box2 = Box2 { xs: Vec::new() };
    bx.xs.push(4);
    bx.xs.push(5);
    let mut g: i32 = 0;
    match bx.xs.split_first() {
        Some((x, rest)) => { g = *x * 10 + rest.len() as i32; },
        None => { g = -5; }
    }
    let mut w: i32 = 0;
    match v.split_last() {
        Some((x, _)) => { w = *x; },
        _ => { w = -6; }
    }
    let orig: i32 = v.len() as i32;
    a * 10000000 + b * 100000 + c * 1000 + d * 10 + g + w * 100000000 + orig * 1000000 + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("matchsplit.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("matchsplit.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-314136251 -314136251",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn match_split_guard_rustc_parity() {
    let src = r#"
struct Box2 { xs: Vec<i32> }
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(9);
    v.push(1);
    v.push(4);
    let mut a: i32 = 0;
    match v.split_first() {
        Some((x, rest)) if *x > 5 => { a = *x * 100 + (rest.len() as i32) * 10; },
        _ => { a = -1; }
    }
    let mut b: i32 = 0;
    match v.split_first() {
        Some((x, rest)) if *x < 5 => { b = *x; },
        _ => { b = -2; }
    }
    let mut c: i32 = 0;
    match v.split_last() {
        Some((x, rest)) if *x > 5 => { c = *x * 10; },
        _ => { c = -3; }
    }
    let mut d: i32 = 0;
    match v.split_last() {
        Some((x, rest)) if *x > 5 => { d = *x + rest.len() as i32; },
        _ => { d = -4; }
    }
    let mut w: Vec<i32> = Vec::new();
    let mut e: i32 = 0;
    match w.split_first() {
        Some((x, rest)) if *x > 5 => { e = *x + rest.len() as i32; },
        _ => { e = -5; }
    }
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("bb"));
    let mut g: i32 = 0;
    match sv.split_first() {
        Some((first, rest)) if first == "aa" => { g = 100 + rest.len() as i32; },
        _ => { g = -6; }
    }
    let mut h: i32 = 0;
    match sv.split_last() {
        Some((last, rest)) if last == "zz" => { h = 1; },
        _ => { h = -7; }
    }
    let mut i: i32 = 0;
    match v.split_first() {
        Some((x, rest)) if rest.len() > 1 && *x < 100 => { i = rest[1] * 10 + rest[0]; },
        _ => { i = -8; }
    }
    let mut kv: Vec<i64> = Vec::new();
    kv.push(20);
    kv.push(30);
    let mut j: i64 = 0;
    match kv.split_last() {
        Some((x, rest)) if *x > 25 => { j = *x + rest.len() as i64; },
        _ => { j = -9; }
    }
    let mut bx: Box2 = Box2 { xs: Vec::new() };
    bx.xs.push(7);
    let mut k: i32 = 0;
    match bx.xs.split_first() {
        Some((x, _)) if *x > 5 => { k = *x; },
        _ => { k = -10; }
    }
    let val: i32 = match v.split_first() {
        Some((x, _)) if *x > 5 => 1000,
        _ => -1000,
    };
    let orig: i32 = v.len() as i32;
    a * 10000000 + b * 1000000 + c * 100000 + d * 10000 + e * 1000 + g * 100 + h * 10 + i
        + (j as i32) * 1000 + k * 100 + val + orig * 100000 + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("matchsplitguard.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("matchsplitguard.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "608063179 608063179",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn match_split_at_rustc_parity() {
    let src = r#"
struct W { xs: Vec<i32> }
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    let mut a: i32 = 0;
    match v.split_at(2) {
        (x, y) => { a = x[0] * 100 + x[1] * 10 + y[0]; }
    }
    let b: i32 = match v.split_at(3) {
        (x, y) => x.len() as i32 * 100 + y.len() as i32 * 10 + y[1],
    };
    let mut c: i32 = 0;
    match v.split_at(0) {
        (x, y) => { c = x.len() as i32 * 10 + y[0]; }
    }
    let mut d: i32 = 0;
    match v.split_at(5) {
        (x, y) => { d = x[4] * 10 + y.len() as i32; }
    }
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("b"));
    sv.push(String::from("ccc"));
    let mut e: i32 = 0;
    match sv.split_at(1) {
        (x, y) => {
            if x[0] == "aa" { e = e + 100; }
            e = e + (x.len() as i32) * 10 + y.len() as i32;
            if y[1] == "ccc" { e = e + 1000; }
        }
    }
    let mut w: W = W { xs: Vec::new() };
    w.xs.push(4);
    w.xs.push(5);
    w.xs.push(6);
    let mut g: i32 = 0;
    match w.xs.split_at(1) {
        (x, _) => { g = x[0] * 10 + x.len() as i32; }
    }
    let mut kv: Vec<i64> = Vec::new();
    kv.push(10);
    kv.push(20);
    kv.push(30);
    let mut h: i64 = 0;
    match kv.split_at(1) {
        (x, y) => { h = x[0] + y[0] * 10 + y[1]; }
    }
    a * 10000000 + b * 100000 + c * 1000 + d * 10 + e + g * 1000000 + (h as i32) * 100 + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("matchsplita.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("matchsplita.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1303526612 1303526612",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn match_split_at_guard_rustc_parity() {
    let src = r#"
struct W { xs: Vec<i32> }
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(9);
    v.push(1);
    v.push(4);
    v.push(7);
    let mut a: i32 = 0;
    match v.split_at(2) {
        (x, y) if x[0] > 5 => { a = x[0] * 100 + x[1] * 10 + y[0]; },
        _ => { a = -1; }
    }
    let mut b: i32 = 0;
    match v.split_at(3) {
        (x, y) if x[0] < 5 => { b = x[0]; },
        _ => { b = -2; }
    }
    let c: i32 = match v.split_at(2) {
        (x, y) if y.len() > 1 => x.len() as i32 * 100 + y[0] * 10 + y[1],
        _ => -3,
    };
    let d: i32 = match v.split_at(0) {
        (x, y) if x.len() > 0 => 1,
        _ => -30,
    };
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("b"));
    let mut e: i32 = 0;
    match sv.split_at(1) {
        (x, y) if x[0] == "aa" => { e = 100 + y.len() as i32; },
        _ => { e = -4; }
    }
    let mut f: i32 = 0;
    match sv.split_at(0) {
        (x, y) if x.len() > 0 => { f = 1; },
        _ => { f = -40; }
    }
    let mut w: W = W { xs: Vec::new() };
    w.xs.push(6);
    w.xs.push(2);
    let mut g: i32 = 0;
    match w.xs.split_at(1) {
        (x, _) if x[0] > 5 => { g = x[0] * 10; },
        _ => { g = -5; }
    }
    let mut kv: Vec<i64> = Vec::new();
    kv.push(20);
    kv.push(30);
    let mut h: i64 = 0;
    match kv.split_at(1) {
        (x, y) if y[0] > 25 => { h = x[0] + y[0]; },
        _ => { h = -6; }
    }
    a * 10000000 + b * 1000000 + c * 100000 + d * 10000 + e * 1000 + f * 100 + g * 10 + (h as i32) + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("matchsplitaguard.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("matchsplitaguard.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "572563058 572563058",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_split_at_pair_rustc_parity() {
    let src = r#"
struct W { xs: Vec<i32> }
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    v.push(4);
    v.push(5);
    let t = v.split_at(2);
    let (a, b) = t;
    let mut r: i32 = a[0] * 100 + a[1] * 10 + b[0];
    let (c, d) = t;
    r = r * 10 + c.len() as i32 + d.len() as i32;
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("aa"));
    sv.push(String::from("b"));
    sv.push(String::from("ccc"));
    let p = sv.split_at(1);
    let (x, y) = p;
    if x[0] == "aa" { r = r + 1000; }
    if y[1] == "ccc" { r = r + 2000; }
    let mut w: W = W { xs: Vec::new() };
    w.xs.push(6);
    w.xs.push(7);
    let q = w.xs.split_at(1);
    let (g, h) = q;
    r = r * 10 + g[0] + h[0];
    let mut kv: Vec<i64> = Vec::new();
    kv.push(10);
    kv.push(20);
    kv.push(30);
    let kp = kv.split_at(1);
    let (kx, ky) = kp;
    r = r * 10 + (kx[0] + ky[0] + ky[1]) as i32;
    let orig: i32 = v.len() as i32;
    r * 10 + orig + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("splitpair.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("splitpair.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4236905 4236905",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_split_at_pair_out_of_bounds_traps() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    let t = v.split_at(n as usize);
    let (a, b) = t;
    (a.len() + b.len()) as i32
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("splitpairoob.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("splitpairoob.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  try{e.run(2);console.log('NO-TRAP');}catch(err){console.log('TRAP');}});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "TRAP",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_minmax_string_rustc_parity() {
    let src = r#"
struct Bag { xs: Vec<String> }
fn f(n: i32) -> i32 {
    let mut v: Vec<String> = Vec::new();
    v.push(String::from("pear"));
    v.push(String::from("apple"));
    v.push(String::from("zebra"));
    v.push(String::from("fig"));
    let mut a: i32 = 0;
    if let Some(m) = v.iter().min() {
        a = m.len() as i32;
        if m.as_str() == "apple" { a = a + 100; }
    }
    let mut b: i32 = 0;
    if let Some(m) = v.iter().max() {
        b = m.len() as i32;
        if m.as_str() == "zebra" { b = b + 100; }
    }
    let mut c: i32 = 0;
    if let Some(m) = v.iter().filter(|s| s.len() > 4).min() {
        c = m.len() as i32;
        if m.as_str() == "apple" { c = c + 1000; }
    }
    let mut e: Vec<String> = Vec::new();
    let mut d: i32 = 0;
    if let Some(m) = e.iter().min() {
        d = m.len() as i32;
    } else {
        d = -1;
    }
    let mut bag: Bag = Bag { xs: Vec::new() };
    bag.xs.push(String::from("bb"));
    bag.xs.push(String::from("aa"));
    let mut g: i32 = 0;
    if let Some(m) = bag.xs.iter().min() {
        g = m.len() as i32;
        if m.as_str() == "aa" { g = g + 10; }
    }
    let mut iv: Vec<i32> = Vec::new();
    iv.push(5);
    iv.push(2);
    iv.push(9);
    let mut h: i32 = 0;
    if let Some(m) = iv.iter().min() { h = *m; }
    let mut i: i32 = 0;
    if let Some(m) = iv.iter().max() { i = *m; }
    a * 1000000 + b * 10000 + c * 100 + d * 10 + g + h * 100 + i * 100000000 + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("minmaxstr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("minmaxstr.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1006150702 1006150702",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_minmax_by_string_rustc_parity() {
    let src = r#"
struct Bag { xs: Vec<String> }
fn f(n: i32) -> i32 {
    let mut v: Vec<String> = Vec::new();
    v.push(String::from("aaaa"));
    v.push(String::from("bbb"));
    v.push(String::from("cccc"));
    v.push(String::from("dd"));
    let mut a: i32 = 0;
    if let Some(m) = v.iter().min_by(|x, y| x.len().cmp(&y.len())) {
        a = m.len() as i32;
        if m.as_str() == "dd" { a = a + 100; }
    }
    let mut b: i32 = 0;
    if let Some(m) = v.iter().max_by(|x, y| x.len().cmp(&y.len())) {
        b = m.len() as i32;
        if m.as_str() == "aaaa" { b = b + 10; }
        if m.as_str() == "cccc" { b = b + 20; }
    }
    let mut c: i32 = 0;
    if let Some(m) = v.iter().filter(|s| s.len() > 3).min_by(|x, y| x.len().cmp(&y.len())) {
        c = m.len() as i32;
        if m.as_str() == "aaa" { c = c + 1; }
        if m.as_str() == "aaaa" { c = c + 2; }
        if m.as_str() == "bbb" { c = c + 3; }
    }
    let mut e: Vec<String> = Vec::new();
    let mut d: i32 = 0;
    if let Some(m) = e.iter().min_by(|x, y| x.len().cmp(&y.len())) {
        d = m.len() as i32;
    } else {
        d = -1;
    }
    let mut bag: Bag = Bag { xs: Vec::new() };
    bag.xs.push(String::from("mm"));
    bag.xs.push(String::from("n"));
    let mut g: i32 = 0;
    if let Some(m) = bag.xs.iter().max_by(|x, y| x.len().cmp(&y.len())) {
        g = m.len() as i32;
        if m.as_str() == "mm" { g = g + 5; }
    }
    let mut iv: Vec<i32> = Vec::new();
    iv.push(5);
    iv.push(2);
    iv.push(9);
    let mut h: i32 = 0;
    if let Some(m) = iv.iter().min_by(|x, y| x.cmp(y)) { h = *m; }
    let mut i: i32 = 0;
    if let Some(m) = iv.iter().max_by(|x, y| x.cmp(y)) { i = *m; }
    a * 10000000 + b * 1000000 + c * 10000 + d * 100 + g * 10 + h * 100000 + i * 100000000 + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("minmaxbystr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("minmaxbystr.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1944259970 1944259970",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_fold_string_rustc_parity() {
    let src = r#"
struct Bag { xs: Vec<String> }
fn f(n: i32) -> i32 {
    let mut v: Vec<String> = Vec::new();
    v.push(String::from("ab"));
    v.push(String::from("cde"));
    v.push(String::from("f"));
    let a: i32 = v.iter().fold(0, |acc, s| acc + s.len() as i32);
    let b: i32 = v.iter().fold(100, |acc, s| acc + s.len() as i32 * 2);
    let c: i32 = v.iter().fold(0, |acc, s| acc + if s.as_str() == "ab" { 10 } else { 1 });
    let ok: bool = v.iter().fold(true, |acc, s| acc && s.len() > 0);
    let d: i32 = if ok { 7 } else { 8 };
    let mut e: Vec<String> = Vec::new();
    let f0: i32 = e.iter().fold(42, |acc, s| acc + s.len() as i32);
    let mut bag: Bag = Bag { xs: Vec::new() };
    bag.xs.push(String::from("xy"));
    bag.xs.push(String::from("z"));
    let g: i32 = bag.xs.iter().fold(0, |acc, s| acc + s.len() as i32);
    let mut iv: Vec<i32> = Vec::new();
    iv.push(2);
    iv.push(3);
    let h: i32 = iv.iter().fold(0, |acc, x| acc + *x);
    a * 1000000 + b * 10000 + c * 100 + d * 10 + f0 + g * 1000 + h + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("foldstr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("foldstr.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7124317 7124317",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_flat_map_sum_count_rustc_parity() {
    let src = r#"
struct Bag { xs: Vec<i32> }
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    let a: i32 = v.iter().flat_map(|x| vec![*x, *x * 10]).sum();
    let b: i32 = v.iter().flat_map(|x| vec![*x, 5]).count() as i32;
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("ab"));
    sv.push(String::from("c"));
    let c: i32 = sv.iter().flat_map(|s| vec![s.len() as i32, 1]).sum();
    let d: i32 = sv.iter().flat_map(|s| vec![s.clone(), s.clone()]).count() as i32;
    let mut bag: Bag = Bag { xs: Vec::new() };
    bag.xs.push(4);
    bag.xs.push(6);
    let g: i32 = bag.xs.iter().flat_map(|x| vec![*x * 2, *x + 1]).sum();
    let empty: Vec<i32> = Vec::new();
    let h: i32 = empty.iter().flat_map(|x| vec![*x, *x]).sum();
    let i: i32 = empty.iter().flat_map(|x| vec![*x, *x]).count() as i32;
    a * 1000000 + b * 10000 + c * 1000 + d * 100 + g * 10 + h + i + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("flatmap.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("flatmap.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "66065720 66065720",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_flat_map_collect_rustc_parity() {
    let src = r#"
struct Bag { xs: Vec<i32> }
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    let w: Vec<i32> = v.iter().flat_map(|x| vec![*x, *x * 10]).collect();
    let mut r: i32 = w.len() as i32 * 1000;
    r = r + w[0] * 1 + w[1] * 2 + w[3] * 3 + w[5];
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("ab"));
    sv.push(String::from("c"));
    let t: Vec<String> = sv.iter().flat_map(|s| vec![s.clone(), String::from("z")]).collect();
    r = r + t.len() as i32 * 10;
    if t[0] == "ab" { r = r + 1; }
    if t[1] == "z" { r = r + 2; }
    if t[2] == "c" { r = r + 4; }
    let mut bag: Bag = Bag { xs: Vec::new() };
    bag.xs.push(4);
    bag.xs.push(6);
    let u: Vec<i32> = bag.xs.iter().flat_map(|x| vec![*x + 1]).collect();
    let mut s: i32 = u.len() as i32 * 100;
    s = s + u[0] * 10 + u[1];
    let empty: Vec<i32> = Vec::new();
    let z: Vec<i32> = empty.iter().flat_map(|x| vec![*x, *x]).collect();
    r * 100000 + s * 100 + z.len() as i32 + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("flatmapcollect.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("flatmapcollect.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "615825700 615825700",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_flat_map_vec_closure_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    v.push(3);
    let mut w: Vec<i32> = Vec::new();
    w.push(10);
    w.push(20);
    let a: i32 = v.iter().flat_map(|_x| w.clone()).sum();
    let b: i32 = v.iter().flat_map(|_x| w.clone()).count() as i32;
    let empty: Vec<i32> = Vec::new();
    let c: i32 = empty.iter().flat_map(|_x| w.clone()).sum();
    let d: i32 = empty.iter().flat_map(|_x| w.clone()).count() as i32;
    let mut sv: Vec<String> = Vec::new();
    sv.push(String::from("ab"));
    sv.push(String::from("c"));
    let e: i32 = v.iter().flat_map(|_x| sv.clone()).count() as i32;
    let mut ww: Vec<i32> = Vec::new();
    ww.push(7);
    let g: i32 = v.iter().flat_map(|_x| ww.clone()).sum();
    a * 100000 + b * 10000 + c * 1000 + d * 100 + e * 10 + g + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("flatmapvecclo.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("flatmapvecclo.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "9060081 9060081",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_flat_map_field_call_closure_rustc_parity() {
    let src = r#"
struct Bag { xs: Vec<i32>, names: Vec<String> }
fn mk() -> Vec<i32> {
    let mut w: Vec<i32> = Vec::new();
    w.push(3);
    w.push(4);
    w
}
fn f(n: i32) -> i32 {
    let mut v: Vec<i32> = Vec::new();
    v.push(1);
    v.push(2);
    let mut bag: Bag = Bag { xs: Vec::new(), names: Vec::new() };
    bag.xs.push(10);
    bag.xs.push(20);
    bag.names.push(String::from("ab"));
    bag.names.push(String::from("c"));
    let a: i32 = v.iter().flat_map(|_x| bag.xs.clone()).sum();
    let b: i32 = v.iter().flat_map(|_x| bag.xs.clone()).count() as i32;
    let c: i32 = v.iter().flat_map(|_x| bag.names.clone()).count() as i32;
    let d: i32 = v.iter().flat_map(|_x| mk()).sum();
    let e: i32 = v.iter().flat_map(|_x| mk()).count() as i32;
    let w: Vec<i32> = v.iter().flat_map(|_x| bag.xs.clone()).collect();
    let x: Vec<i32> = v.iter().flat_map(|_x| mk()).collect();
    let y: Vec<String> = v.iter().flat_map(|_x| bag.names.clone()).collect();
    let r: i32 = a * 1000000 + b * 10000 + c * 1000 + d * 100 + e * 10 + w.len() as i32;
    let r2: i32 = w[0] + w[3] * 2 + x[0] * 3 + x[2] * 4 + y[0].len() as i32 + y[2].len() as i32 * 2;
    r * 1000 + r2 + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("flatmapfx.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("flatmapfx.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-84098067 -84098067",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_parse_result_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut r: i32 = 0;
    let s: String = String::from("-42");
    let a = s.parse::<i32>();
    r = r * 100 + a.unwrap_or(-1);
    let a2 = s.parse::<i32>();
    let mut b: i32 = 0;
    match a2 {
        Ok(v) => { b = v; },
        Err(_) => { b = 99; }
    }
    r = r * 1000 + b;
    let t: String = String::from("7");
    let good = t.parse::<i32>();
    r = r * 10 + if good.is_ok() { 1 } else { 0 };
    let good2 = t.parse::<i32>();
    r = r * 100 + good2.expect("num");
    let bad: String = String::from("x");
    let e = bad.parse::<i32>();
    r = r * 10 + if e.is_err() { 1 } else { 0 };
    let e2 = bad.parse::<i32>();
    r = r * 100 + e2.unwrap_or(9);
    let empty: String = String::new();
    let em = empty.parse::<i32>();
    r = r * 10 + if em.is_err() { 1 } else { 0 };
    let fs: String = String::from("1.5");
    let fv = fs.parse::<f64>();
    r = r * 100 + (fv.unwrap_or(0.0) as i32);
    let fneg: String = String::from("-2.25");
    let f2 = fneg.parse::<f64>().unwrap_or(0.0);
    r = r * 100 + (f2 * 100.0) as i32;
    let u2 = s.parse::<i32>();
    r = r * 100 + u2.unwrap();
    r + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("parseres.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("parseres.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "763834818 763834818",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_parse_question_rustc_parity() {
    let src = r#"
fn inner_ok(s: String) -> Result<i32, i32> {
    let v: i32 = s.parse::<i32>().map_err(|_| 1)?;
    Ok(v * 2)
}
fn inner_untyped(s: String) -> Result<i32, i32> {
    let v = s.parse::<i32>().map_err(|_| 1)?;
    Ok(v + 100)
}
fn inner_f(s: String) -> Result<i32, i32> {
    let f = s.parse::<f64>().map_err(|_| 1)?;
    Ok((f * 10.0) as i32)
}
fn f(n: i32) -> i32 {
    let mut r: i32 = 0;
    r = r * 1000 + inner_ok(String::from("7")).unwrap_or(-1);
    r = r * 1000 + inner_ok(String::from("x")).unwrap_or(-2);
    r = r * 1000 + inner_untyped(String::from("5")).unwrap_or(-3);
    r = r * 1000 + inner_untyped(String::from("")).unwrap_or(-4);
    r = r * 1000 + inner_f(String::from("1.5")).unwrap_or(-5);
    r = r * 1000 + inner_f(String::from("no")).unwrap_or(-6);
    let m = match inner_ok(String::from("3")) { Ok(v) => v, Err(_) => -7 };
    r = r * 10 + m;
    r + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("parseq.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("parseq.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-165071942 -165071942",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_parse_question_subset() {
    let src = r#"
fn inner_ok(s: String) -> Result<i32, i32> {
    let v: i32 = s.parse::<i32>()?;
    Ok(v * 2)
}
fn inner_untyped(s: String) -> Result<i32, i32> {
    let v = s.parse::<i32>()?;
    Ok(v + 100)
}
fn f(n: i32) -> i32 {
    let mut r: i32 = 0;
    r = r * 100 + inner_ok(String::from("7")).unwrap_or(-1);
    r = r * 100 + inner_ok(String::from("x")).unwrap_or(-2);
    r = r * 100 + inner_untyped(String::from("5")).unwrap_or(-3);
    r = r * 100 + inner_untyped(String::from("")).unwrap_or(-4);
    r + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("parseq2.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("parseq2.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "13990496 13990496",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_parse_literal_receiver_rustc_parity() {
    let src = r#"
fn inn() -> Result<i32, i32> {
    let v = "11".parse::<i32>().map_err(|_| 1)?;
    Ok(v)
}
fn inn_bad() -> Result<i32, i32> {
    let v = "no".parse::<i32>().map_err(|_| 1)?;
    Ok(v)
}
fn f(n: i32) -> i32 {
    let mut r: i32 = 0;
    r = r * 10 + "42".parse::<i32>().unwrap_or(-1);
    r = r * 10 + "x".parse::<i32>().unwrap_or(-2);
    r = r * 10 + "-7".parse::<i32>().unwrap();
    r = r * 10 + "9".parse::<i32>().expect("num");
    r = r * 10 + if "5".parse::<i32>().is_ok() { 1 } else { 0 };
    r = r * 10 + if "z".parse::<i32>().is_err() { 1 } else { 0 };
    let fv: f64 = "2.5".parse::<f64>().unwrap_or(0.0);
    r = r * 10 + (fv * 10.0) as i32;
    r = r * 10 + inn().unwrap_or(-9);
    r = r * 10 + inn_bad().unwrap_or(-8);
    r + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("parselit.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("parselit.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "-121053694 -121053694",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_parse_literal_receiver_subset() {
    let src = r#"
fn inn(bad: bool) -> Result<i32, i32> {
    let v = if bad { "no".parse::<i32>()? } else { "13".parse::<i32>()? };
    Ok(v)
}
fn f(n: i32) -> i32 {
    let mut r: i32 = 0;
    r = r * 10 + inn(false).unwrap_or(-1);
    r = r * 10 + inn(true).unwrap_or(-2);
    r + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("parselit2.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("parselit2.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "128 128",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_format_precision16_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let a: f64 = 1.0 / 3.0;
    if format!("{:.16}", a) == "0.3333333333333333" { m = m + 1; }
    let b: f64 = 2.0 / 3.0;
    if format!("{:.16}", b) == "0.6666666666666666" { m = m + 2; }
    let c: f64 = 0.1;
    if format!("{:.16}", c) == "0.1000000000000000" { m = m + 4; }
    let d: f64 = 0.5;
    if format!("{:.16}", d) == "0.5000000000000000" { m = m + 8; }
    let e: f64 = 0.9;
    if format!("{:.16}", e) == "0.9000000000000000" { m = m + 16; }
    let g: f64 = 1.5;
    if format!("{:.16}", g) == "1.5000000000000000" { m = m + 32; }
    let h: f64 = 2.25;
    if format!("{:.16}", h) == "2.2500000000000000" { m = m + 64; }
    let i: f64 = 1234567890123456.0;
    if format!("{:.16}", i) == "1234567890123456.0000000000000000" { m = m + 128; }
    let j: f64 = -1.0 / 3.0;
    if format!("{:.16}", j) == "-0.3333333333333333" { m = m + 256; }
    let k: f32 = 1.0 / 3.0;
    if format!("{:.16}", k) == "0.3333333432674408" { m = m + 512; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("f16.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("f16.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn static_array_consts_rustc_parity() {
    let src = r#"
static TABLE: [i32; 4] = [7, 8, 9, 10];
const SMALL: [i64; 2] = [11, 13];
const EMPTY: [i32; 0] = [];
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    if TABLE[3] == 10 { m = m + 1; }
    if TABLE.len() == 4 { m = m + 2; }
    if !TABLE.is_empty() { m = m + 4; }
    let i: i32 = 2;
    if TABLE[i as usize] == 9 { m = m + 8; }
    let copy: [i32; 4] = TABLE;
    if copy[1] == 8 { m = m + 16; }
    if SMALL[0] + SMALL[1] == 24 { m = m + 32; }
    if EMPTY.is_empty() && EMPTY.len() == 0 { m = m + 64; }
    m * 100 + TABLE[n as usize]
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("staticarr.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("staticarr.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "12707 12710",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn static_array_out_of_bounds_traps() {
    let src = r#"
static TABLE: [i32; 3] = [7, 8, 9];
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { TABLE[5] }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("staticarroob.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("staticarroob.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  try{e.run(0);console.log('NO-TRAP');}catch(err){console.log('TRAP');}});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "TRAP",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn static_array_for_iter_rustc_parity() {
    let src = r#"
static TABLE: [i32; 4] = [3, 1, 4, 2];
const BIG: [i64; 3] = [10, 20, 30];
fn f(n: i32) -> i32 {
    let mut s: i32 = 0;
    for x in TABLE { s = s * 10 + x; }
    let mut t: i32 = 0;
    for x in TABLE.iter() { t = t * 10 + *x; }
    let mut v: i64 = 0;
    for x in BIG.iter() { v = v + *x; }
    let mut w: i32 = 0;
    for x in TABLE { if x % 2 == 0 { w = w + x; } }
    let mut q: i32 = 0;
    for x in TABLE.iter() { q = q + x; }
    s * 100000 + t * 10000 + (v as i32) * 100 + w * 10 + q + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("staticarrfor.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("staticarrfor.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "345626070 345626070",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn static_array_iter_adapters_rustc_parity() {
    let src = r#"
static TABLE: [i32; 4] = [3, 8, 5, 10];
const SMALL: [i64; 3] = [10, 20, 30];
fn f(n: i32) -> i32 {
    let mut a: i32 = 0;
    for x in TABLE.iter().rev() { a = a * 10 + *x; }
    let mut b: i32 = 0;
    for x in TABLE.iter().filter(|v| **v > 4) { b = b + *x; }
    let mut c: i32 = 0;
    for (i, x) in TABLE.iter().enumerate() { c = c + i as i32 * *x; }
    let mut d: i32 = 0;
    for x in TABLE.iter().map(|v| v * 2) { d = d + x; }
    let mut e: i64 = 0;
    for x in SMALL.iter().rev() { e = e * 10 + *x; }
    a * 100000 + b * 10000 + c * 100 + d + (e as i32 / 1000) + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("staticarradapters.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("staticarradapters.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1058534855 1058534855",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn struct_statics_rustc_parity() {
    let src = r#"
#[derive(Clone, Copy)]
struct Pt { x: i32, y: i32 }
struct Box2 { a: i32, b: i64, c: bool }
static P: Pt = Pt { y: 4, x: 3 };
const Q: Pt = Pt { x: 10, y: 20 };
static B: Box2 = Box2 { a: 5, b: 7000000000, c: true };
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    if P.x == 3 { m = m + 1; }
    if P.y == 4 { m = m + 2; }
    if Q.x + Q.y == 30 { m = m + 4; }
    let q: Pt = P;
    if q.x * 10 + q.y == 34 { m = m + 8; }
    let r: Pt = Q;
    if r.y == 20 { m = m + 16; }
    if B.a == 5 { m = m + 32; }
    if B.b == 7000000000 { m = m + 128; }
    if B.c { m = m + 64; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("structstatics.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("structstatics.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn struct_static_methods_rustc_parity() {
    let src = r#"
#[derive(Clone, Copy)]
struct Pt { x: i32, y: i32 }
impl Pt {
    fn sum(&self) -> i32 { self.x + self.y }
    fn scaled(&self, k: i32) -> i32 { self.x * k + self.y }
    fn moved(self) -> i32 { self.x * 100 + self.y }
}
fn mag(p: Pt) -> i32 { p.x * 10 + p.y }
static P: Pt = Pt { x: 3, y: 4 };
const Q: Pt = Pt { x: 10, y: 20 };
fn f(n: i32) -> i32 {
    let a: i32 = P.sum();
    let b: i32 = Q.scaled(2);
    let c: i32 = P.moved();
    let d: i32 = mag(Q);
    let e: i32 = Q.sum() + mag(P);
    a * 1000000 + b * 10000 + c * 100 + d + e + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("structstaticmeth.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("structstaticmeth.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "7430584 7430584",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn struct_statics_vec_new_rustc_parity() {
    let src = r#"
struct Bag { n: i32, items: Vec<i32> }
impl Bag {
    fn size(&self) -> i32 { self.n + self.items.len() as i32 }
}
struct Names { tag: i32, names: Vec<String> }
impl Names { fn chars(&self) -> i32 { self.tag + self.names.len() as i32 } }
static E: Bag = Bag { n: 5, items: Vec::new() };
const F: Bag = Bag { n: 2, items: Vec::new() };
static N: Names = Names { tag: 7, names: Vec::new() };
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    if E.n == 5 { m = m + 1; }
    if E.items.len() == 0 { m = m + 2; }
    if E.items.is_empty() { m = m + 4; }
    if E.size() == 5 { m = m + 8; }
    if F.size() == 2 { m = m + 16; }
    if N.chars() == 7 { m = m + 32; }
    let mut s: i32 = 0;
    for v in E.items.iter() { s = s + *v; }
    if s == 0 { m = m + 64; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("structstaticvecnew.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("structstaticvecnew.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn struct_statics_vec_extension() {
    let src = r#"
struct Bag { n: i32, items: Vec<i32> }
impl Bag {
    fn total(&self) -> i32 { self.n + self.items[0] + self.items[2] }
    fn size(&self) -> i32 { self.items.len() as i32 }
}
struct Names { tag: i32, names: Vec<String> }
impl Names {
    fn chars(&self) -> i32 { self.names[0].len() as i32 + self.names[1].len() as i32 }
}
static B: Bag = Bag { n: 3, items: vec![7, 8, 9] };
const C: Bag = Bag { n: 10, items: vec![1, 2, 3, 4] };
static N: Names = Names { tag: 2, names: vec!["ab", "cde"] };
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    if B.n == 3 { m = m + 1; }
    if B.items[1] == 8 { m = m + 2; }
    if B.items.len() == 3 { m = m + 4; }
    if !B.items.is_empty() { m = m + 8; }
    let mut s: i32 = 0;
    for v in B.items.iter() { s = s * 10 + *v; }
    if s == 789 { m = m + 16; }
    let mut r: i32 = 0;
    for v in C.items.iter().rev() { r = r * 10 + *v; }
    if r == 4321 { m = m + 32; }
    if B.total() == 19 { m = m + 64; }
    if C.size() == 4 { m = m + 128; }
    let t: String = N.names[1];
    if t.len() == 3 && N.tag == 2 { m = m + 256; }
    if N.chars() == 5 { m = m + 512; }
    let mut q: i32 = 0;
    for w in N.names.iter() { q = q + w.len() as i32; }
    if q == 5 { m = m + 1024; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("structstaticvecext.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("structstaticvecext.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_format_big_magnitude_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let a: f64 = 1.0e19;
    if format!("{:.2}", a) == "10000000000000000000.00" { m = m + 1; }
    let b: f64 = 9.3e18;
    if format!("{:.2}", b) == "9300000000000000000.00" { m = m + 2; }
    let c: f64 = 9007199254740992.0;
    if format!("{:.2}", c) == "9007199254740992.00" { m = m + 4; }
    let d: f64 = 1.2345678901234567e19;
    if format!("{:.2}", d) == "12345678901234567168.00" { m = m + 8; }
    let e: f64 = -1.5e19;
    if format!("{:.2}", e) == "-15000000000000000000.00" { m = m + 16; }
    let g: f64 = 1.0e20;
    if format!("{:.0}", g) == "100000000000000000000" { m = m + 32; }
    let h: f64 = 1.0e21;
    if format!("{:.6}", h) == "999999999999999868928.000000" { m = m + 64; }
    let i: f64 = 4.56e18;
    if format!("{:.16}", i) == "4560000000000000000.0000000000000000" { m = m + 128; }
    let j: f64 = 9.5e21;
    if format!("{:.2}", j) == "9500000000000001048576.00" { m = m + 256; }
    let k: f64 = 9.999999999999999e18;
    if format!("{:.2}", k) == "10000000000000000000.00" { m = m + 512; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("floatbig.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("floatbig.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "959 959",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn duration_zero_is_zero_rustc_parity() {
    let src = r#"
use std::time::Duration;
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let z: Duration = Duration::ZERO;
    if z.is_zero() { m = m + 1; }
    if z.as_secs() == 0 && z.as_millis() == 0 && z.as_nanos() == 0 { m = m + 2; }
    let a: Duration = Duration::from_millis(1500);
    if !a.is_zero() { m = m + 4; }
    let b: Duration = Duration::from_micros(1234567);
    if b.subsec_millis() == 234 && b.subsec_micros() == 234567 { m = m + 8; }
    let s: Duration = a + b;
    if s.as_millis() == 2734 { m = m + 16; }
    if (a * 2).as_secs() == 3 { m = m + 32; }
    if (Duration::from_secs(6) / 3).as_secs() == 2 { m = m + 64; }
    let sa: Duration = z.saturating_add(a);
    if sa.as_millis() == 1500 { m = m + 128; }
    let mx: Duration = z.max(a);
    if mx.as_millis() == 1500 { m = m + 256; }
    let mn: Duration = a.min(z);
    if mn.is_zero() { m = m + 512; }
    if a != z && z == Duration::ZERO { m = m + 1024; }
    let secs: f64 = a.as_secs_f64();
    if (secs * 10.0) as i32 == 15 { m = m + 2048; }
    let chk: Option<Duration> = a.checked_add(b);
    if chk.is_some() { m = m + 4096; }
    let f2: Duration = Duration::from_secs_f64(0.25);
    if f2.as_millis() == 250 { m = m + 16384; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("durationzero.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("durationzero.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "24575 24575",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_capacity_extend_fill_rustc_parity() {
    let src = r#"
struct Bag { xs: Vec<i32>, names: Vec<String> }
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let v: Vec<i32> = Vec::with_capacity(8);
    if v.capacity() == 8 { m = m + 1; }
    if v.len() == 0 { m = m + 2; }
    let mut w: Vec<i32> = vec![1, 2];
    let u: Vec<i32> = vec![3, 4, 5];
    w.extend_from_slice(&u);
    if w.len() == 5 && w[4] == 5 { m = m + 4; }
    if w.capacity() >= w.len() as usize { m = m + 8; }
    let mut z: Vec<i32> = vec![0, 0, 0, 0];
    z.fill(7);
    if z[0] == 7 && z[3] == 7 { m = m + 16; }
    let mut zs: Vec<String> = vec![String::from("a"), String::from("b")];
    zs.fill(String::from("xy"));
    if zs[0] == "xy" && zs[1] == "xy" { m = m + 32; }
    let mut b: Bag = Bag { xs: vec![1, 2], names: vec![String::from("p")] };
    b.xs.extend_from_slice(&u);
    if b.xs.len() == 5 { m = m + 64; }
    if b.xs.capacity() >= 5 { m = m + 128; }
    b.names.fill(String::from("q"));
    if b.names[0] == "q" { m = m + 256; }
    let mut q: Vec<f64> = vec![0.0, 0.0];
    q.fill(1.5);
    if q[1] == 1.5 { m = m + 512; }
    let mut c: Vec<i32> = vec![9, 9, 9];
    c.clear();
    if c.len() == 0 && c.capacity() >= 3 { m = m + 1024; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("veccapfill.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("veccapfill.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn strings_splitn_collect_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("a,b,c,d");
    let p: Vec<&str> = s.splitn(2, ",").collect();
    if p.len() == 2 && p[0] == "a" && p[1] == "b,c,d" { m = m + 1; }
    let q: Vec<&str> = s.splitn(3, ",").collect();
    if q.len() == 3 && q[2] == "c,d" { m = m + 2; }
    let r: Vec<&str> = s.splitn(1, ",").collect();
    if r.len() == 1 && r[0] == "a,b,c,d" { m = m + 4; }
    let z: Vec<&str> = s.splitn(0, ",").collect();
    if z.len() == 0 { m = m + 8; }
    let t: String = String::from("abc");
    let u: Vec<&str> = t.splitn(3, ",").collect();
    if u.len() == 1 && u[0] == "abc" { m = m + 16; }
    let e: String = String::new();
    let v: Vec<&str> = e.splitn(4, ",").collect();
    if v.len() == 1 && v[0] == "" { m = m + 32; }
    let wsrc: String = String::from("a,,b");
    let w: Vec<&str> = wsrc.splitn(3, ",").collect();
    if w[1] == "" && w[2] == "b" { m = m + 64; }
    let x: Vec<&str> = s.splitn(2, ",c,").collect();
    if x.len() == 2 && x[1] == "d" { m = m + 128; }
    let y: Vec<&str> = s.splitn(9, ",").collect();
    if y.len() == 4 { m = m + 256; }
    let sep: String = String::from(",");
    let yy: Vec<&str> = s.splitn(2, &sep).collect();
    if yy.len() == 2 && yy[1] == "b,c,d" { m = m + 512; }
    let s2: String = String::from("a,b,");
    let tr: Vec<&str> = s2.splitn(5, ",").collect();
    if tr.len() == 3 && tr[2] == "" { m = m + 1024; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("splitncollect.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("splitncollect.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_collect_from_chars_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abc");
    let id: String = s.chars().collect();
    if id == "abc" { m = m + 1; }
    let rv: String = s.chars().rev().collect();
    if rv == "cba" { m = m + 2; }
    if rv.len() == 3 { m = m + 4; }
    let v: Vec<char> = s.chars().collect();
    let j1: String = v.iter().collect();
    if j1 == "abc" { m = m + 8; }
    let j2: String = v.into_iter().collect();
    if j2 == "abc" { m = m + 16; }
    let e: String = String::new();
    let z: String = e.chars().collect();
    if z.len() == 0 { m = m + 32; }
    let zr: String = e.chars().rev().collect();
    if zr.len() == 0 { m = m + 64; }
    let mixed: Vec<char> = vec!['x', 'y', 'z'];
    let mr: String = mixed.into_iter().collect();
    if mr == "xyz" { m = m + 128; }
    let hw: String = String::from("hello");
    let dh: String = hw.chars().rev().collect();
    if dh == "olleh" { m = m + 256; }
    let one: String = String::from("q");
    let one_r: String = one.chars().rev().collect();
    if one_r == "q" { m = m + 512; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strcollectchars.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strcollectchars.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_collect_filter_chars_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abc");
    let t: String = s.chars().filter(|c| *c != 'b').collect();
    if t == "ac" { m = m + 1; }
    if t.len() == 2 { m = m + 2; }
    let d: String = s.chars().rev().filter(|c| *c != 'b').collect();
    if d == "ca" { m = m + 4; }
    let hw: String = String::from("hello");
    let vw: String = hw.chars().filter(|c| *c == 'a' || *c == 'e' || *c == 'i' || *c == 'o' || *c == 'u').collect();
    if vw == "eo" { m = m + 8; }
    let none: String = hw.chars().filter(|c| *c == 'z').collect();
    if none.len() == 0 { m = m + 16; }
    let all: String = hw.chars().filter(|c| *c != 'z').collect();
    if all == "hello" { m = m + 32; }
    let digs: String = String::from("a1b2c3").chars().filter(|c| *c >= '0' && *c <= '9').collect();
    if digs == "123" { m = m + 64; }
    let e: String = String::new();
    let ez: String = e.chars().filter(|c| *c != 'x').collect();
    if ez.len() == 0 { m = m + 128; }
    let one: String = String::from("q");
    let keep_q: String = one.chars().filter(|c| *c == 'q').collect();
    if keep_q == "q" { m = m + 256; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strcollectfilter.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strcollectfilter.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "511 511",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_collect_map_chars_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abc");
    let x: String = s.chars().map(|c| if c == 'a' { 'x' } else { c }).collect();
    if x == "xbc" { m = m + 1; }
    let rv: String = s.chars().rev().map(|c| c).collect();
    if rv == "cba" { m = m + 2; }
    let up: String = String::from("hello1").chars().map(|c| c.to_ascii_uppercase()).collect();
    if up == "HELLO1" { m = m + 4; }
    let lo: String = String::from("HeLLo").chars().map(|c| c.to_ascii_lowercase()).collect();
    if lo == "hello" { m = m + 8; }
    let e: String = String::new();
    let em: String = e.chars().map(|c| c).collect();
    if em.len() == 0 { m = m + 16; }
    let hey: String = String::from("hey").chars().rev().map(|c| c).collect();
    if hey == "yeh" { m = m + 32; }
    let one: String = String::from("z").chars().map(|c| if c == 'z' { 'y' } else { c }).collect();
    if one == "y" { m = m + 64; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strcollectmap.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strcollectmap.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_bytes_views_rustc_parity() {
    let src = r#"
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abc");
    let v: Vec<u8> = s.bytes().collect();
    if v.len() == 3 { m = m + 1; }
    if v[0] == 97 && v[1] == 98 && v[2] == 99 { m = m + 2; }
    let t: Vec<u8> = s.as_bytes().to_vec();
    if t.len() == 3 { m = m + 4; }
    let b: &[u8] = s.as_bytes();
    if b[1] as i32 == 98 { m = m + 8; }
    let mut sum: i32 = 0;
    for x in s.bytes() { sum = sum + x as i32; }
    if sum == 294 { m = m + 16; }
    let mut rv: i32 = 0;
    for x in s.bytes().rev() { rv = rv * 10 + x as i32; }
    if rv == 10977 { m = m + 32; }
    let e: String = String::from("");
    let ev: Vec<u8> = e.bytes().collect();
    if ev.len() == 0 { m = m + 64; }
    m + n * 0
}
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strbytesviews.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strbytesviews.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_bytes_map_collect_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abc");
    let t: String = s.bytes().map(|b| if b == 97 { 'x' } else { b as char }).collect();
    if t == "xbc" { m = m + 1; }
    let rv: String = s.bytes().rev().map(|b| b as char).collect();
    if rv == "cba" { m = m + 2; }
    let up: String = s.bytes().map(|b| if b >= 97 && b <= 122 { (b - 32) as char } else { b as char }).collect();
    if up == "ABC" { m = m + 4; }
    let e: String = String::new();
    let em: String = e.bytes().map(|b| b as char).collect();
    if em.len() == 0 { m = m + 8; }
    let call: String = String::from("hi").bytes().map(|b| (b + 1) as char).collect();
    if call == "ij" { m = m + 16; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strbytesmap.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strbytesmap.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn path_absolute_join_extension_rustc_parity() {
    let src = r#"
use std::path::Path;
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    if Path::new("/tmp/x").is_absolute() { m = m + 1; }
    if !Path::new("/tmp/x").is_relative() { m = m + 2; }
    if Path::new("rel/y").is_relative() { m = m + 4; }
    if !Path::new("rel/y").is_absolute() { m = m + 8; }
    let j: String = Path::new("rel/y").join("sub/f.txt").display().to_string();
    if j == "rel/y/sub/f.txt" { m = m + 16; }
    let w1: String = Path::new("a/b/c.txt").with_extension("md").display().to_string();
    if w1 == "a/b/c.md" { m = m + 32; }
    let w2: String = Path::new("a/b/c.txt").with_extension("").display().to_string();
    if w2 == "a/b/c" { m = m + 64; }
    let w3: String = Path::new("a/b/c").with_extension("rs").display().to_string();
    if w3 == "a/b/c.rs" { m = m + 128; }
    let d: String = Path::new("x/y").display().to_string();
    if d == "x/y" { m = m + 256; }
    if Path::new("q/w").to_str().unwrap_or("") == "q/w" { m = m + 512; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("pathwave.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("pathwave.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn path_parts_subset() {
    let src = r#"
use std::path::Path;
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let f: String = Path::new("a/b/c.txt").file_name().unwrap_or("");
    if f == "c.txt" { m = m + 1; }
    let e: String = Path::new("a/b/c.txt").extension().unwrap_or("");
    if e == "txt" { m = m + 2; }
    let p: String = Path::new("a/b/c.txt").parent().unwrap_or("");
    if p == "a/b" { m = m + 4; }
    let s: String = Path::new("a/b/c.txt").file_stem().unwrap_or("");
    if s == "c" { m = m + 8; }
    let miss: String = Path::new("a/b/c").extension().unwrap_or("");
    if miss.len() == 0 { m = m + 16; }
    let root: String = Path::new("x").parent().unwrap_or("");
    if root.len() == 0 { m = m + 32; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("pathparts.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("pathparts.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn bytes_vec_map_filter_rev_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abc");
    let v: Vec<u8> = s.bytes().map(|b| b + 1).collect();
    if v.len() == 3 && v[0] == 98 && v[2] == 100 { m = m + 1; }
    let w: Vec<u8> = s.bytes().filter(|b| *b != 98).collect();
    if w.len() == 2 && w[0] == 97 && w[1] == 99 { m = m + 2; }
    let r: Vec<u8> = s.bytes().rev().collect();
    if r.len() == 3 && r[0] == 99 && r[1] == 98 && r[2] == 97 { m = m + 4; }
    let e: String = String::new();
    let ev: Vec<u8> = e.bytes().map(|b| b + 1).collect();
    if ev.len() == 0 { m = m + 8; }
    let c: Vec<u8> = String::from("hi").bytes().map(|b| b + 1).collect();
    if c[0] == 105 && c[1] == 106 { m = m + 16; }
    let f2: Vec<u8> = s.bytes().filter(|b| *b >= 98).collect();
    if f2.len() == 2 && f2[0] == 98 { m = m + 32; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("bytesvecops.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("bytesvecops.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_display_big_magnitude_rustc_parity() {
    let src = r#"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let a: f64 = 1.0e19;
    if format!("{}", a) == "10000000000000000000" { m = m + 1; }
    let b: f64 = 9.3e18;
    if format!("{}", b) == "9300000000000000000" { m = m + 2; }
    let c: f64 = 1.2345678901234567e19;
    if format!("{}", c) == "12345678901234567000" { m = m + 4; }
    let d: f64 = 9.5e21;
    if format!("{}", d) == "9500000000000000000000" { m = m + 8; }
    let e: f64 = 9.999999999999999e18;
    if format!("{}", e) == "10000000000000000000" { m = m + 16; }
    let g: f64 = -1.5e19;
    if format!("{}", g) == "-15000000000000000000" { m = m + 32; }
    let h: f64 = 1.0e20;
    if format!("{}", h) == "100000000000000000000" { m = m + 64; }
    if format!("{:?}", a) == "1e19" { m = m + 128; }
    if format!("{:?}", b) == "9.3e18" { m = m + 256; }
    if format!("{:?}", c) == "1.2345678901234567e19" { m = m + 512; }
    if format!("{:?}", d) == "9.5e21" { m = m + 1024; }
    let q: f32 = 1.5e19;
    if format!("{}", q) == "15000000000000000000" { m = m + 2048; }
    if format!("{:?}", q) == "1.5e19" { m = m + 4096; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("floatbigdisp.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("floatbigdisp.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8191 8191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}


#[test]
fn chars_bytes_adapter_chains_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abcd");
    let t1: String = s.chars().filter(|c| *c != 'b').map(|c| if c == 'a' { 'x' } else { c }).collect();
    if t1 == "xcd" { m = m + 1; }
    let t2: String = s.chars().map(|c| if c == 'a' { 'x' } else { c }).filter(|c| *c != 'b').collect();
    if t2 == "xcd" { m = m + 2; }
    let t3: String = s.chars().filter(|c| *c != 'a').filter(|c| *c != 'd').collect();
    if t3 == "bc" { m = m + 4; }
    let t4: String = s.chars().map(|c| c).map(|c| if c == 'a' { 'z' } else { c }).collect();
    if t4 == "zbcd" { m = m + 8; }
    let t5: String = s.chars().rev().filter(|c| *c != 'b').map(|c| if c == 'a' { 'x' } else { c }).collect();
    if t5 == "dcx" { m = m + 16; }
    let b1: Vec<u8> = s.bytes().filter(|b| *b != 98).map(|b| b + 1).collect();
    if b1.len() == 3 && b1[0] == 98 && b1[2] == 101 { m = m + 32; }
    let b2: Vec<u8> = s.bytes().map(|b| b + 1).filter(|b| *b != 99).collect();
    if b2.len() == 3 && b2[0] == 98 { m = m + 64; }
    let b3: Vec<u8> = s.bytes().rev().map(|b| b + 1).collect();
    if b3[0] == 101 { m = m + 128; }
    let b4: String = s.bytes().filter(|b| *b >= 98).map(|b| b as char).collect();
    if b4 == "bcd" { m = m + 256; }
    let e: String = String::new();
    let t6: String = e.chars().filter(|c| *c != 'x').map(|c| c).collect();
    if t6.len() == 0 { m = m + 512; }
    let up: String = String::from("hello").chars().map(|c| c.to_ascii_uppercase()).filter(|c| *c != 'L').collect();
    if up == "HEO" { m = m + 1024; }
    let digs: String = String::from("a1b2").chars().filter(|c| *c >= '0' && *c <= '9').map(|c| if c == '1' { '#' } else { c }).collect();
    if digs == "#2" { m = m + 2048; }
    let wr: Vec<u8> = s.bytes().rev().filter(|b| *b != 98).collect();
    if wr.len() == 3 && wr[0] == 100 && wr[2] == 97 { m = m + 4096; }
    let xr: Vec<u8> = s.bytes().filter(|b| *b >= 99).map(|b| b - 1).collect();
    if xr.len() == 2 && xr[0] == 98 && xr[1] == 99 { m = m + 8192; }
    let call: String = String::from("xy").bytes().map(|b| (b + 1) as char).filter(|c| *c != 'z').collect();
    if call == "y" { m = m + 16384; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("chainadapters.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("chainadapters.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32767 32767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_char_collect_chains_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abcd");
    let v1: Vec<char> = s.chars().collect();
    if v1.len() == 4 && v1[1] == 'b' { m = m + 1; }
    let v2: Vec<char> = s.chars().rev().collect();
    if v2[0] == 'd' && v2[3] == 'a' { m = m + 2; }
    let v3: Vec<char> = s.chars().map(|c| c.to_ascii_uppercase()).collect();
    if v3[0] == 'A' && v3[3] == 'D' { m = m + 4; }
    let v4: Vec<char> = s.chars().filter(|c| *c != 'b').collect();
    if v4.len() == 3 && v4[1] == 'c' { m = m + 8; }
    let v5: Vec<char> = s.chars().filter(|c| *c != 'b').map(|c| c.to_ascii_uppercase()).collect();
    if v5.len() == 3 && v5[0] == 'A' && v5[2] == 'D' { m = m + 16; }
    let v6: Vec<char> = s.chars().map(|c| if c == 'a' { 'x' } else { c }).filter(|c| *c != 'd').collect();
    if v6.len() == 2 && v6[0] == 'x' && v6[1] == 'b' { m = m + 32; }
    let e: String = String::new();
    let v7: Vec<char> = e.chars().collect();
    if v7.len() == 0 { m = m + 64; }
    let v8: Vec<char> = e.chars().map(|c| c).collect();
    if v8.len() == 0 { m = m + 128; }
    let bv: Vec<char> = s.bytes().map(|b| b as char).collect();
    if bv[0] == 'a' && bv[2] == 'c' { m = m + 256; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("veccharchains.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("veccharchains.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "479 479",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_exp_precision_big_magnitude_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let a: f64 = 1.0e19;
    if format!("{:.0e}", a) == "1e19" { m = m + 1; }
    if format!("{:.2e}", a) == "1.00e19" { m = m + 2; }
    let b: f64 = 9.3e18;
    if format!("{:.1e}", b) == "9.3e18" { m = m + 4; }
    let c: f64 = 9.5e21;
    if format!("{:.3e}", c) == "9.500e21" { m = m + 8; }
    if format!("{:.0e}", c) == "1e22" { m = m + 16; }
    if format!("{:.15e}", a) == "1.000000000000000e19" { m = m + 32; }
    let d: f64 = -1.2345678901234567e19;
    if format!("{:.2E}", d) == "-1.23E19" { m = m + 64; }
    let e: f64 = 9.999999999999999e18;
    if format!("{:.2e}", e) == "1.00e19" { m = m + 128; }
    let q: f32 = 1.5e19;
    if format!("{:.2e}", q) == "1.50e19" { m = m + 256; }
    let g: f64 = 9.99e21;
    if format!("{:.4e}", g) == "9.9900e21" { m = m + 512; }
    let h: f64 = 9.99e20;
    if format!("{:.1e}", h) == "1.0e21" { m = m + 1024; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("floatexpprec.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("floatexpprec.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "2047 2047",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn adapter_chain_trailing_rev_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abcd");
    let t1: String = s.chars().filter(|c| *c != 'b').map(|c| c).rev().collect();
    if t1 == "dca" { m = m + 1; }
    let t2: String = s.chars().map(|c| c).rev().collect();
    if t2 == "dcba" { m = m + 2; }
    let t3: String = s.chars().rev().map(|c| c).rev().collect();
    if t3 == "abcd" { m = m + 4; }
    let v1: Vec<u8> = s.bytes().filter(|b| *b != 98).rev().collect();
    if v1.len() == 3 && v1[0] == 100 && v1[2] == 97 { m = m + 8; }
    let v2: Vec<char> = s.chars().map(|c| c).rev().collect();
    if v2[0] == 'd' && v2[3] == 'a' { m = m + 16; }
    let v3: Vec<u8> = s.bytes().filter(|b| *b != 98).map(|b| b + 1).rev().collect();
    if v3.len() == 3 && v3[0] == 101 && v3[2] == 98 { m = m + 32; }
    let t4: String = s.chars().filter(|c| *c != 'a').rev().collect();
    if t4 == "dcb" { m = m + 64; }
    let t5: String = s.chars().rev().filter(|c| *c != 'd').collect();
    if t5 == "cba" { m = m + 128; }
    let e: String = String::new();
    let t6: String = e.chars().map(|c| c).rev().collect();
    if t6.len() == 0 { m = m + 256; }
    let t7: String = s.chars().map(|c| c.to_ascii_uppercase()).rev().collect();
    if t7 == "DCBA" { m = m + 512; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("chainrevtail.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("chainrevtail.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chars_bytes_skip_take_chains_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abcd");
    let t1: String = s.chars().skip(1).collect();
    if t1 == "bcd" { m = m + 1; }
    let t2: String = s.chars().take(2).collect();
    if t2 == "ab" { m = m + 2; }
    let v1: Vec<char> = s.chars().skip(1).collect();
    if v1.len() == 3 && v1[0] == 'b' { m = m + 4; }
    let t3: String = s.chars().skip(1).map(|c| c.to_ascii_uppercase()).collect();
    if t3 == "BCD" { m = m + 8; }
    let v2: Vec<u8> = s.bytes().take(2).collect();
    if v2.len() == 2 && v2[1] == 98 { m = m + 16; }
    let t4: String = s.chars().rev().skip(1).collect();
    if t4 == "cba" { m = m + 32; }
    let t5: String = s.chars().take(3).filter(|c| *c != 'b').collect();
    if t5 == "ac" { m = m + 64; }
    let v3: Vec<u8> = s.bytes().skip(1).filter(|b| *b != 99).collect();
    if v3.len() == 2 && v3[0] == 98 { m = m + 128; }
    let t6: String = s.chars().take(0).collect();
    if t6.len() == 0 { m = m + 256; }
    let t7: String = s.chars().skip(9).collect();
    if t7.len() == 0 { m = m + 512; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("charskiptake.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("charskiptake.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_replacen_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("aaaa");
    if s.replacen("a", "b", 0) == "aaaa" { m = m + 1; }
    if s.replacen("a", "b", 1) == "baaa" { m = m + 2; }
    if s.replacen("a", "b", 2) == "bbaa" { m = m + 4; }
    if s.replacen("a", "b", 9) == "bbbb" { m = m + 8; }
    if s.replacen("aa", "x", 1) == "xaa" { m = m + 16; }
    if s.replacen("aa", "x", 2) == "xx" { m = m + 32; }
    let t: String = String::from("abc");
    if t.replacen("b", "XY", 1) == "aXYc" { m = m + 64; }
    let k: usize = 2;
    if s.replacen("a", "z", k) == "zzaa" { m = m + 128; }
    if t.replacen("q", "y", 3) == "abc" { m = m + 256; }
    if s.replacen("a", "", 2) == "aa" { m = m + 512; }
    let u: String = String::from("aaa");
    if u.replacen("aa", "b", 1) == "ba" { m = m + 1024; }
    if t.replace("b", "Q") == "aQc" { m = m + 2048; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strreplacen.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strreplacen.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4095 4095",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_from_iter_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abcd");
    let t: String = String::from_iter(s.chars());
    if t == "abcd" { m = m + 1; }
    let u: String = String::from_iter(s.chars().map(|c| c.to_ascii_uppercase()));
    if u == "ABCD" { m = m + 2; }
    let v: String = String::from_iter(s.chars().rev());
    if v == "dcba" { m = m + 4; }
    let w: String = String::from_iter(s.chars().filter(|c| *c != 'b'));
    if w == "acd" { m = m + 8; }
    let x = String::from_iter(s.chars().skip(1));
    if x == "bcd" { m = m + 16; }
    let y: String = String::from_iter(s.bytes().map(|b| b as char));
    if y == "abcd" { m = m + 32; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strfromiter.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strfromiter.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn vec_iter_collect_rev_skip_take_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let v0: Vec<i32> = vec![1, 2, 3, 4];
    let w0: Vec<i32> = v0.into_iter().collect();
    if w0.len() == 4 && w0[3] == 4 { m = m + 1; }
    let v1: Vec<i32> = vec![1, 2, 3, 4];
    let w1: Vec<i32> = v1.into_iter().rev().collect();
    if w1[0] == 4 && w1[3] == 1 { m = m + 2; }
    let v2: Vec<i32> = vec![1, 2, 3, 4];
    let w2: Vec<i32> = v2.into_iter().skip(1).collect();
    if w2.len() == 3 && w2[0] == 2 { m = m + 4; }
    let v3: Vec<i32> = vec![1, 2, 3, 4];
    let w3: Vec<i32> = v3.into_iter().take(2).collect();
    if w3.len() == 2 && w3[1] == 2 { m = m + 8; }
    let v4: Vec<i32> = vec![1, 2, 3, 4];
    let w4: Vec<i32> = v4.into_iter().map(|x| x * 2).rev().collect();
    if w4[0] == 8 && w4[3] == 2 { m = m + 16; }
    let v5: Vec<i32> = vec![1, 2, 3, 4];
    let w5: Vec<i32> = v5.into_iter().rev().map(|x| x * 2).collect();
    if w5[0] == 8 && w5[3] == 2 { m = m + 32; }
    let v6: Vec<i32> = vec![1, 2, 3, 4];
    let w6: Vec<i32> = v6.into_iter().skip(1).map(|x| x * 2).collect();
    if w6.len() == 3 && w6[0] == 4 { m = m + 64; }
    let v7: Vec<i32> = vec![1, 2, 3, 4];
    let w7: Vec<i32> = v7.into_iter().take(2).rev().collect();
    if w7[0] == 2 && w7[1] == 1 { m = m + 128; }
    let v8: Vec<i32> = vec![1, 2, 3, 4];
    let w8: Vec<i32> = v8.into_iter().rev().skip(1).collect();
    if w8.len() == 3 && w8[0] == 3 { m = m + 256; }
    let v9: Vec<i32> = vec![1, 2, 3, 4];
    let w9: Vec<i32> = v9.into_iter().filter(|x| *x != 2).rev().collect();
    if w9.len() == 3 && w9[0] == 4 && w9[2] == 1 { m = m + 512; }
    let v10: Vec<i32> = vec![1, 2, 3, 4];
    let w10: Vec<i32> = v10.into_iter().rev().filter(|x| *x != 2).collect();
    if w10.len() == 3 && w10[0] == 4 { m = m + 1024; }
    let mut s1: Vec<String> = Vec::new();
    s1.push(String::from("a"));
    s1.push(String::from("b"));
    s1.push(String::from("c"));
    let t0: Vec<String> = s1.into_iter().rev().collect();
    if t0[0] == "c" && t0[2] == "a" { m = m + 2048; }
    let mut s2: Vec<String> = Vec::new();
    s2.push(String::from("a"));
    s2.push(String::from("b"));
    s2.push(String::from("c"));
    let t1: Vec<String> = s2.into_iter().skip(1).collect();
    if t1.len() == 2 && t1[0] == "b" { m = m + 4096; }
    let vi: Vec<i64> = vec![10i64, 20i64, 30i64];
    let v1i: Vec<i64> = vi.into_iter().rev().collect();
    if v1i[0] == 30i64 { m = m + 8192; }
    let vf: Vec<f64> = vec![1.5, 2.5, 3.5];
    let v2f: Vec<f64> = vf.into_iter().skip(1).collect();
    if v2f[0] == 2.5 { m = m + 16384; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("veciterchains.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("veciterchains.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "32767 32767",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_split_lines_skip_take_collect_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("a
b
c
d");
    let v1: Vec<&str> = s.lines().skip(1).collect();
    if v1.len() == 3 && v1[0] == "b" && v1[2] == "d" { m = m + 1; }
    let v2: Vec<&str> = s.lines().take(2).collect();
    if v2.len() == 2 && v2[0] == "a" && v2[1] == "b" { m = m + 2; }
    let t: String = String::from("a,b,c,d");
    let v3: Vec<&str> = t.split(",").skip(2).collect();
    if v3.len() == 2 && v3[0] == "c" && v3[1] == "d" { m = m + 4; }
    let v4: Vec<&str> = t.split(",").take(2).collect();
    if v4.len() == 2 && v4[1] == "b" { m = m + 8; }
    let v5: Vec<&str> = t.split(",").skip(10).collect();
    if v5.len() == 0 { m = m + 16; }
    let v6: Vec<&str> = t.split(",").take(0).collect();
    if v6.len() == 0 { m = m + 32; }
    let v7: Vec<&str> = t.split_terminator(",").take(2).collect();
    if v7.len() == 2 && v7[0] == "a" { m = m + 64; }
    let k: usize = 2;
    let v8: Vec<&str> = t.split(",").skip(k).collect();
    if v8.len() == 2 && v8[0] == "c" { m = m + 128; }
    let e: String = String::new();
    let v9: Vec<&str> = e.split(",").skip(1).collect();
    if v9.len() == 0 { m = m + 256; }
    let v10: Vec<&str> = e.lines().take(1).collect();
    if v10.len() == 0 { m = m + 512; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strsplitlst.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strsplitlst.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn env_var_unwrap_or_unwrap_or_else_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let a: String = std::env::var("WASMRUSTWASM_D4_ENV_ABSENT").unwrap_or(String::from("dflt"));
    if a == "dflt" { m = m + 1; }
    let b = std::env::var("WASMRUSTWASM_D4_ENV_ABSENT").unwrap_or(String::from("eager"));
    if b == "eager" { m = m + 2; }
    let c: String = std::env::var("WASMRUSTWASM_D4_ENV_ABSENT").unwrap_or_else(|_| String::from("lazy"));
    if c == "lazy" { m = m + 4; }
    let d = std::env::var("WASMRUSTWASM_D4_ENV_ABSENT").unwrap_or_else(|_| String::from("lz2"));
    if d == "lz2" { m = m + 8; }
    let e: String = std::env::var("WASMRUSTWASM_D4_ENV_ABSENT").unwrap_or(format!("f{}", n));
    if e == "f0" { m = m + 16; }
    let g = std::env::var("WASMRUSTWASM_D4_ENV_ABSENT").is_ok();
    if !g { m = m + 32; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("envunwrap.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("envunwrap.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 47",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chars_char_indices_enumerate_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abcd");
    let mut a: i32 = 0;
    for (i, c) in s.chars().enumerate() {
        if c == 'a' { a = a + i as i32 + 1; }
        if c == 'b' { a = a + i as i32 + 2; }
        if c == 'c' { a = a + i as i32 + 4; }
        if c == 'd' { a = a + i as i32 + 8; }
    }
    if a == 21 { m = m + 1; }
    let mut b: i32 = 0;
    for (i, c) in s.chars().enumerate() {
        if c == 'b' { continue; }
        b = b + i as i32;
    }
    if b == 5 { m = m + 2; }
    let mut idx: i32 = 0;
    for (i, _c) in s.char_indices() {
        idx = idx * 10 + i as i32;
    }
    if idx == 123 { m = m + 4; }
    let cnt: i32 = s.char_indices().count() as i32;
    if cnt == 4 { m = m + 8; }
    let cnt2: i32 = s.chars().enumerate().count() as i32;
    if cnt2 == 4 { m = m + 16; }
    let e: String = String::new();
    let mut z: i32 = 0;
    for (_i, _c) in e.char_indices() { z = z + 1; }
    if z == 0 { m = m + 32; }
    let mut br: i32 = 0;
    for (_i, c) in s.char_indices() {
        if c == 'c' { break; }
        br = br + 1;
    }
    if br == 2 { m = m + 64; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("charsenum.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("charsenum.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn string_to_ascii_case_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("aBc-123");
    let u: String = s.to_ascii_uppercase();
    if u == "ABC-123" { m = m + 1; }
    let l: String = s.to_ascii_lowercase();
    if l == "abc-123" { m = m + 2; }
    let x: String = String::from("Hello World").to_ascii_lowercase().to_ascii_uppercase();
    if x == "HELLO WORLD" { m = m + 4; }
    let e: String = String::new();
    let eu: String = e.to_ascii_uppercase();
    if eu.len() == 0 { m = m + 8; }
    let combo: String = String::from("MiXeD").to_ascii_uppercase();
    let back: String = combo.to_ascii_lowercase();
    if back == "mixed" { m = m + 16; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strasciicase.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strasciicase.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_find_rfind_value_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("a,b,c");
    if s.find(",").is_some() { m = m + 1; }
    if s.find("x").is_none() { m = m + 2; }
    let i: usize = s.find(",").unwrap_or(99);
    if i == 1 { m = m + 4; }
    let j: usize = s.rfind(",").unwrap_or(99);
    if j == 3 { m = m + 8; }
    let k: usize = s.find("x").unwrap_or(7);
    if k == 7 { m = m + 16; }
    let e: String = String::new();
    let a0: usize = e.find("").unwrap_or(99);
    if a0 == 0 { m = m + 32; }
    let b0: usize = e.rfind("").unwrap_or(99);
    if b0 == 0 { m = m + 64; }
    let l: usize = String::from("xyz").find("y").unwrap_or(0);
    if l == 1 { m = m + 128; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strfindvalue.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strfindvalue.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_rsplit_collect_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("a,b,c");
    let v: Vec<&str> = s.rsplit(",").collect();
    if v.len() == 3 && v[0] == "c" && v[2] == "a" { m = m + 1; }
    let q: String = String::from("x;y");
    let w: Vec<&str> = q.rsplit(";").collect();
    if w.len() == 2 && w[0] == "y" && w[1] == "x" { m = m + 2; }
    let e: String = String::new();
    let z: Vec<&str> = e.rsplit(",").collect();
    if z.len() == 1 && z[0] == "" { m = m + 4; }
    let t: String = String::from("a,,b");
    let u: Vec<&str> = t.rsplit(",").collect();
    if u.len() == 3 && u[1] == "" && u[2] == "a" { m = m + 8; }
    let c: Vec<&str> = s.rsplit(',').collect();
    if c[0] == "c" { m = m + 16; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strrsplit.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strrsplit.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_replacen_char_pattern_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("a,b,c");
    let t: String = s.replacen(',', ";", 1);
    if t == "a;b,c" { m = m + 1; }
    let u: String = s.replacen(',', ";", 2);
    if u == "a;b;c" { m = m + 2; }
    let a: String = String::from("aaa");
    let v: String = a.replacen('a', "b", 2);
    if v == "bba" { m = m + 4; }
    let w: String = a.replacen('x', "y", 3);
    if w == "aaa" { m = m + 8; }
    let k: usize = 3;
    let x: String = s.replacen(',', "", k);
    if x == "abc" { m = m + 16; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strreplacenchar.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strreplacenchar.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_split_filter_count_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("a,,b,c");
    let c1: i32 = s.split(",").filter(|p| p.len() > 0).count() as i32;
    if c1 == 3 { m = m + 1; }
    let c2: i32 = s.split(",").filter(|p| p.len() == 0).count() as i32;
    if c2 == 1 { m = m + 2; }
    let c3: i32 = s.split(",").filter(|p| p.starts_with("b")).count() as i32;
    if c3 == 1 { m = m + 4; }
    let t: String = String::from("a,b,");
    let c4: i32 = t.split_terminator(",").filter(|p| p.len() > 0).count() as i32;
    if c4 == 2 { m = m + 8; }
    let c5: i32 = s.rsplit(",").filter(|p| p.len() > 1).count() as i32;
    if c5 == 0 { m = m + 16; }
    let e: String = String::new();
    let c6: i32 = e.split(",").filter(|p| p.len() == 0).count() as i32;
    if c6 == 1 { m = m + 32; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("splitfiltercount.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("splitfiltercount.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_split_lines_map_count_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("a,bb,ccc");
    let c1: i32 = s.split(",").map(|p| p.len()).count() as i32;
    if c1 == 3 { m = m + 1; }
    let c2: i32 = s.split(",").filter(|p| p.len() > 1).map(|p| p.len()).count() as i32;
    if c2 == 2 { m = m + 2; }
    let t: String = String::from("a
bb
ccc");
    let c3: i32 = t.lines().map(|l| l.len()).count() as i32;
    if c3 == 3 { m = m + 4; }
    let c4: i32 = t.lines().filter(|l| l.len() > 1).map(|l| l.len()).count() as i32;
    if c4 == 2 { m = m + 8; }
    let u: String = String::from("a;bb;");
    let c5: i32 = u.split_terminator(";").map(|p| p.len()).count() as i32;
    if c5 == 2 { m = m + 16; }
    let c6: i32 = s.rsplit(",").filter(|p| p.len() > 0).map(|p| p.len()).count() as i32;
    if c6 == 3 { m = m + 32; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("splitmapcount.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("splitmapcount.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn rev_enumerate_count_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abcd");
    let c1: i32 = s.chars().rev().count() as i32;
    if c1 == 4 { m = m + 1; }
    let c2: i32 = s.bytes().rev().count() as i32;
    if c2 == 4 { m = m + 2; }
    let v: Vec<i32> = vec![5, 6, 7];
    let c3: i32 = v.iter().enumerate().count() as i32;
    if c3 == 3 { m = m + 4; }
    let c4: i32 = v.iter().rev().count() as i32;
    if c4 == 3 { m = m + 8; }
    let e: String = String::new();
    let c5: i32 = e.chars().rev().count() as i32;
    if c5 == 0 { m = m + 16; }
    let c6: i32 = v.into_iter().enumerate().count() as i32;
    if c6 == 3 { m = m + 32; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("revenumcount.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("revenumcount.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chars_last_option_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abcd");
    if s.chars().last() == Some('d') { m = m + 1; }
    if s.chars().last() != Some('a') { m = m + 2; }
    let v: String = String::from("xyz");
    if v.chars().last() == Some('z') { m = m + 4; }
    let e: String = String::new();
    if e.chars().last() == None { m = m + 8; }
    if s.chars().next() == Some('a') { m = m + 16; }
    if s.chars().last() == Some('a') { m = m + 32; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("charslast.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("charslast.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "31 31",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn bytes_next_last_option_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abc");
    if s.bytes().next() == Some(97) { m = m + 1; }
    if s.bytes().last() == Some(99) { m = m + 2; }
    let e: String = String::new();
    if e.bytes().next() == None { m = m + 4; }
    if e.bytes().last() == None { m = m + 8; }
    if s.bytes().last() != Some(97) { m = m + 16; }
    if s.bytes().next() == Some(99) { m = m + 32; }
    let t: String = String::from("z");
    if t.bytes().next() == Some(122) { m = m + 64; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("bytesnextlast.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("bytesnextlast.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "95 95",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_find_option_compare_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("a,b,c");
    if s.find(",") == Some(1) { m = m + 1; }
    if s.rfind(",") == Some(3) { m = m + 2; }
    if s.find("x") == None { m = m + 4; }
    if s.find(",") != Some(0) { m = m + 8; }
    if s.rfind("x") == None { m = m + 16; }
    let e: String = String::new();
    if e.find("") == Some(0) { m = m + 32; }
    if s.find("b") == Some(2) { m = m + 64; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strfindopt.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strfindopt.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "127 127",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn float_to_degrees_radians_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let x: f64 = 3.141592653589793;
    let d: f64 = x.to_degrees();
    if d == 180.0 { m = m + 1; }
    let y: f64 = 180.0;
    let r: f64 = y.to_radians();
    if r == 3.141592653589793 { m = m + 2; }
    let z: f64 = 0.0;
    if z.to_degrees() == 0.0 { m = m + 4; }
    if z.to_radians() == 0.0 { m = m + 8; }
    let a: f64 = -90.0;
    if a.to_radians() < -1.57 && a.to_radians() > -1.58 { m = m + 16; }
    let b: f32 = 1.0f32;
    let bd: f32 = b.to_degrees();
    if bd > 57.29 && bd < 57.30 { m = m + 32; }
    let c: f32 = 3.1415927f32;
    let cr: f32 = c.to_radians();
    if cr > 0.017 && cr < 0.018 { m = m + 64; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("todegrees.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("todegrees.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "63 63",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn chars_bytes_next_last_is_some_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abc");
    if s.chars().last().is_some() { m = m + 1; }
    if s.chars().next().is_some() { m = m + 2; }
    if !s.bytes().next().is_none() { m = m + 4; }
    if !s.bytes().last().is_none() { m = m + 8; }
    let e: String = String::new();
    if e.chars().next().is_none() { m = m + 16; }
    if e.chars().last().is_none() { m = m + 32; }
    if e.bytes().next().is_none() { m = m + 64; }
    if e.bytes().last().is_none() { m = m + 128; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("nextlastsome.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("nextlastsome.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn bytes_nth_option_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("abcdef");
    if s.bytes().nth(0) == Some(97) { m = m + 1; }
    if s.bytes().nth(3) == Some(100) { m = m + 2; }
    if s.bytes().nth(6) == None { m = m + 4; }
    if s.bytes().nth(99) == None { m = m + 8; }
    if s.bytes().nth(2).is_some() { m = m + 16; }
    if s.bytes().nth(9).is_none() { m = m + 32; }
    let e: String = String::new();
    if e.bytes().nth(0) == None { m = m + 64; }
    let t: String = String::from("z");
    if let Some(b) = t.bytes().nth(0) { if b == 122 { m = m + 128; } }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("bytesnth.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("bytesnth.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "255 255",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn iter_adapter_count_rev_skip_take_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let v: Vec<i32> = vec![10, 20, 30, 40];
    if v.iter().skip(2).count() == 2 { m = m + 1; }
    if v.iter().rev().skip(2).count() == 2 { m = m + 2; }
    if v.iter().skip(2).rev().count() == 2 { m = m + 4; }
    if v.iter().take(2).rev().count() == 2 { m = m + 8; }
    if v.iter().rev().take(2).count() == 2 { m = m + 16; }
    if v.iter().enumerate().skip(1).count() == 3 { m = m + 32; }
    let k: i32 = 3;
    if v.iter().rev().skip(k).count() == 1 { m = m + 64; }
    if v.iter().skip(9).count() == 0 { m = m + 128; }
    if v.iter().take(9).count() == 4 { m = m + 256; }
    let e: Vec<i32> = Vec::new();
    if e.iter().rev().skip(1).count() == 0 { m = m + 512; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("iteradaptercount.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("iteradaptercount.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_split_next_last_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("aa,bb,cc");
    if s.split(",").next() == Some("aa") { m = m + 1; }
    if s.split(",").last() == Some("cc") { m = m + 2; }
    if s.split(",").next() != Some("zz") { m = m + 4; }
    if s.split(",").next().is_some() { m = m + 8; }
    if !s.split(",").last().is_none() { m = m + 16; }
    let mut r: i32 = 0;
    if let Some(x) = s.split(",").next() { r = x.len() as i32; }
    if r == 2 { m = m + 32; }
    let mut q: i32 = 0;
    if let Some(x) = s.split(",").last() { q = x.len() as i32; }
    if q == 2 { m = m + 64; }
    let t: String = String::from("a,b,");
    if t.split(",").last() == Some("") { m = m + 128; }
    let e: String = String::new();
    if e.split(",").next() == Some("") { m = m + 256; }
    let u: String = String::from("only");
    if u.split(",").last() == Some("only") { m = m + 512; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strsplitnextlast.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strsplitnextlast.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "1023 1023",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_lines_next_last_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("aa
bb
cc");
    if s.lines().next() == Some("aa") { m = m + 1; }
    if s.lines().last() == Some("cc") { m = m + 2; }
    if s.lines().next() != Some("zz") { m = m + 4; }
    if s.lines().next().is_some() { m = m + 8; }
    if !s.lines().last().is_none() { m = m + 16; }
    let mut r: i32 = 0;
    if let Some(x) = s.lines().last() { r = x.len() as i32; }
    if r == 2 { m = m + 32; }
    let t: String = String::from("a
bb
");
    if t.lines().last() == Some("bb") { m = m + 64; }
    if t.lines().next() == Some("a") { m = m + 128; }
    let e: String = String::new();
    if e.lines().next() == None { m = m + 256; }
    if e.lines().last() == None { m = m + 512; }
    let u: String = String::from("only");
    if u.lines().last() == Some("only") { m = m + 1024; }
    let v: String = String::from("a
");
    if v.lines().last() == Some("a") { m = m + 2048; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("strlinesnextlast.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("strlinesnextlast.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "4095 4095",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn str_split_whitespace_next_last_rustc_parity() {
    let src = r##"
fn f(n: i32) -> i32 {
    let mut m: i32 = 0;
    let s: String = String::from("  aa bb  cc  ");
    if s.split_whitespace().next() == Some("aa") { m = m + 1; }
    if s.split_whitespace().last() == Some("cc") { m = m + 2; }
    if s.split_whitespace().next() != Some("zz") { m = m + 4; }
    if s.split_whitespace().next().is_some() { m = m + 8; }
    if !s.split_whitespace().last().is_none() { m = m + 16; }
    let mut r: i32 = 0;
    if let Some(x) = s.split_whitespace().next() { r = x.len() as i32; }
    if r == 2 { m = m + 32; }
    let mut q: i32 = 0;
    if let Some(x) = s.split_whitespace().last() { q = x.len() as i32; }
    if q == 2 { m = m + 64; }
    let t: String = String::from("only");
    if t.split_whitespace().next() == Some("only") { m = m + 128; }
    if t.split_whitespace().last() == Some("only") { m = m + 256; }
    let e: String = String::new();
    if e.split_whitespace().next() == None { m = m + 512; }
    if e.split_whitespace().last() == None { m = m + 1024; }
    let w: String = String::from("   ");
    if w.split_whitespace().next() == None { m = m + 2048; }
    if w.split_whitespace().last() == None { m = m + 4096; }
    m + n * 0
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"##;
    let wasm = compiler::compile(src).expect("compilen");
    let dir = std::env::temp_dir().join("wasmrustwasm_regressions");
    std::fs::create_dir_all(&dir).expect("tmp");
    let wp = dir.join("splitwsnextlast.wasm");
    std::fs::write(&wp, &wasm).expect("write wasm");
    let js = dir.join("splitwsnextlast.cjs");
    let script = "const fs=require('fs');const b=fs.readFileSync(process.argv[2]);\
                  WebAssembly.instantiate(b,{}).then(r=>{const e=r.instance.exports;\
                  console.log([e.run(0),e.run(3)].join(' '));});";
    std::fs::write(&js, script).expect("write js");
    let out = std::process::Command::new("node")
        .arg(js.to_str().unwrap())
        .arg(wp.to_str().unwrap())
        .output()
        .expect("node");
    assert_eq!(
        String::from_utf8_lossy(&out.stdout).trim(),
        "8191 8191",
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
