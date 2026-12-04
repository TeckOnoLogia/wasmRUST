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
fn strong_count_nach_clone_lehnt_ab() {
    let err = compiler::compile(
        "use std::rc::Rc;\nfn f(n: i32) -> i32 { let r: Rc<i32> = Rc::new(n); let r2: Rc<i32> = Rc::clone(&r); let c = Rc::strong_count(&r) as i32; c + *r2 }",
    )
    .err()
    .expect("strong_count nach clone muss abgelehnt werden");
    assert!(
        err.msg.contains("kein Refcount-Tracking"),
        "msg: {}",
        err.msg
    );
}
