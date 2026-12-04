use backend::{BackendKind, BuildOptions, CompileBackend, GlueMode};
use backend_wasmrustwasm::CompilerBackend;

fn opts(name: &str) -> BuildOptions {
    BuildOptions::from_manifest(
        name,
        &backend::ManifestFile::default(),
        &backend::Overrides::default(),
    )
    .unwrap()
}

const SRC: &str = r#"
#[no_mangle]
pub extern "C" fn add(a: i32, b: i32) -> i32 {
    a + b
}

#[no_mangle]
pub extern "C" fn fib(n: i32) -> i32 {
    if n < 2 { n } else { fib(n - 1) + fib(n - 2) }
}
"#;

#[test]
fn compiliert_lib_rs_und_glued_minimal() {
    let mut project: zipio::Project = Default::default();
    project.insert("Cargo.toml".into(), b"[package]\nname = \"t\"\n".to_vec());
    project.insert("src/lib.rs".into(), SRC.as_bytes().to_vec());
    let mut o = opts("t");
    o.backend = BackendKind::WasmRustWasm;
    o.glue_mode = GlueMode::Minimal;
    let out = CompilerBackend::new()
        .build(&project, &o)
        .expect("build ok");
    assert_eq!(&out.wasm[0..4], b"\0asm");
    assert!(out.extras.is_empty());
    assert!(out.glue_js.contains("fib"));
    assert!(out.glue_js.contains("add"));
}

#[test]
fn bin_only_main_rs_wird_einstieg() {
    let mut project: zipio::Project = Default::default();
    project.insert("Cargo.toml".into(), b"[package]\nname = \"t\"\n".to_vec());
    project.insert(
        "src/main.rs".into(),
        b"fn main() { let x = 2 + 3; println!(\"{}\", x); }".to_vec(),
    );
    let mut o = opts("t");
    o.glue_mode = GlueMode::Minimal;
    let out = CompilerBackend::new()
        .build(&project, &o)
        .expect("build ok");
    assert_eq!(&out.wasm[0..4], b"\0asm");
    assert!(out.glue_js.contains("__main_entry"), "glue: {}", out.glue_js);
}

#[test]
fn lehnt_fehlende_src_rs_ab() {
    let mut project: zipio::Project = Default::default();
    project.insert("Cargo.toml".into(), b"[package]\nname = \"t\"\n".to_vec());
    let mut o = opts("t");
    o.glue_mode = GlueMode::Minimal;
    let err = match CompilerBackend::new().build(&project, &o) {
        Err(err) => err,
        Ok(_) => panic!("muss fehlen"),
    };
    assert!(
        err.to_string().contains("weder src/lib.rs noch src/main.rs"),
        "{err}"
    );
}

#[test]
fn lehnt_bindgen_glue_ab() {
    let mut project: zipio::Project = Default::default();
    project.insert("src/lib.rs".into(), SRC.as_bytes().to_vec());
    let mut o = opts("t");
    o.glue_mode = GlueMode::Bindgen;
    let err = match CompilerBackend::new().build(&project, &o) {
        Err(err) => err,
        Ok(_) => panic!("muss fehlen"),
    };
    assert!(err.to_string().contains("minimal"), "{err}");
}

#[test]
fn modul_reihenfolge_aus_mod_deklarationen() {
    let mut project: zipio::Project = Default::default();
    project.insert(
        "src/lib.rs".into(),
        b"mod zz;\npub mod aa;\n#[no_mangle]\npub extern \"C\" fn root() -> i32 { 1 }\n"
            .to_vec(),
    );
    project.insert("src/aa.rs".into(), b"pub fn aa_marker() -> i32 { 2 }\n".to_vec());
    project.insert("src/zz.rs".into(), b"pub fn zz_marker() -> i32 { 3 }\n".to_vec());
    project.insert(
        "src/extra.rs".into(),
        b"pub fn extra_marker() -> i32 { 4 }\n".to_vec(),
    );
    let src = backend_wasmrustwasm::project_source(&project).expect("source");
    let lib = src.find("fn root").expect("lib");
    let zz = src.find("fn zz_marker").expect("zz");
    let aa = src.find("fn aa_marker").expect("aa");
    assert!(lib < zz, "lib vor zz");
    assert!(zz < aa, "mod-deklarationen in reihenfolge");
    assert!(
        src.find("fn extra_marker").is_none(),
        "nicht per mod deklarierte datei darf nicht eingebunden werden"
    );
}

#[test]
fn pfad_abhaengigkeit_wird_vor_root_eingebunden() {
    let mut project: zipio::Project = Default::default();
    project.insert(
        "Cargo.toml".into(),
        b"[package]\nname = \"app\"\nversion = \"0.1.0\"\n[dependencies]\nutil = { path = \"crates/util\" }\n"
            .to_vec(),
    );
    project.insert(
        "src/lib.rs".into(),
        b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { util::triple(n) + 1 }\n"
            .to_vec(),
    );
    project.insert(
        "crates/util/Cargo.toml".into(),
        b"[package]\nname = \"util\"\nversion = \"0.1.0\"\n".to_vec(),
    );
    project.insert(
        "crates/util/src/lib.rs".into(),
        b"mod extra;\npub fn triple(n: i32) -> i32 { extra::bump(n * 3) }\n".to_vec(),
    );
    project.insert(
        "crates/util/src/extra.rs".into(),
        b"pub fn bump(n: i32) -> i32 { n }\n".to_vec(),
    );
    let src = backend_wasmrustwasm::project_source(&project).expect("source");
    let extra = src.find("fn bump").expect("extra");
    let triple = src.find("fn triple").expect("triple");
    let run = src.find("fn run").expect("run");
    assert!(extra > 0 && triple > 0, "dep-funktionen vorhanden");
    assert!(triple < run, "dep vor root");
    let wasm = backend_wasmrustwasm::compile_project(&project).expect("compile");
    assert_eq!(&wasm[0..4], b"\0asm");
}

#[test]
fn workspace_member_mit_pfadabhaengigkeit() {
    let mut project: zipio::Project = Default::default();
    project.insert(
        "Cargo.toml".into(),
        b"[workspace]\nmembers = [\"crates/a\", \"crates/b\"]\n".to_vec(),
    );
    project.insert(
        "crates/a/Cargo.toml".into(),
        b"[package]\nname = \"a\"\nversion = \"0.1.0\"\n[dependencies]\nb = { path = \"../b\" }\n"
            .to_vec(),
    );
    project.insert(
        "crates/a/src/lib.rs".into(),
        b"#[no_mangle]\npub extern \"C\" fn run(n: i32) -> i32 { b::value() + n }\n".to_vec(),
    );
    project.insert(
        "crates/b/Cargo.toml".into(),
        b"[package]\nname = \"b\"\nversion = \"0.1.0\"\n".to_vec(),
    );
    project.insert(
        "crates/b/src/lib.rs".into(),
        b"pub fn value() -> i32 { 40 }\n".to_vec(),
    );
    let src = backend_wasmrustwasm::project_source(&project).expect("source");
    let b = src.find("fn value").expect("b");
    let a = src.find("fn run").expect("a");
    assert!(b < a, "abhängigkeit vor abhängigem member");
    let wasm = backend_wasmrustwasm::compile_project(&project).expect("compile");
    assert_eq!(&wasm[0..4], b"\0asm");
}

#[test]
fn zyklische_pfadabhaengigkeit_wird_abgelehnt() {
    let mut project: zipio::Project = Default::default();
    project.insert(
        "Cargo.toml".into(),
        b"[package]\nname = \"a\"\nversion = \"0.1.0\"\n[dependencies]\nb = { path = \"b\" }\n"
            .to_vec(),
    );
    project.insert(
        "src/lib.rs".into(),
        b"pub fn a_marker() -> i32 { 1 }\n".to_vec(),
    );
    project.insert(
        "b/Cargo.toml".into(),
        b"[package]\nname = \"b\"\nversion = \"0.1.0\"\n[dependencies]\na = { path = \"..\" }\n"
            .to_vec(),
    );
    project.insert(
        "b/src/lib.rs".into(),
        b"pub fn b_marker() -> i32 { 2 }\n".to_vec(),
    );
    let err = backend_wasmrustwasm::project_source(&project)
        .err()
        .expect("zyklus muss abgelehnt werden");
    assert!(err.to_string().contains("zyklisch"), "{err}");
}

#[test]
fn verschachtelte_module_im_unterordner() {
    let mut project: zipio::Project = Default::default();
    project.insert(
        "Cargo.toml".into(),
        b"[package]\nname = \"m\"\nversion = \"0.1.0\"\n".to_vec(),
    );
    project.insert(
        "src/lib.rs".into(),
        b"mod foo;\npub fn root() -> i32 { foo::outer() }\n".to_vec(),
    );
    project.insert(
        "src/foo.rs".into(),
        b"mod bar;\npub fn outer() -> i32 { bar::inner() }\n".to_vec(),
    );
    project.insert(
        "src/foo/bar.rs".into(),
        b"pub fn inner() -> i32 { 7 }\n".to_vec(),
    );
    let src = backend_wasmrustwasm::project_source(&project).expect("source");
    let outer = src.find("fn outer").expect("outer");
    let inner = src.find("fn inner").expect("inner");
    let root = src.find("fn root").expect("root");
    assert!(outer < inner, "modul vor untermodul");
    assert!(root < outer, "root-lib zuerst");
}
