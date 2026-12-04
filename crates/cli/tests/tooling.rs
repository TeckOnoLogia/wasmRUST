use std::collections::BTreeMap;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static SEQ: AtomicUsize = AtomicUsize::new(0);

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_wasmrustwasm")
}

fn temp_dir(tag: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!(
        "wasmrustwasm_tooling_{tag}_{}_{}",
        std::process::id(),
        n
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("temp");
    dir
}

fn cmd(args: &[&str]) -> Output {
    Command::new(bin()).args(args).output().expect("cli")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).to_string()
}

fn stderr(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).to_string()
}

fn json(o: &Output) -> serde_json::Value {
    let text = stdout(o);
    serde_json::from_str(text.trim()).unwrap_or_else(|e| panic!("json: {e}\n{text}"))
}

fn zip_bytes(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut map: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    for (name, data) in files {
        map.insert((*name).to_string(), data.to_vec());
    }
    let mut buf = Vec::new();
    zipio::write_zip_store(&map, Cursor::new(&mut buf)).expect("zip");
    buf
}

fn write(path: &Path, text: &str) {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).expect("mkdir");
    }
    std::fs::write(path, text).expect("write");
}

fn init_demo(dir: &Path, with_tests: bool) {
    let mut args: Vec<&str> = vec!["init", dir.to_str().unwrap()];
    if with_tests {
        args.push("--with-tests");
    }
    let out = cmd(&args);
    assert!(out.status.success(), "init: {}", stderr(&out));
}

#[test]
fn doctor_json_schema() {
    let out = cmd(&["doctor", "--json"]);
    assert!(out.status.success(), "doctor: {}", stderr(&out));
    let v = json(&out);
    assert_eq!(v.get("ok").and_then(|b| b.as_bool()), Some(true));
    let checks = v
        .get("data")
        .and_then(|d| d.get("checks"))
        .and_then(|c| c.as_array())
        .expect("checks");
    let names: Vec<&str> = checks
        .iter()
        .filter_map(|c| c.get("name").and_then(|n| n.as_str()))
        .collect();
    for want in ["rustc", "cargo", "wasm32-unknown-unknown", "node", "clang"] {
        assert!(names.contains(&want), "check fehlt: {want}");
    }
}

#[test]
fn doctor_require_missing_path() {
    let out = Command::new(bin())
        .args(["doctor", "--json", "--require"])
        .env("PATH", "/nonexistent")
        .output()
        .expect("cli");
    assert!(!out.status.success(), "require muss fehlschlagen");
    let v = json(&out);
    assert_eq!(v.get("ok").and_then(|b| b.as_bool()), Some(false));
    assert_eq!(
        v.get("code").and_then(|c| c.as_str()),
        Some("E_DOCTOR_REQUIRED")
    );
    let missing = v
        .get("data")
        .and_then(|d| d.get("missing"))
        .and_then(|m| m.as_array())
        .expect("missing");
    assert!(missing.iter().any(|m| m.as_str() == Some("node")));
    assert!(missing.iter().any(|m| m.as_str() == Some("rustc")));
}

#[test]
fn init_builds_and_runs() {
    let dir = temp_dir("init_run");
    init_demo(&dir, true);
    for f in [
        "Cargo.toml",
        "wasmrustwasm.toml",
        "src/lib.rs",
        "README.md",
        "tests/smoke.rs",
    ] {
        assert!(dir.join(f).is_file(), "{f} fehlt");
    }
    let out = cmd(&["run", dir.to_str().unwrap(), "--arg", "5", "--json"]);
    assert!(out.status.success(), "run: {}", stderr(&out));
    let v = json(&out);
    assert_eq!(v.get("ok").and_then(|b| b.as_bool()), Some(true));
    assert_eq!(
        v.get("data")
            .and_then(|d| d.get("result"))
            .and_then(|r| r.as_i64()),
        Some(6)
    );
    let out = cmd(&["test", dir.to_str().unwrap(), "--json"]);
    assert!(out.status.success(), "test: {}", stdout(&out));
    let v = json(&out);
    assert_eq!(
        v.get("data")
            .and_then(|d| d.get("passed"))
            .and_then(|p| p.as_u64()),
        Some(1)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn init_no_overwrite_and_force() {
    let dir = temp_dir("init_force");
    let target = dir.join("demo");
    init_demo(&target, false);
    let out = cmd(&["init", target.to_str().unwrap()]);
    assert!(!out.status.success(), "zweites init muss scheitern");
    assert!(stderr(&out).contains("nicht leer"), "{}", stderr(&out));
    let out = cmd(&["init", target.to_str().unwrap(), "--force", "--json"]);
    assert!(out.status.success(), "force: {}", stderr(&out));
    let v = json(&out);
    assert_eq!(v.get("ok").and_then(|b| b.as_bool()), Some(true));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn run_export_and_arg_errors() {
    let dir = temp_dir("run_errors");
    let p = dir.join("demo");
    init_demo(&p, false);
    let out = cmd(&["run", p.to_str().unwrap(), "--main", "nope"]);
    assert!(!out.status.success());
    assert!(stderr(&out).contains("export 'nope' fehlt"), "{}", stderr(&out));
    let out = cmd(&["run", p.to_str().unwrap(), "--arg", "1", "--arg", "2"]);
    assert!(!out.status.success());
    assert!(stderr(&out).contains("argument"), "{}", stderr(&out));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn run_i64_f64_multi_and_rs() {
    let dir = temp_dir("run_types");
    let p = dir.join("p");
    write(
        &p.join("Cargo.toml"),
        "[package]\nname = \"p\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(
        &p.join("src/lib.rs"),
        "#[no_mangle]\npub extern \"C\" fn run64(n: i64) -> i64 { n + 2 }\n\
         #[no_mangle]\npub extern \"C\" fn runf(x: f64) -> f64 { x * 1.5 }\n\
         #[no_mangle]\npub extern \"C\" fn run2(a: i32, b: i32) -> i32 { a + b }\n",
    );
    let out = cmd(&[
        "run",
        p.to_str().unwrap(),
        "--main",
        "run64",
        "--arg",
        "5i64",
        "--json",
    ]);
    assert!(out.status.success(), "i64: {}", stderr(&out));
    let v = json(&out);
    assert_eq!(
        v.get("data")
            .and_then(|d| d.get("result"))
            .and_then(|r| r.as_str()),
        Some("7")
    );
    let out = cmd(&["run", p.to_str().unwrap(), "--main", "runf", "--arg", "2.5"]);
    assert!(out.status.success(), "f64: {}", stderr(&out));
    assert!(stdout(&out).contains("3.75"), "{}", stdout(&out));
    let out = cmd(&[
        "run",
        p.to_str().unwrap(),
        "--main",
        "run2",
        "--arg",
        "2",
        "--arg",
        "3",
    ]);
    assert!(out.status.success());
    assert!(stdout(&out).contains("= 5"), "{}", stdout(&out));

    let rs = dir.join("x.rs");
    write(
        &rs,
        "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n * 2 }\n",
    );
    let out = cmd(&["run", rs.to_str().unwrap(), "--arg", "4", "--json"]);
    assert!(out.status.success(), "rs: {}", stderr(&out));
    let v = json(&out);
    assert_eq!(
        v.get("data")
            .and_then(|d| d.get("result"))
            .and_then(|r| r.as_i64()),
        Some(8)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn run_zip_project() {
    let dir = temp_dir("run_zip");
    let bytes = zip_bytes(&[
        (
            "Cargo.toml",
            b"[package]\nname = \"z\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        (
            "src/lib.rs",
            b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { n + 3 }\n",
        ),
    ]);
    let zip = dir.join("z.zip");
    std::fs::write(&zip, bytes).expect("zip");
    let out = cmd(&["run", zip.to_str().unwrap(), "--arg", "4", "--json"]);
    assert!(out.status.success(), "zip: {}", stderr(&out));
    let v = json(&out);
    assert_eq!(
        v.get("data")
            .and_then(|d| d.get("result"))
            .and_then(|r| r.as_i64()),
        Some(7)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_harness_pass_fail_filter() {
    let dir = temp_dir("test_harness");
    let p = dir.join("demo");
    init_demo(&p, true);
    write(
        &p.join("tests/fail.rs"),
        "#[no_mangle]\npub extern \"C\" fn test_ok() -> i32 { 0 }\n\
         #[no_mangle]\npub extern \"C\" fn test_fail() -> i32 { 3 }\n",
    );
    let out = cmd(&["test", p.to_str().unwrap()]);
    assert!(!out.status.success(), "fail muss exit 1 sein");
    let text = stdout(&out);
    assert!(text.contains("test_fail ... FAIL (3)"), "{text}");
    assert!(text.contains("2 passed; 1 failed"), "{text}");

    let out = cmd(&[
        "test",
        p.to_str().unwrap(),
        "--filter",
        "test_fail",
        "--json",
    ]);
    assert!(!out.status.success());
    let v = json(&out);
    assert_eq!(
        v.get("data")
            .and_then(|d| d.get("failed"))
            .and_then(|n| n.as_u64()),
        Some(1)
    );

    let out = cmd(&[
        "test",
        p.to_str().unwrap(),
        "--filter",
        "test_ok",
        "--json",
    ]);
    assert!(out.status.success(), "filter ok: {}", stdout(&out));
    let v = json(&out);
    assert_eq!(
        v.get("data")
            .and_then(|d| d.get("passed"))
            .and_then(|n| n.as_u64()),
        Some(1)
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn test_compile_error_and_test_attribute_hint() {
    let dir = temp_dir("test_hint");
    let p = dir.join("demo");
    init_demo(&p, false);
    write(&p.join("tests/bad.rs"), "#[test]\nfn x() {}\n");
    let out = cmd(&["test", p.to_str().unwrap(), "--json"]);
    assert!(!out.status.success());
    let v = json(&out);
    let msg = v
        .get("data")
        .and_then(|d| d.get("tests"))
        .and_then(|t| t.as_array())
        .and_then(|a| a.first())
        .and_then(|t| t.get("message"))
        .and_then(|m| m.as_str())
        .unwrap_or("");
    assert!(msg.contains("#[test]"), "{msg}");
    assert!(msg.contains("test_*"), "{msg}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn run_build_error_json() {
    let dir = temp_dir("run_build_error");
    let p = dir.join("p");
    write(
        &p.join("Cargo.toml"),
        "[package]\nname = \"p\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(&p.join("src/lib.rs"), "fn run( {\n");
    let out = cmd(&["run", p.to_str().unwrap(), "--json"]);
    assert!(!out.status.success());
    let v = json(&out);
    assert_eq!(v.get("ok").and_then(|b| b.as_bool()), Some(false));
    assert!(v.get("code").and_then(|c| c.as_str()).is_some());
    assert!(v.get("message").and_then(|m| m.as_str()).is_some());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn run_bad_wasm_trap_is_reported() {
    let dir = temp_dir("trap");
    let p = dir.join("p");
    write(
        &p.join("Cargo.toml"),
        "[package]\nname = \"p\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(
        &p.join("src/lib.rs"),
        "#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { if n == 0 { panic!(\"x\") } else { n } }\n",
    );
    let out = cmd(&["run", p.to_str().unwrap(), "--arg", "0", "--json"]);
    assert!(!out.status.success());
    let v = json(&out);
    assert_eq!(v.get("ok").and_then(|b| b.as_bool()), Some(false));
    assert_eq!(v.get("code").and_then(|c| c.as_str()), Some("E_RUN_TRAP"));
    let _ = std::fs::remove_dir_all(&dir);
}
