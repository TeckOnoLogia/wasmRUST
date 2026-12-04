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
