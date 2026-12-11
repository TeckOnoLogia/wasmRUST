use std::fs;
use std::path::Path;
use std::process::Command;

fn run_wasm(wasm: &[u8], dir: &Path, tag: &str, arg: i32) -> String {
    let wp = dir.join(format!("{tag}.wasm"));
    fs::write(&wp, wasm).expect("wasm schreiben");
    let js = dir.join(format!("{tag}.cjs"));
    let script = "const fs=require('fs');\
                  const n=Number(process.argv[3]);\
                  WebAssembly.instantiate(fs.readFileSync(process.argv[2]),{}) \
                    .then(r=>console.log(String(r.instance.exports.run(n))));";
    fs::write(&js, script).expect("js schreiben");
    let out = Command::new("node")
        .arg(&js)
        .arg(&wp)
        .arg(arg.to_string())
        .output()
        .expect("node");
    assert!(
        out.status.success(),
        "node: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn assert_run(src: &str, dir: &Path, tag: &str, cases: &[(i32, i32)]) {
    let wasm = compiler::compile(src).expect("compile");
    for (arg, want) in cases {
        let got = run_wasm(&wasm, dir, tag, *arg);
        assert_eq!(got, want.to_string(), "run({arg}) falsch");
    }
}

#[test]
fn cell_get_set_replace() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_cell_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::cell::Cell;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let c: Cell<i32> = Cell::new(n);
    c.set(n + 1);
    let a = c.get();
    let old = c.replace(n + 2);
    let b = c.get();
    a * 10000 + old * 100 + b
}
"#;
    assert_run(src, &dir, "cell", &[(0, 10102), (5, 60607), (-3, -20201)]);
}

#[test]
fn refcell_borrow_replace() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_refcell_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::cell::RefCell;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let rf: RefCell<i32> = RefCell::new(n + 3);
    let x = *rf.borrow();
    let o = rf.replace(n + 4);
    let y = *rf.borrow_mut();
    x * 1000 + o * 10 + y
}
"#;
    assert_run(src, &dir, "refcell", &[(0, 3034), (5, 8089), (-3, 1)]);
}

#[test]
fn rc_arc_clone_deref_strong_count() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rc_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::rc::Rc;
use std::sync::Arc;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: Rc<i32> = Rc::new(n + 5);
    let sc = Rc::strong_count(&r) as i32;
    let r2: Rc<i32> = Rc::clone(&r);
    let v1 = *r2;
    let ar: Arc<i32> = Arc::new(n + 6);
    let sc2 = Arc::strong_count(&ar) as i32;
    let ar2: Arc<i32> = Arc::clone(&ar);
    let v2 = *ar2;
    v1 * 1000 + v2 * 10 + sc + sc2
}
"#;
    assert_run(src, &dir, "rc", &[(0, 5062), (5, 10112), (-3, 2032)]);
}

#[test]
fn rc_cell_verschachtelt_lehnt_ab() {
    let err = compiler::compile(
        "use std::rc::Rc;\nuse std::cell::Cell;\nfn f(n: i32) -> i32 { let r: Rc<Cell<i32>> = Rc::new(Cell::new(n)); r.get() }",
    )
    .err()
    .expect("Rc<Cell<..>> muss abgelehnt werden (kein sharing)");
    assert!(
        err.msg.contains("kein sharing"),
        "msg: {}",
        err.msg
    );
}

#[test]
fn rc_arc_refcount_after_clone() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rc_ref_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::rc::Rc;
use std::sync::Arc;

#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    let r: Rc<i32> = Rc::new(n);
    let r2: Rc<i32> = Rc::clone(&r);
    let a: Arc<i32> = Arc::new(n + 1);
    let a2: Arc<i32> = Arc::clone(&a);
    let c = Rc::strong_count(&r) as i32;
    let c2 = Rc::strong_count(&r2) as i32;
    let d = Arc::strong_count(&a) as i32;
    let d2 = Arc::strong_count(&a2) as i32;
    c * 100000 + c2 * 10000 + d * 1000 + d2 * 100 + *r2 * 10 + *a2
}
"#;
    assert_run(
        src,
        &dir,
        "rc_ref",
        &[(0, 222201), (5, 222256), (-3, 222168)],
    );
}

#[test]
fn rc_refcount_verschachtelt_early_exit_loop() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rc_nest_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::rc::Rc;

fn g(n: i32) -> i32 {
    let r: Rc<i32> = Rc::new(n);
    {
        let r2: Rc<i32> = Rc::clone(&r);
    }
    Rc::strong_count(&r) as i32
}
fn early(n: i32) -> i32 {
    let r: Rc<i32> = Rc::new(n);
    if n > 0 {
        let r2: Rc<i32> = Rc::clone(&r);
        if n > 2 {
            return Rc::strong_count(&r) as i32;
        }
    }
    Rc::strong_count(&r) as i32
}
fn early3(n: i32) -> i32 {
    let r: Rc<i32> = Rc::new(n);
    if n > 0 {
        let r2: Rc<i32> = Rc::clone(&r);
        return Rc::strong_count(&r) as i32;
    }
    Rc::strong_count(&r) as i32
}
fn loopc(n: i32) -> i32 {
    let r: Rc<i32> = Rc::new(n);
    let mut i: i32 = 0;
    let mut sum: i32 = 0;
    while i < n {
        let rt: Rc<i32> = Rc::clone(&r);
        sum = sum + Rc::strong_count(&r) as i32;
        i = i + 1;
    }
    sum * 10 + Rc::strong_count(&r) as i32
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    g(n) * 10000 + early(n) * 1000 + early3(n) * 100 + loopc(n)
}
"#;
    assert_run(
        src,
        &dir,
        "rc_nest",
        &[(0, 11101), (1, 11221), (5, 12301)],
    );
}

#[test]
fn arc_refcount_match_if_tail() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_arc_nest_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::sync::Arc;

fn m(n: i32) -> i32 {
    let r: Arc<i32> = Arc::new(n);
    match n {
        1 => {
            let r2: Arc<i32> = Arc::clone(&r);
            Arc::strong_count(&r) as i32
        }
        _ => {
            let a: Arc<i32> = Arc::clone(&r);
            let b: Arc<i32> = Arc::clone(&r);
            Arc::strong_count(&r) as i32
        }
    }
}
fn ift(n: i32) -> i32 {
    let r: Arc<i32> = Arc::new(n);
    let c: i32 = if n > 0 {
        let r2: Arc<i32> = Arc::clone(&r);
        Arc::strong_count(&r) as i32
    } else {
        Arc::strong_count(&r) as i32
    };
    c * 10 + Arc::strong_count(&r) as i32
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 {
    m(n) * 1000 + ift(n)
}
"#;
    assert_run(src, &dir, "arc_nest", &[(0, 3011), (1, 2021), (5, 3021)]);
}

#[test]
fn rc_refcount_grenzen_lehnen_ab() {
    let e1 = compiler::compile(
        "use std::rc::Rc;\nfn f(n: i32) -> i32 { let c = Rc::strong_count(&n) as i32; c }",
    )
    .err()
    .expect("strong_count auf Nicht-Rc muss abgelehnt werden");
    assert!(e1.msg.contains("Rc/Arc-variable"), "msg: {}", e1.msg);
    let e2 = compiler::compile(
        "use std::rc::Rc;\nfn f(n: i32) -> i32 { let r: Rc<i32> = Rc::new(n); let c: i32 = Rc::new(n + 1); c }",
    )
    .err()
    .expect("Rc::new ausserhalb let-init muss abgelehnt werden");
    assert!(
        e2.msg.contains("nur als init"),
        "msg: {}",
        e2.msg
    );
    let e3 = compiler::compile(
        "use std::rc::Rc;\nfn f(n: i32) -> i32 { let mut r: Rc<i32> = Rc::new(n); r = Rc::new(n + 1); *r }",
    )
    .err()
    .expect("Rc-Zuweisung muss abgelehnt werden");
    assert!(e3.msg.contains("zugewiesen"), "msg: {}", e3.msg);
}

#[test]
fn rc_refcount_shadowing_last_wins() {
    let dir = std::env::temp_dir().join(format!("wasmrustwasm_rc_shadow_{}", std::process::id()));
    fs::create_dir_all(&dir).expect("tmp");
    let src = r#"
use std::rc::Rc;

fn f(n: i32) -> i32 {
    let r: Rc<i32> = Rc::new(n);
    let o: Rc<i32> = Rc::clone(&r);
    let mut out: i32 = 0;
    if n >= 0 {
        let r: Rc<i32> = Rc::new(n + 1);
        out = Rc::strong_count(&r) as i32;
    }
    out * 10 + Rc::strong_count(&r) as i32
}
#[no_mangle]
pub extern "C" fn run(n: i32) -> i32 { f(n) }
"#;
    assert_run(src, &dir, "rc_shadow", &[(0, 12), (5, 12)]);
}
